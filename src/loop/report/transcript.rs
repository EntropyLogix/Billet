use super::epoch;
use serde_json::Value;
use std::borrow::Cow;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Tokens {
    pub counts: [Option<i64>; 4],
    pub model: Option<String>,
    pub effort: Option<String>,
}

fn glob_all(base: &Path, parts: &[&dyn Fn(&str) -> bool]) -> Vec<PathBuf> {
    let mut dirs = vec![base.to_path_buf()];
    for part in parts {
        let mut next = Vec::new();
        for dir in &dirs {
            let mut entries: Vec<PathBuf> = fs::read_dir(dir)
                .map(|list| {
                    list.filter_map(|entry| entry.ok())
                        .map(|entry| entry.path())
                        .filter(|path| {
                            path.file_name()
                                .is_some_and(|name| part(&name.to_string_lossy()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            entries.sort();
            next.append(&mut entries);
        }
        dirs = next;
    }
    dirs
}

fn files(agent: &str, sid: &str) -> Vec<PathBuf> {
    match agent {
        "claude" => {
            let base = env::var_os("CLAUDE_CONFIG_DIR")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".claude")
                });
            let any: &dyn Fn(&str) -> bool = &|_| true;
            let named: &dyn Fn(&str) -> bool = &|name| name == format!("{sid}.jsonl");
            let subdir: &dyn Fn(&str) -> bool = &|name| name == sid;
            let jsonl: &dyn Fn(&str) -> bool = &|name| name.ends_with(".jsonl");
            let mut out = glob_all(&base.join("projects"), &[any, named]);
            out.extend(glob_all(
                &base.join("projects"),
                &[any, subdir, &|name| name == "subagents", jsonl],
            ));
            out.into_iter().filter(|p| p.is_file()).collect()
        }
        "codex" => {
            let base = env::var_os("CODEX_HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".codex")
                });
            let any: &dyn Fn(&str) -> bool = &|_| true;
            let rollout: &dyn Fn(&str) -> bool =
                &|name| name.starts_with("rollout-") && name.ends_with(&format!("-{sid}.jsonl"));
            let mut out = glob_all(&base.join("sessions"), &[any, any, any, rollout]);
            out.extend(glob_all(&base.join("archived_sessions"), &[rollout]));
            out.into_iter().filter(|p| p.is_file()).collect()
        }
        _ => Vec::new(),
    }
}

struct Record {
    t: i64,
    i: Option<i64>,
    o: Option<i64>,
    r: Option<i64>,
    w: Option<i64>,
    model: Option<String>,
    effort: Option<String>,
}

fn usage(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(Value::as_i64)
}

fn claude(lines: &[&str]) -> Option<Vec<Record>> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for line in lines {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if !v.is_object() {
            continue;
        }
        if v.get("type") != Some(&Value::String("assistant".to_string())) {
            continue;
        }
        let message = v.get("message").cloned().unwrap_or(Value::Null);
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        if id.is_null() || message.get("usage").is_none_or(Value::is_null) {
            continue;
        }
        let key = id.to_string();
        if !seen.insert(key) {
            continue;
        }
        let usage_v = message.get("usage").cloned().unwrap_or(Value::Null);
        let t = e_timestamp(&v)?;
        out.push(Record {
            t,
            i: usage(&usage_v, "input_tokens"),
            o: usage(&usage_v, "output_tokens"),
            r: usage(&usage_v, "cache_read_input_tokens"),
            w: usage(&usage_v, "cache_creation_input_tokens"),
            model: message
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_string),
            effort: None,
        });
    }
    Some(out)
}

fn e_timestamp(v: &Value) -> Option<i64> {
    match v.get("timestamp") {
        Some(Value::String(text)) => epoch(text),
        Some(Value::Null) | None | Some(Value::Bool(false)) => epoch("1970-01-01T00:00:00Z"),
        Some(other) => epoch(&other.to_string()),
    }
}

fn codex(lines: &[&str], win: Option<&[(i64, i64)]>) -> Option<Vec<Record>> {
    let mut model: Option<String> = None;
    let mut effort: Option<String> = None;
    let mut rec: Vec<(String, Record)> = Vec::new();
    let mut tot: Vec<(i64, Option<String>, Option<String>, Value)> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if !v.is_object() {
            continue;
        }
        let kind = v.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "turn_context" => {
                let payload = v.get("payload").cloned().unwrap_or(Value::Null);
                model = payload
                    .get("model")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                effort = payload
                    .get("effort")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .or_else(|| {
                        payload
                            .get("collaboration_mode")
                            .and_then(|m| m.get("settings"))
                            .and_then(|s| s.get("reasoning_effort"))
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    });
            }
            "token_usage_record" => {
                let payload = v.get("payload").cloned().unwrap_or(Value::Null);
                let Some(usage_v) = payload.get("usage").filter(|u| !u.is_null()) else {
                    continue;
                };
                let id = payload
                    .get("response_id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("line {index}"));
                let t = e_timestamp(&v)?;
                let input = usage(usage_v, "input_tokens");
                rec.push((
                    id,
                    Record {
                        t,
                        i: input.map(|i| i - usage(usage_v, "cached_input_tokens").unwrap_or(0)),
                        o: usage(usage_v, "output_tokens"),
                        r: usage(usage_v, "cached_input_tokens"),
                        w: usage(usage_v, "cache_write_input_tokens"),
                        model: model.clone(),
                        effort: effort.clone(),
                    },
                ));
            }
            "event_msg" => {
                let payload = v.get("payload").cloned().unwrap_or(Value::Null);
                if payload.get("type") != Some(&Value::String("token_count".to_string())) {
                    continue;
                }
                let Some(u) = payload
                    .get("info")
                    .and_then(|info| info.get("total_token_usage"))
                    .filter(|u| !u.is_null())
                else {
                    continue;
                };
                tot.push((e_timestamp(&v)?, model.clone(), effort.clone(), u.clone()));
            }
            _ => {}
        }
    }
    if !rec.is_empty() {
        let mut seen = std::collections::HashSet::new();
        return Some(
            rec.into_iter()
                .filter(|(id, _)| seen.insert(id.clone()))
                .map(|(_, record)| record)
                .collect(),
        );
    }
    let windows: Vec<(i64, i64)> = win
        .map(|w| w.to_vec())
        .unwrap_or_else(|| vec![(0, 99_999_999_999)]);
    let at = |u: &Value| {
        (
            usage(u, "input_tokens").map(|i| i - usage(u, "cached_input_tokens").unwrap_or(0)),
            usage(u, "output_tokens"),
            usage(u, "cached_input_tokens"),
        )
    };
    let mut out = Vec::new();
    for (x0, x1) in windows {
        let after = tot.iter().rfind(|(t, ..)| *t <= x1);
        let before = tot.iter().rfind(|(t, ..)| *t < x0);
        let Some((_, after_model, after_effort, after_u)) = after else {
            continue;
        };
        let (ai, ao, ar) = at(after_u);
        let (bi, bo, br) = before.map(|(.., u)| at(u)).unwrap_or_default();
        out.push(Record {
            t: x0,
            i: ai.map(|v| v - bi.unwrap_or(0)),
            o: ao.map(|v| v - bo.unwrap_or(0)),
            r: ar.map(|v| v - br.unwrap_or(0)),
            w: None,
            model: after_model.clone(),
            effort: after_effort.clone(),
        });
    }
    Some(out)
}

pub fn tokens(agent: &str, sid: &str, win: Option<&[(i64, i64)]>) -> Option<Tokens> {
    if sid.is_empty() {
        return None;
    }
    let files = files(agent, sid);
    if files.is_empty() {
        return None;
    }
    let mut joined: Vec<u8> = Vec::new();
    for file in &files {
        let text = fs::read(file).ok()?;
        let first = crate::text::lines(&text).find(|line| line.starts_with(b"{"))?;
        if serde_json::from_str::<Value>(&String::from_utf8_lossy(first))
            .ok()
            .is_none_or(|v| !v.is_object())
        {
            return None;
        }
        if agent == "codex" {
            for line in crate::text::lines(&text) {
                for needle in [
                    &b"turn_context"[..],
                    &b"token_usage_record"[..],
                    &b"token_count"[..],
                ] {
                    if line.windows(needle.len()).any(|part| part == needle) {
                        joined.extend_from_slice(line);
                        joined.push(b'\n');
                        break;
                    }
                }
            }
        } else {
            joined.extend_from_slice(&text);
        }
    }
    let decoded: Vec<Cow<str>> = crate::text::lines(&joined)
        .map(String::from_utf8_lossy)
        .collect();
    let refs: Vec<&str> = decoded.iter().map(Cow::as_ref).collect();
    let mut records = match agent {
        "claude" => claude(&refs)?,
        "codex" => codex(&refs, win)?,
        _ => return None,
    };
    if let Some(win) = win {
        records.retain(|rec| win.iter().any(|w| w.0 <= rec.t && rec.t <= w.1));
    }
    records.sort_by_key(|rec| rec.t);
    let cell = |f: &dyn Fn(&Record) -> Option<i64>| -> Option<i64> {
        let values: Vec<i64> = records.iter().filter_map(f).collect();
        if records.is_empty() {
            Some(0)
        } else if values.is_empty() {
            None
        } else {
            Some(values.iter().sum())
        }
    };
    let model = records
        .iter()
        .filter_map(|r| r.model.as_deref())
        .rfind(|m| !m.is_empty() && *m != "<synthetic>")
        .map(str::to_string);
    let effort = records
        .iter()
        .filter_map(|r| r.effort.as_deref())
        .rfind(|m| !m.is_empty())
        .map(str::to_string);
    Some(Tokens {
        counts: [
            cell(&|r| r.i),
            cell(&|r| r.o),
            cell(&|r| r.r),
            cell(&|r| r.w),
        ],
        model,
        effort,
    })
}

#[cfg(test)]
mod tests {
    use super::codex;

    #[test]
    fn codex_records_keep_the_context_active_at_input() {
        let lines = [
            r#"{"type":"turn_context","timestamp":"2026-01-01T00:00:00Z","payload":{"model":"m1","effort":"high"}}"#,
            r#"{"type":"token_usage_record","timestamp":"2026-01-01T00:01:00Z","payload":{"response_id":"r1","usage":{"input_tokens":10,"output_tokens":5}}}"#,
            r#"{"type":"turn_context","timestamp":"2026-01-01T00:02:00Z","payload":{"model":"m2","effort":"low"}}"#,
            r#"{"type":"token_usage_record","timestamp":"2026-01-01T00:03:00Z","payload":{"response_id":"r2","usage":{"input_tokens":20,"output_tokens":7}}}"#,
        ];
        let records = codex(&lines, None).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].model.as_deref(), Some("m1"));
        assert_eq!(records[0].effort.as_deref(), Some("high"));
        assert_eq!(records[1].model.as_deref(), Some("m2"));
        assert_eq!(records[1].effort.as_deref(), Some("low"));
    }
}
