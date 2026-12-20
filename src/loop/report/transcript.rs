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

fn pi_agent_dir() -> PathBuf {
    env::var_os("PI_CODING_AGENT_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".pi/agent"))
}

pub(super) fn pi_path(path: &Path, root: Option<&Path>) -> PathBuf {
    let path = if let Some(text) = path.to_str() {
        let home = || PathBuf::from(env::var_os("HOME").unwrap_or_default());
        if text == "~" {
            home()
        } else if let Some(rest) = text.strip_prefix("~/") {
            home().join(rest)
        } else if cfg!(windows) && text.starts_with("~\\") {
            home().join(&text[2..])
        } else {
            path.to_path_buf()
        }
    } else {
        path.to_path_buf()
    };
    if path.is_absolute() {
        path
    } else if let Some(root) = root {
        root.join(path)
    } else {
        path
    }
}

fn pi_settings_session_dir(path: &Path) -> Option<Option<PathBuf>> {
    let text = fs::read_to_string(path).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let value: Value = serde_json::from_str(text).ok()?;
    match value.get("sessionDir")? {
        Value::Null => Some(None),
        Value::String(dir) => Some((!dir.is_empty()).then(|| PathBuf::from(dir))),
        _ => None,
    }
}

fn pi_session_dir(root: Option<&Path>) -> PathBuf {
    let agent = pi_path(&pi_agent_dir(), root);
    let project = root.and_then(|root| pi_settings_session_dir(&root.join(".pi/settings.json")));
    let configured = env::var_os("PI_CODING_AGENT_SESSION_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| match project {
            Some(dir) => Some(dir.unwrap_or_else(|| agent.join("sessions"))),
            None => pi_settings_session_dir(&agent.join("settings.json")).flatten(),
        })
        .unwrap_or_else(|| agent.join("sessions"));
    pi_path(&configured, root)
}

fn files(agent: &str, sid: &str, root: Option<&Path>) -> Vec<PathBuf> {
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
        "agy" => {
            let base = env::var_os("ANTIGRAVITY_APP_DATA_DIR")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(env::var_os("HOME").unwrap_or_default())
                        .join(".gemini")
                        .join("antigravity-cli")
                });
            let logs = base
                .join("brain")
                .join(sid)
                .join(".system_generated")
                .join("logs");
            ["transcript.jsonl", "transcript_full.jsonl"]
                .into_iter()
                .map(|name| logs.join(name))
                .find(|path| path.is_file())
                .into_iter()
                .collect()
        }
        "devin" => {
            let base = env::var_os("XDG_DATA_HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".local/share")
                })
                .join("devin/cli");
            let transcript: &dyn Fn(&str) -> bool = &|name| name == format!("{sid}.json");
            let export: &dyn Fn(&str) -> bool = &|name| name == format!("devin-{sid}.json");
            let mut out = glob_all(&base.join("transcripts"), &[transcript]);
            out.extend(glob_all(&base.join("agent_logs"), &[export]));
            out.into_iter().filter(|p| p.is_file()).collect()
        }
        "pi" => pi_session_files(&pi_session_dir(root), sid),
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

fn agy(lines: &[&str]) -> Option<Vec<Record>> {
    let mut out = Vec::new();
    for line in lines {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if !v.is_object() {
            continue;
        }
        if v.get("type") != Some(&Value::String("PLANNER_RESPONSE".to_string())) {
            continue;
        }
        let t = match v.get("created_at").or_else(|| v.get("timestamp")) {
            Some(Value::String(text)) => epoch(text)?,
            Some(Value::Null) | None | Some(Value::Bool(false)) => 0,
            Some(other) => epoch(&other.to_string())?,
        };
        out.push(Record {
            t,
            i: usage(&v, "input_tokens"),
            o: usage(&v, "output_tokens"),
            r: usage(&v, "cache_read_tokens"),
            w: None,
            model: v.get("model").and_then(Value::as_str).map(str::to_string),
            effort: None,
        });
    }
    Some(out)
}

fn devin(value: &Value) -> Option<Vec<Record>> {
    let steps = match value.get("steps") {
        Some(Value::Array(steps)) => steps,
        None | Some(Value::Null) => return Some(Vec::new()),
        Some(_) => return None,
    };
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        let Some(metrics) = step.get("metrics").filter(|m| m.is_object()) else {
            continue;
        };
        let id = step
            .get("step_id")
            .map(|value| value.to_string())
            .unwrap_or_else(|| format!("step {index}"));
        if !seen.insert(id) {
            continue;
        }
        let t = e_timestamp(step)?;
        let cached = usage(metrics, "cached_tokens").unwrap_or(0);
        let created = metrics
            .get("extra")
            .and_then(|extra| usage(extra, "cache_creation_input_tokens"))
            .unwrap_or(0);
        out.push(Record {
            t,
            i: usage(metrics, "prompt_tokens").map(|p| p - cached - created),
            o: usage(metrics, "completion_tokens"),
            r: Some(cached),
            w: Some(created),
            model: step
                .get("model_name")
                .and_then(Value::as_str)
                .map(str::to_string),
            effort: None,
        });
    }
    Some(out)
}

fn opt_sum(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a + b),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn pi_session_files(base: &Path, sid: &str) -> Vec<PathBuf> {
    let any: &dyn Fn(&str) -> bool = &|_| true;
    let named: &dyn Fn(&str) -> bool =
        &|name| name.ends_with(&format!("_{sid}.jsonl")) || name == format!("{sid}.jsonl");
    let mut out = glob_all(base, &[named]);
    out.extend(glob_all(base, &[any, named]));
    out.into_iter().filter(|p| p.is_file()).collect()
}

fn pi_record(message: &Value, holder: &Value) -> Option<Record> {
    if message.get("role").and_then(Value::as_str) != Some("assistant") {
        return None;
    }
    let tokens = message.get("usage").filter(|u| u.is_object())?;
    let t = match message.get("timestamp") {
        Some(Value::Number(n)) => n
            .as_i64()
            .map(|ms| ms / 1000)
            .or_else(|| n.as_f64().map(|ms| (ms / 1000.0) as i64))
            .unwrap_or(0),
        Some(Value::String(text)) => epoch(text).unwrap_or(0),
        _ => match holder.get("timestamp") {
            Some(Value::String(text)) => epoch(text).unwrap_or(0),
            _ => 0,
        },
    };
    Some(Record {
        t,
        i: usage(tokens, "input"),
        o: usage(tokens, "output"),
        r: usage(tokens, "cacheRead"),
        w: usage(tokens, "cacheWrite"),
        model: message
            .get("model")
            .and_then(Value::as_str)
            .map(str::to_string),
        effort: message
            .get("thinkingLevel")
            .and_then(Value::as_str)
            .or_else(|| message.get("thinking_level").and_then(Value::as_str))
            .map(str::to_string),
    })
}

fn pi_session_matches(lines: &[&str], sid: &str) -> bool {
    !sid.is_empty()
        && lines.iter().any(|line| {
            serde_json::from_str::<Value>(line).ok().is_some_and(|v| {
                v.get("type").and_then(Value::as_str) == Some("session")
                    && v.get("id").and_then(Value::as_str) == Some(sid)
            })
        })
}

fn pi(lines: &[&str]) -> Option<Vec<Record>> {
    let mut out = Vec::new();
    let mut object_seen = false;
    for line in lines {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if !v.is_object() {
            continue;
        }
        object_seen = true;
        let kind = v.get("type").and_then(Value::as_str).unwrap_or("");
        if !matches!(kind, "message_end" | "message") {
            continue;
        }
        let Some(message) = v.get("message") else {
            continue;
        };
        if let Some(record) = pi_record(message, &v) {
            out.push(record);
        }
    }
    object_seen.then_some(out)
}

fn opencode_time(v: &Value) -> i64 {
    match v.get("timestamp") {
        Some(Value::Number(n)) => n
            .as_i64()
            .map(|ms| ms / 1000)
            .or_else(|| n.as_f64().map(|ms| (ms / 1000.0) as i64))
            .unwrap_or(0),
        Some(Value::String(text)) => epoch(text).unwrap_or(0),
        _ => 0,
    }
}

fn opencode(lines: &[&str]) -> Option<Vec<Record>> {
    let mut out = Vec::new();
    let mut object_seen = false;
    for line in lines {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if !v.is_object() {
            continue;
        }
        object_seen = true;
        let part = v.get("part").filter(|part| part.is_object());
        let kind = part
            .and_then(|part| part.get("type"))
            .and_then(Value::as_str)
            .or_else(|| v.get("type").and_then(Value::as_str))
            .unwrap_or("");
        if !matches!(kind, "step_finish" | "step-finish") {
            continue;
        }
        let holder = part.unwrap_or(&v);
        let Some(tokens) = holder
            .get("tokens")
            .or_else(|| v.get("tokens"))
            .or_else(|| holder.get("usage"))
            .or_else(|| v.get("usage"))
            .filter(|tokens| tokens.is_object())
        else {
            continue;
        };
        let cache = tokens.get("cache");
        let model = holder
            .get("model")
            .and_then(|model| {
                model
                    .get("id")
                    .and_then(Value::as_str)
                    .or_else(|| model.as_str())
            })
            .or_else(|| v.get("model").and_then(Value::as_str))
            .map(str::to_string);
        let effort = holder
            .get("effort")
            .and_then(Value::as_str)
            .or_else(|| v.get("effort").and_then(Value::as_str))
            .map(str::to_string);
        out.push(Record {
            t: opencode_time(&v),
            i: usage(tokens, "input"),
            o: opt_sum(usage(tokens, "output"), usage(tokens, "reasoning")),
            r: cache
                .and_then(|cache| usage(cache, "read"))
                .or_else(|| usage(tokens, "cache_read_input_tokens")),
            w: cache
                .and_then(|cache| usage(cache, "write"))
                .or_else(|| usage(tokens, "cache_write_input_tokens")),
            model,
            effort,
        });
    }
    object_seen.then_some(out)
}

fn tokens_from(
    agent: &str,
    sid: &str,
    win: Option<&[(i64, i64)]>,
    log: Option<&Path>,
    root: Option<&Path>,
    log_is_session: bool,
) -> Option<Tokens> {
    if agent == "devin" {
        if sid.is_empty() {
            return None;
        }
        let file = files("devin", sid, root).into_iter().next()?;
        let bytes = fs::read(file).ok()?;
        let value: Value = serde_json::from_slice(&bytes).ok()?;
        if !value.is_object() {
            return None;
        }
        return Some(summarize(devin(&value)?, win));
    }
    if agent == "opencode" {
        let log = log?;
        let text = fs::read(log).ok()?;
        let decoded: Vec<Cow<str>> = crate::text::lines(&text)
            .map(String::from_utf8_lossy)
            .collect();
        let refs: Vec<&str> = decoded.iter().map(Cow::as_ref).collect();
        return Some(summarize(opencode(&refs)?, win));
    }
    if agent == "pi" {
        if let Some(log) = log
            && let Ok(text) = fs::read(log)
        {
            let decoded: Vec<Cow<str>> = crate::text::lines(&text)
                .map(String::from_utf8_lossy)
                .collect();
            let refs: Vec<&str> = decoded.iter().map(Cow::as_ref).collect();
            if (!log_is_session || pi_session_matches(&refs, sid))
                && let Some(records) = pi(&refs)
            {
                return Some(summarize(records, win));
            }
        }
        if sid.is_empty() {
            return None;
        }
        let files = files("pi", sid, root);
        if files.is_empty() {
            return None;
        }
        let mut joined: Vec<u8> = Vec::new();
        let mut matched = false;
        for file in &files {
            let text = fs::read(file).ok()?;
            let decoded: Vec<Cow<str>> = crate::text::lines(&text)
                .map(String::from_utf8_lossy)
                .collect();
            let refs: Vec<&str> = decoded.iter().map(Cow::as_ref).collect();
            if !pi_session_matches(&refs, sid) {
                continue;
            }
            matched = true;
            joined.extend_from_slice(&text);
        }
        if !matched {
            return None;
        }
        let decoded: Vec<Cow<str>> = crate::text::lines(&joined)
            .map(String::from_utf8_lossy)
            .collect();
        let refs: Vec<&str> = decoded.iter().map(Cow::as_ref).collect();
        return Some(summarize(pi(&refs)?, win));
    }
    if sid.is_empty() {
        return None;
    }
    let files = files(agent, sid, root);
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
    let records = match agent {
        "claude" => claude(&refs)?,
        "codex" => codex(&refs, win)?,
        "agy" => agy(&refs)?,
        _ => return None,
    };
    Some(summarize(records, win))
}

fn summarize(mut records: Vec<Record>, win: Option<&[(i64, i64)]>) -> Tokens {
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
    Tokens {
        counts: [
            cell(&|r| r.i),
            cell(&|r| r.o),
            cell(&|r| r.r),
            cell(&|r| r.w),
        ],
        model,
        effort,
    }
}

pub fn tokens(
    agent: &str,
    sid: &str,
    win: Option<&[(i64, i64)]>,
    log: Option<&Path>,
    root: Option<&Path>,
    log_is_session: bool,
) -> Option<Tokens> {
    tokens_from(agent, sid, win, log, root, log_is_session)
}

#[cfg(test)]
mod tests {
    use super::{codex, devin, pi, pi_session_files, tokens_from};
    use std::env;
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::process;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    struct TestDir(PathBuf);

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn test_dir(name: &str) -> TestDir {
        let base = env::temp_dir().join("billet-loop-transcript-tests");
        fs::create_dir_all(&base).unwrap();
        loop {
            let number = N.fetch_add(1, Ordering::SeqCst);
            let path = base.join(format!("{name}-{}-{number}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return TestDir(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create {}: {error}", path.display()),
            }
        }
    }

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

    #[test]
    fn devin_steps_count_once_and_keep_cache_fields() {
        let value: serde_json::Value = serde_json::from_str(
            r#"{"steps":[
                {"step_id":1,"timestamp":"2026-01-01T00:00:00.000Z","source":"agent","model_name":"m","metrics":{"prompt_tokens":150,"completion_tokens":7,"cached_tokens":100,"extra":{"cache_creation_input_tokens":40}}},
                {"step_id":1,"timestamp":"2026-01-01T00:00:01.000Z","source":"agent","model_name":"m2","metrics":{"prompt_tokens":20,"completion_tokens":3}},
                {"step_id":2,"timestamp":"2026-01-01T00:00:02.000Z","source":"agent","model_name":"m2","metrics":{"prompt_tokens":20,"completion_tokens":3}}
            ]}"#,
        )
        .unwrap();
        let records = devin(&value).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].i, Some(10));
        assert_eq!(records[0].o, Some(7));
        assert_eq!(records[0].r, Some(100));
        assert_eq!(records[0].w, Some(40));
        assert_eq!(records[0].model.as_deref(), Some("m"));
        assert_eq!(records[1].i, Some(20));
        assert_eq!(records[1].o, Some(3));
        assert_eq!(records[1].r, Some(0));
        assert_eq!(records[1].w, Some(0));
        assert_eq!(records[1].model.as_deref(), Some("m2"));
        assert!(devin(&serde_json::json!({"steps": {}})).is_none());
        assert!(devin(&serde_json::json!({})).unwrap().is_empty());
    }

    #[test]
    fn pi_tokens_read_message_end_and_session_messages() {
        let dir = test_dir("pi-tokens");
        let log = dir.0.join("log");
        fs::write(
            &log,
            concat!(
                "Warning: startup text\n",
                r#"{"type":"session","version":3,"id":"sid","timestamp":"2026-01-01T00:00:00.000Z","cwd":"/p"}"#,
                "\n",
                r#"{"type":"message_end","message":{"role":"user","content":"hi","timestamp":1767225600000}}"#,
                "\n",
                r#"{"type":"message_end","message":{"role":"assistant","model":"provider/model","thinkingLevel":"high","timestamp":1767225601000,"usage":{"input":10,"output":5,"cacheRead":7,"cacheWrite":2,"reasoning":3,"totalTokens":27}}}"#,
                "\n",
                r#"{"type":"turn_end","message":{"role":"assistant","model":"provider/model","thinkingLevel":"high","timestamp":1767225601000,"usage":{"input":10,"output":5,"cacheRead":7,"cacheWrite":2}}}"#,
                "\n",
                r#"{"type":"message_end","message":{"role":"assistant","model":"provider/model2","thinkingLevel":"low","timestamp":1767225602000,"usage":{"input":1,"output":2,"cacheRead":3,"cacheWrite":4}}}"#,
                "\n",
            ),
        )
        .unwrap();
        let tokens = tokens_from("pi", "", None, Some(&log), None, false).unwrap();
        assert_eq!(tokens.counts, [Some(11), Some(7), Some(10), Some(6)]);
        assert_eq!(tokens.model.as_deref(), Some("provider/model2"));
        assert_eq!(tokens.effort.as_deref(), Some("low"));

        let only_text = dir.0.join("bad-log");
        fs::write(&only_text, "Warning: text\n").unwrap();
        assert!(tokens_from("pi", "", None, Some(&only_text), None, false).is_none());

        let session = concat!(
            r#"{"type":"session","version":3,"id":"sid","timestamp":"2026-01-01T00:00:00.000Z","cwd":"/p"}"#,
            "\n",
            r#"{"type":"message","id":"a","parentId":null,"timestamp":"2026-01-01T00:00:01.000Z","message":{"role":"assistant","model":"m","thinkingLevel":"max","timestamp":1767225601000,"usage":{"input":10,"output":5,"cacheRead":7,"cacheWrite":2}}}"#,
            "\n",
            r#"{"type":"usage","id":"u","kind":"cache_warm","usage":{"input":100,"output":0,"cacheRead":0,"cacheWrite":0}}"#,
            "\n",
        );
        let lines: Vec<&str> = session.lines().collect();
        let records = pi(&lines).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].i, Some(10));
        assert_eq!(records[0].o, Some(5));
        assert_eq!(records[0].r, Some(7));
        assert_eq!(records[0].w, Some(2));
        assert_eq!(records[0].model.as_deref(), Some("m"));
        assert_eq!(records[0].effort.as_deref(), Some("max"));

        let base = dir.0.join("sessions");
        let file = base.join("--p--/2026-01-01T00-00-00-000Z_sid.jsonl");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, session).unwrap();
        assert_eq!(pi_session_files(&base, "sid"), vec![file]);
        assert!(pi_session_files(&base, "other").is_empty());
    }

    #[test]
    fn opencode_tokens_skip_non_json_brace_line() {
        let dir = test_dir("opencode-noise");
        let log = dir.0.join("log");
        fs::write(
            &log,
            concat!(
                "{not json\n",
                r#"{"type":"step_finish","part":{"type":"step-finish","tokens":{"input":10,"output":5,"reasoning":3,"cache":{"read":7,"write":2}}}}"#,
                "\n",
            ),
        )
        .unwrap();
        let tokens = tokens_from("opencode", "", None, Some(&log), None, false).unwrap();
        assert_eq!(tokens.counts, [Some(10), Some(8), Some(7), Some(2)]);

        let only_bad = dir.0.join("bad-log");
        fs::write(&only_bad, "{not json\n").unwrap();
        assert!(tokens_from("opencode", "", None, Some(&only_bad), None, false).is_none());
    }
}
