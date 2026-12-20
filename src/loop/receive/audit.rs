use super::exec::{run_timed_cmd, unique_dir_in};
use super::{
    Receive, ReceiveErr, now_utc_iso, safe_line, sanitize_display, valid_iso8601_utc, valid_sha,
};
use crate::config;
use crate::json::{self, J};
use crate::{os_from_bytes, path_bytes, quote};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const RECEIVE_AUDIT_RULES: &str = include_str!("../../../loop/roles/receive-audit.md");

const AGY_SETTINGS: &str = "{\"toolPermission\":\"strict\",\"permissions\":{\"deny\":[\"read_file(*)\",\"write_file(*)\",\"read_url(*)\",\"execute_url(*)\",\"command(*)\",\"unsandboxed(*)\",\"mcp(*)\"]}}";

const AGENT_ENV_NAMES: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "LC_MESSAGES",
    "LC_COLLATE",
    "TZ",
    "TMPDIR",
    "TEMP",
    "TMP",
    "SYSTEMROOT",
    "SYSTEMDRIVE",
    "COMSPEC",
    "PATHEXT",
    "OS",
    "WINDIR",
    "APPDATA",
    "LOCALAPPDATA",
    "PROGRAMDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "PROGRAMW6432",
    "CODEX_HOME",
    "CLAUDE_CONFIG_DIR",
    "ANTHROPIC_API_KEY",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "OPENAI_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
];

struct AuditRole {
    role: String,
    agent: String,
    model: String,
    effort: String,
}

fn own_agent() -> &'static str {
    if env::var_os("DEVIN_TRACEPARENT").is_some_and(|v| !v.is_empty())
        || env::var_os("AI_AGENT").is_some_and(|v| v.as_encoded_bytes().starts_with(b"devin"))
    {
        "devin"
    } else if env::var_os("AI_AGENT").as_deref() == Some(OsStr::new("pi")) {
        "pi"
    } else if env::var_os("CLAUDECODE").as_deref() == Some(OsStr::new("1")) {
        "claude"
    } else if env::var_os("CODEX_THREAD_ID").is_some_and(|v| !v.is_empty()) {
        "codex"
    } else if env::var_os("ANTIGRAVITY_AGENT").as_deref() == Some(OsStr::new("1")) {
        "agy"
    } else if env::var_os("OPENCODE_SESSION_ID").is_some_and(|v| !v.is_empty())
        || env::var_os("OPENCODE").as_deref() == Some(OsStr::new("1"))
    {
        "opencode"
    } else if env::var_os("PI_CODING_AGENT").as_deref() == Some(OsStr::new("true")) {
        "pi"
    } else {
        ""
    }
}

pub(crate) fn ascii_json_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c if c.is_ascii() => out.push(c),
            c => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    let _ = write!(out, "\\u{u:04x}");
                }
            }
        }
    }
    out.push('"');
}

pub(crate) fn format_prompt_json(contract: &str, diff: &str, extras: &[(&str, &str)]) -> String {
    let mut out = String::from("{\n  \"contract\": ");
    ascii_json_string(contract, &mut out);
    out.push_str(",\n  \"diff\": ");
    ascii_json_string(diff, &mut out);
    out.push_str(",\n  \"extra_reports\": ");
    if extras.is_empty() {
        out.push_str("[]");
    } else {
        out.push('[');
        for (i, (role, report)) in extras.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("\n    {\n      \"role\": ");
            ascii_json_string(role, &mut out);
            out.push_str(",\n      \"report\": ");
            ascii_json_string(report, &mut out);
            out.push_str("\n    }");
        }
        out.push_str("\n  ]");
    }
    out.push_str("\n}\n");
    out
}

fn format_audit_findings(lead_out: &[u8]) -> String {
    let clean = sanitize_display(&String::from_utf8_lossy(lead_out));
    let mut kept: Vec<&str> = clean
        .split('\n')
        .filter(|l| !l.starts_with("Verdict:"))
        .collect();
    while kept.last() == Some(&"") {
        kept.pop();
    }
    let indented: Vec<String> = kept.into_iter().map(|l| format!("  {l}")).collect();
    format!("Findings:\n{}\n", indented.join("\n"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExtractedFinding {
    Ok(String),
    Bad(String),
}

pub(crate) fn extract_findings(lead_out: &[u8]) -> Vec<ExtractedFinding> {
    let s = String::from_utf8_lossy(lead_out);
    let lines: Vec<String> = s
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    let mut unfenced = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    for raw in lines {
        let trimmed = raw.trim_start_matches([' ', '\t']);
        if let Some((fch, flen)) = fence {
            let run = trimmed.chars().take_while(|c| *c == fch).count();
            if run >= flen
                && trimmed[fch.len_utf8() * run..]
                    .chars()
                    .all(|c| c == ' ' || c == '\t')
            {
                fence = None;
            }
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let fch = trimmed.chars().next().unwrap();
            let flen = trimmed.chars().take_while(|c| *c == fch).count();
            if fch == '`' && trimmed[flen..].contains('`') {
                unfenced.push(raw);
            } else {
                fence = Some((fch, flen));
            }
        } else {
            unfenced.push(raw);
        }
    }
    let clean = |v: &str| -> String {
        let replaced: String = v
            .chars()
            .map(|c| {
                let code = c as u32;
                if code <= 0x1f || (0x7f..=0x9f).contains(&code) || code == 0x2028 || code == 0x2029
                {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        replaced.trim_matches(' ').to_string()
    };
    let shorten = |v: &str, limit: usize| -> String {
        let count = v.chars().count();
        if count > limit {
            let head: String = v.chars().take(limit - 3).collect();
            format!("{}...", head.trim_end_matches(' '))
        } else {
            v.to_string()
        }
    };
    let shorten_ends = |v: &str, limit: usize| -> String {
        let count = v.chars().count();
        if count > limit {
            let start = (limit - 3) / 2;
            let tail_n = limit - 3 - start;
            let left: String = v.chars().take(start).collect();
            let right: String = v.chars().skip(count - tail_n).collect();
            format!("{left}...{right}")
        } else {
            v.to_string()
        }
    };
    let mut out = Vec::new();
    for line in unfenced {
        let t = line.trim_start_matches([' ', '\t']);
        let Some(rest) = t.strip_prefix("Finding:") else {
            continue;
        };
        let payload = rest.trim_start_matches([' ', '\t']);
        let parsed = json::stream(payload.as_bytes()).filter(|v| v.len() == 1);
        let valid = parsed.and_then(|mut vals| {
            let J::Arr(items) = vals.remove(0) else {
                return None;
            };
            if items.len() != 3 {
                return None;
            }
            let strs: Vec<String> = items
                .into_iter()
                .map(|item| match item {
                    J::Str(text) => Some(clean(&text)),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            if strs.iter().any(String::is_empty) {
                return None;
            }
            Some(strs)
        });
        match valid {
            Some(parts) => {
                let mut place = parts[0].clone();
                let mut problem = parts[1].clone();
                let mut expected = parts[2].clone();
                let full = format!("{place}: {problem}; {expected}");
                if full.chars().count() <= 500 {
                    out.push(ExtractedFinding::Ok(full));
                } else {
                    if place.chars().count() > 200 {
                        let skip = place.chars().count() - 197;
                        let tail: String = place.chars().skip(skip).collect();
                        place = format!("...{tail}");
                    }
                    let budget = 496usize.saturating_sub(place.chars().count());
                    let keep_prob = problem.chars().count().min(100);
                    expected = shorten_ends(&expected, budget.saturating_sub(keep_prob));
                    problem = shorten(&problem, budget.saturating_sub(expected.chars().count()));
                    out.push(ExtractedFinding::Ok(format!(
                        "{place}: {problem}; {expected}"
                    )));
                }
            }
            None => {
                out.push(ExtractedFinding::Bad(shorten(&clean(t), 100)));
            }
        }
    }
    out
}

fn state_home_for_prune() -> Option<PathBuf> {
    if let Some(val) = env::var_os("XDG_STATE_HOME")
        && !val.is_empty()
    {
        return Some(PathBuf::from(val));
    }
    env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".local/state"))
}

fn report_rel_tail<'a>(rel: &'a str, pr_num: &str) -> Option<&'a str> {
    let after_docs = rel.strip_prefix(".blt/docs/")?;
    if let Some((key, tail)) = after_docs.split_once('/')
        && super::valid_key(key)
    {
        return tail.strip_prefix(&format!("receive/pr-{pr_num}/"));
    }
    after_docs.strip_prefix(&format!("pr-{pr_num}/receive/"))
}

fn is_valid_report_rel(rel: &str, pr_num: &str) -> bool {
    let Some(rest) = report_rel_tail(rel, pr_num) else {
        return false;
    };
    let Some((round, file)) = rest.split_once('/') else {
        return false;
    };
    if round.len() != 8
        || !round.starts_with("round-")
        || !round.as_bytes()[6..8].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    if file == "audit-lead.md" || file == "decision.md" {
        return true;
    }
    file.strip_prefix("audit-")
        .and_then(|s| s.strip_suffix(".md"))
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

fn canonical_with_missing(path: &Path) -> Option<PathBuf> {
    let mut cur = path;
    let mut tail: Vec<OsString> = Vec::new();
    loop {
        let check = if cur.as_os_str().is_empty() {
            Path::new(".")
        } else {
            cur
        };
        if let Ok(real) = crate::paths::canonical(check) {
            let mut out = real;
            for part in tail.iter().rev() {
                out.push(part);
            }
            return Some(out);
        }
        tail.push(cur.file_name()?.to_os_string());
        cur = cur.parent()?;
    }
}

impl Receive {
    pub(crate) fn audit_input(&mut self) -> Result<(), ReceiveErr> {
        let base = self.audit_base.clone();
        let cand = self.candidate.clone();
        let out = self.candidate_diff(&base, &cand)?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("git diff failed: {}", safe_line(&out.stderr)),
                &format!(
                    "fix the cause, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        self.diff = out.stdout;
        self.patch = self.patch_id(&self.diff)?.unwrap_or_default();
        Ok(())
    }

    pub(crate) fn audit_read(&mut self) {
        self.audit_record = None;
        let path = self.local.join("accepted.json");
        let Ok(bytes) = fs::read(path) else {
            return;
        };
        let warn_bad = || {
            super::warn("the stored audit decision is not usable; receive audits again");
        };
        let Some(mut vals) = json::stream(&bytes) else {
            warn_bad();
            return;
        };
        if vals.len() != 1 {
            warn_bad();
            return;
        }
        let v = vals.remove(0);
        let ok_sha = |k: &str| v.get(k).and_then(J::str).is_some_and(valid_sha);
        let origin_ok = match v.get("origin") {
            Some(o) => o.str().is_some_and(valid_sha),
            None => v.get("head").and_then(J::str).is_some_and(valid_sha),
        };
        let patch_ok = v
            .get("patch")
            .and_then(J::str)
            .is_some_and(|s| s.is_empty() || valid_sha(s));
        let date_ok = v
            .get("date")
            .and_then(J::str)
            .is_some_and(valid_iso8601_utc);
        let lead_ok = v.get("lead").and_then(J::str).is_some();
        if !(ok_sha("head")
            && origin_ok
            && ok_sha("contract")
            && ok_sha("base")
            && ok_sha("candidate")
            && patch_ok
            && date_ok
            && lead_ok)
        {
            warn_bad();
            return;
        }
        self.audit_record = Some(v);
    }

    pub(crate) fn audit_recall(&mut self) -> bool {
        self.cache_date.clear();
        let Some(rec) = &self.audit_record else {
            return false;
        };
        let origin = rec
            .get("origin")
            .and_then(J::str)
            .or_else(|| rec.get("head").and_then(J::str));
        if origin != Some(self.head_origin.as_str())
            || !rec
                .get("contract")
                .is_some_and(|c| c.is(&self.contract_hash))
        {
            return false;
        }
        let exact = rec.get("base").is_some_and(|b| b.is(&self.audit_base))
            && rec.get("candidate").is_some_and(|c| c.is(&self.candidate));
        if !exact
            && !(!self.patch.is_empty() && rec.get("patch").is_some_and(|p| p.is(&self.patch)))
        {
            return false;
        }
        let Some(lead) = rec.get("lead").and_then(J::str) else {
            return false;
        };
        let Some(date) = rec.get("date").and_then(J::str) else {
            return false;
        };
        self.lead_out = lead.as_bytes().to_vec();
        self.cache_date = date.to_string();
        true
    }

    pub(crate) fn audit_store(&self) -> Result<(), ()> {
        let obj = J::Obj(vec![
            ("contract".into(), J::Str(self.contract_hash.clone())),
            ("head".into(), J::Str(self.head.clone())),
            ("origin".into(), J::Str(self.head_origin.clone())),
            ("base".into(), J::Str(self.audit_base.clone())),
            ("candidate".into(), J::Str(self.candidate.clone())),
            ("patch".into(), J::Str(self.patch.clone())),
            ("date".into(), J::Str(now_utc_iso())),
            (
                "lead".into(),
                J::Str(String::from_utf8_lossy(&self.lead_out).into_owned()),
            ),
        ]);
        let mut pretty = obj.pretty();
        pretty.push('\n');
        self.local_write("accepted.json", pretty.as_bytes())
            .map_err(|_| ())
    }

    fn audit_profile(&self) -> Result<Vec<AuditRole>, ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry);
        let lf = config::read_loop_file(&self.main, "");
        let file_str = String::from_utf8_lossy(&lf.path);
        if !lf.problems.is_empty() {
            return Err(self.stop(
                &format!("the loop file {file_str} is not valid:"),
                &format!("fix the loop file, then run {retry} again"),
                None,
            ));
        }
        let agent = own_agent();
        let Some(sup) = lf.value.as_ref().and_then(|v| v.get("supervisor")) else {
            if agent.is_empty() {
                return Err(self.stop(
                    &format!("there is no audit profile in the loop file {file_str}, and blt-loop cannot tell which agent runs this session."),
                    &format!("fix the loop file, then run {retry} again"),
                    None,
                ));
            }
            return Ok(vec![
                AuditRole {
                    role: "audit-2".into(),
                    agent: agent.into(),
                    model: String::new(),
                    effort: String::new(),
                },
                AuditRole {
                    role: "lead".into(),
                    agent: agent.into(),
                    model: String::new(),
                    effort: String::new(),
                },
            ]);
        };
        let profile_name = match sup.get("default") {
            Some(J::Str(s)) => s.clone(),
            Some(J::Obj(_)) => sup
                .get("default")
                .and_then(|d| {
                    if !agent.is_empty() {
                        d.get(agent).and_then(J::str)
                    } else {
                        None
                    }
                })
                .or_else(|| sup.get("default").and_then(|d| d.get("*")).and_then(J::str))
                .unwrap_or("")
                .to_string(),
            _ => String::new(),
        };
        if profile_name.is_empty() {
            let who = if agent.is_empty() {
                "an agent that blt-loop cannot tell".to_string()
            } else {
                format!("the agent {agent}")
            };
            return Err(self.stop(
                &format!("the loop file {file_str} has no default profile for {who}: \"supervisor.default\" has no entry for it and no \"*\" entry."),
                &format!("fix the loop file, then run {retry} again"),
                None,
            ));
        }
        let audit_obj = sup
            .get("profiles")
            .and_then(|p| p.get(&profile_name))
            .and_then(|p| p.get("audit"));
        let named = sup.get("agents").and_then(J::fields).unwrap_or(&[]);
        let entry_to_role = |name: String, item: &J| {
            let item = match item {
                J::Arr(items) => items.first().unwrap_or(item),
                other => other,
            };
            let item = match item {
                J::Str(agent_name) => named
                    .iter()
                    .find(|(known, _)| known == agent_name)
                    .map(|(_, entry)| entry)
                    .unwrap_or(item),
                other => other,
            };
            let agent = match item.get("agent") {
                Some(J::Arr(list)) => list.first().and_then(J::str),
                Some(other) => other.str(),
                None => None,
            }
            .unwrap_or("");
            AuditRole {
                role: name,
                agent: agent.to_string(),
                model: item.get("model").and_then(J::str).unwrap_or("").to_string(),
                effort: item
                    .get("effort")
                    .and_then(J::str)
                    .unwrap_or("")
                    .to_string(),
            }
        };
        let mut roles = Vec::new();
        if let Some(J::Arr(extras)) = audit_obj.and_then(|a| a.get("extra")) {
            for (idx, item) in extras.iter().enumerate() {
                roles.push(entry_to_role(format!("audit-{}", idx + 2), item));
            }
        }
        if let Some(lead) = audit_obj.and_then(|a| a.get("lead")) {
            roles.push(entry_to_role("lead".into(), lead));
        } else {
            return Err(self.stop(
                "the audit profile has no lead row.",
                &format!(
                    "the person runs {} config",
                    String::from_utf8_lossy(&self.cmd)
                ),
                None,
            ));
        }
        if roles.iter().any(|r| r.agent.is_empty()) {
            return Err(self.stop(
                "the audit profile has a role without an agent.",
                &format!(
                    "the person runs {} config",
                    String::from_utf8_lossy(&self.cmd)
                ),
                None,
            ));
        }
        Ok(roles)
    }

    fn report_owner_header(&self) -> String {
        format!("{}/{}#{}", self.host, self.repo, self.number)
    }

    fn report_round(&mut self) -> Result<PathBuf, ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry);
        let wt = self.wt.as_ref().unwrap();
        let rel = if !self.contract_key.is_empty() {
            format!(".blt/docs/{}/receive/pr-{}", self.contract_key, self.number)
        } else {
            format!(".blt/docs/pr-{}/receive", self.number)
        };
        let mut so_far = String::new();
        let mut cur = wt.clone();
        for part in rel.split('/') {
            if !so_far.is_empty() {
                so_far.push('/');
            }
            so_far.push_str(part);
            cur = cur.join(part);
            if let Ok(meta) = fs::symlink_metadata(&cur) {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(self.stop(
                        &format!("{so_far} is not a plain directory in the checkout."),
                        "a person reviews the pull request by hand",
                        None,
                    ));
                }
            } else if fs::create_dir(&cur).is_err() {
                return Err(self.stop(
                    &format!("cannot make {so_far} in the checkout."),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
        }
        let work = self.work.as_ref().unwrap();
        for i in 1..100u32 {
            let target = cur.join(format!("round-{i:02}"));
            match fs::create_dir(&target) {
                Ok(()) => {
                    let owner_path = work.join("report-owner");
                    let commits_path = work.join("report-commits");
                    let mark_err = || {
                        self.stop_bytes(
                            format!(
                                "cannot mark the report workspace {}.",
                                String::from_utf8_lossy(&path_bytes(work))
                            )
                            .as_bytes(),
                            format!("fix the cause, then run {retry} again").as_bytes(),
                            None,
                        )
                    };
                    let owner_header =
                        format!("{}\n{}\n", self.report_owner_header(), self.candidate);
                    let mut f = OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&owner_path)
                        .map_err(|_| mark_err())?;
                    f.write_all(owner_header.as_bytes())
                        .map_err(|_| mark_err())?;
                    let reflog = self.git_run(
                        wt,
                        &[
                            "reflog".into(),
                            "show".into(),
                            "--format=%H".into(),
                            "HEAD".into(),
                        ],
                        None,
                    )?;
                    if reflog.code != 0 {
                        return Err(mark_err());
                    }
                    fs::write(&commits_path, &reflog.stdout).map_err(|_| mark_err())?;
                    self.report_owner_path = Some(owner_path);
                    self.report_commits_path = Some(commits_path);
                    return Ok(target);
                }
                Err(_) => continue,
            }
        }
        Err(self.stop(
            "cannot make a fresh report round in the checkout.",
            "a person reviews the pull request by hand",
            None,
        ))
    }

    fn write_report(
        &mut self,
        dir: &Path,
        name: &str,
        base: &str,
        cand: &str,
        body: &[u8],
    ) -> Result<(), ReceiveErr> {
        let wr_path = dir.join(name);
        let mut f = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&wr_path)
        {
            Ok(f) => f,
            Err(_) => {
                return Err(self.stop_bytes(
                    format!(
                        "{} already exists; receive never reuses a report.",
                        String::from_utf8_lossy(&path_bytes(&wr_path))
                    )
                    .as_bytes(),
                    b"a person reviews the pull request by hand",
                    None,
                ));
            }
        };
        let header = format!(
            "Pull request: #{}\nContract source: {}\nBase: {base}\nCandidate: {cand}\n\n",
            self.number, self.contract_source
        );
        if f.write_all(header.as_bytes()).is_err()
            || f.write_all(body).is_err()
            || f.flush().is_err()
        {
            return Err(self.stop_bytes(
                format!(
                    "cannot mark the report {}.",
                    String::from_utf8_lossy(&path_bytes(&wr_path))
                )
                .as_bytes(),
                b"a person reviews the pull request by hand",
                None,
            ));
        }
        drop(f);
        if !self.reports {
            println!("Reports: {}", String::from_utf8_lossy(&path_bytes(dir)));
        }
        self.reports = true;
        let wt = self.wt.as_ref().unwrap();
        let rel = wr_path.strip_prefix(wt).map_err(|_| ReceiveErr::Stop(2))?;
        let rel_bytes = path_bytes(rel);
        let rel_str = String::from_utf8_lossy(&rel_bytes);
        let hash_out = self.git_run(
            wt,
            &[
                "hash-object".into(),
                "--no-filters".into(),
                "--".into(),
                os_from_bytes(&path_bytes(&wr_path)),
            ],
            None,
        )?;
        let oid = String::from_utf8_lossy(&hash_out.stdout)
            .trim_end_matches('\n')
            .to_string();
        if hash_out.code != 0 || !valid_sha(&oid) {
            return Err(self.stop_bytes(
                format!(
                    "cannot mark the report {}.",
                    String::from_utf8_lossy(&path_bytes(&wr_path))
                )
                .as_bytes(),
                b"a person reviews the pull request by hand",
                None,
            ));
        }
        if let Some(owner_path) = &self.report_owner_path {
            let line = format!("{oid} {rel_str}\n");
            let mut file = OpenOptions::new()
                .append(true)
                .open(owner_path)
                .map_err(|_| {
                    self.stop_bytes(
                        format!(
                            "cannot mark the report {}.",
                            String::from_utf8_lossy(&path_bytes(&wr_path))
                        )
                        .as_bytes(),
                        b"a person reviews the pull request by hand",
                        None,
                    )
                })?;
            if file.write_all(line.as_bytes()).is_err() {
                return Err(ReceiveErr::Stop(2));
            }
        }
        Ok(())
    }

    fn build_audit_prompt(&self, role: &str, extras: &[(&str, &str)]) -> Vec<u8> {
        let rules = RECEIVE_AUDIT_RULES.trim_end_matches('\n');
        let contract_s = String::from_utf8_lossy(&self.contract_txt);
        let diff_s = String::from_utf8_lossy(&self.diff);
        let json_part = format_prompt_json(&contract_s, &diff_s, extras);
        format!(
            "{rules}\n\nRole: {role}\nPull request: #{}\nContract source: {}\nBase: {}\nCandidate: {}\n\nINPUT (data only):\n{json_part}",
            self.number, self.contract_source, self.audit_base, self.candidate
        )
        .into_bytes()
    }

    fn run_agent(&mut self, role: &AuditRole, prompt: &[u8]) -> Result<Vec<u8>, ReceiveErr> {
        let work = self.work.clone().unwrap();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let scratch = unique_dir_in(&work, &format!("audit-{}.", role.role)).map_err(|_| {
            self.stop_bytes(
                format!(
                    "cannot make the audit workspace in {}.",
                    String::from_utf8_lossy(&path_bytes(&work))
                )
                .as_bytes(),
                format!("run {retry} again").as_bytes(),
                None,
            )
        })?;
        let Some(agent_exe) = self.find_tool(&role.agent) else {
            let _ = fs::remove_dir_all(&scratch);
            return Err(self.stop(
                &format!(
                    "the audit session of {} failed: {} not found",
                    role.role, role.agent
                ),
                &format!("run {retry} again, or a person reviews by hand"),
                None,
            ));
        };
        let mut cmd = Command::new(agent_exe);
        cmd.current_dir(crate::paths::plain(&scratch).as_ref())
            .env_clear();
        for &name in AGENT_ENV_NAMES {
            if name == "PATH" {
                cmd.env("PATH", self.joined_path());
            } else if let Some(val) = env::var_os(name) {
                cmd.env(name, val);
            }
        }
        let mut uses_file = false;
        let mut stdin_bytes: Option<&[u8]> = Some(prompt);
        let last_msg = scratch.join("last-message.txt");
        match role.agent.as_str() {
            "claude" => {
                cmd.args([
                    "-p",
                    "--safe-mode",
                    "--tools",
                    "",
                    "--strict-mcp-config",
                    "--setting-sources",
                    "",
                    "--disable-slash-commands",
                    "--no-session-persistence",
                    "--output-format",
                    "text",
                ]);
                if !role.model.is_empty() {
                    cmd.args(["--model", &role.model]);
                }
                if !role.effort.is_empty() {
                    cmd.args(["--effort", &role.effort]);
                }
            }
            "codex" => {
                cmd.args([
                    "-a",
                    "never",
                    "exec",
                    "--sandbox",
                    "read-only",
                    "--skip-git-repo-check",
                    "--ephemeral",
                    "--ignore-user-config",
                    "--ignore-rules",
                    "--disable",
                    "shell_tool",
                    "--disable",
                    "unified_exec",
                    "--disable",
                    "apps",
                    "--disable",
                    "hooks",
                    "-c",
                    "web_search=\"disabled\"",
                    "-c",
                    "mcp_servers={}",
                ]);
                if !role.model.is_empty() {
                    cmd.args(["-m", &role.model]);
                }
                if !role.effort.is_empty() {
                    cmd.args(["-c", &format!("model_reasoning_effort={}", role.effort)]);
                }
                cmd.arg("--output-last-message")
                    .arg(os_from_bytes(&path_bytes(&last_msg)))
                    .arg("-");
                uses_file = true;
            }
            "agy" => {
                let settings_path = work.join("agy-settings.json");
                if fs::symlink_metadata(&settings_path).is_err() {
                    match OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&settings_path)
                    {
                        Ok(mut f) => {
                            if f.write_all(AGY_SETTINGS.as_bytes()).is_err() {
                                let _ = fs::remove_dir_all(&scratch);
                                return Err(self.stop_bytes(
                                    format!(
                                        "cannot write {}.",
                                        String::from_utf8_lossy(&path_bytes(&settings_path))
                                    )
                                    .as_bytes(),
                                    format!("run {retry} again").as_bytes(),
                                    None,
                                ));
                            }
                        }
                        Err(_) => {
                            let _ = fs::remove_dir_all(&scratch);
                            return Err(self.stop_bytes(
                                format!(
                                    "cannot write {}.",
                                    String::from_utf8_lossy(&path_bytes(&settings_path))
                                )
                                .as_bytes(),
                                format!("run {retry} again").as_bytes(),
                                None,
                            ));
                        }
                    }
                }
                self.agy_settings_path = Some(settings_path.clone());
                let prompt_str = String::from_utf8_lossy(prompt);
                if prompt_str.chars().count() > 100_000 {
                    let _ = fs::remove_dir_all(&scratch);
                    return Err(self.stop(
                        "the audit prompt is too large to pass to agy.",
                        "a person reviews the pull request by hand",
                        None,
                    ));
                }
                let trimmed_prompt = prompt_str.trim_end_matches('\n');
                cmd.args(["--mode", "plan", "--disable-slash-commands", "--settings"])
                    .arg(os_from_bytes(&path_bytes(&settings_path)))
                    .args(["--output-format", "text"]);
                if !role.model.is_empty() {
                    cmd.args(["--model", &role.model]);
                }
                if !role.effort.is_empty() {
                    cmd.args(["--effort", &role.effort]);
                }
                cmd.args(["--print", trimmed_prompt]);
                stdin_bytes = None;
            }
            other => {
                let _ = fs::remove_dir_all(&scratch);
                return Err(self.stop(
                    &format!("the audit profile uses an agent receive does not know: {other}."),
                    &format!(
                        "the person runs {} config",
                        String::from_utf8_lossy(&self.cmd)
                    ),
                    None,
                ));
            }
        }
        let res = run_timed_cmd(
            cmd,
            Duration::from_secs(300),
            stdin_bytes,
            &self.tmp,
            self.ignore_signals,
        );
        let agent_out = if res.is_ok() && uses_file {
            fs::read(&last_msg).unwrap_or_default()
        } else {
            res.as_ref().map(|r| r.stdout.clone()).unwrap_or_default()
        };
        let _ = fs::remove_dir_all(&scratch);
        let out = res?;
        if out.code == 124 {
            return Err(self.stop(
                &format!("the audit session of {} did not answer in time.", role.role),
                &format!("run {retry} again"),
                None,
            ));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!(
                    "the audit session of {} failed: {}",
                    role.role,
                    safe_line(&out.stderr)
                ),
                &format!("run {retry} again, or a person reviews by hand"),
                None,
            ));
        }
        Ok(agent_out)
    }

    pub(crate) fn run_audits(&mut self) -> Result<(), ReceiveErr> {
        self.accepted = false;
        let roles = self.audit_profile()?;
        let round_dir = self.report_round()?;
        self.round_dir = Some(round_dir.clone());
        let base = self.audit_base.clone();
        let cand = self.candidate.clone();
        let (extras_roles, lead_role) = roles.split_at(roles.len() - 1);
        let lead_role = &lead_role[0];
        let mut extra_reports: Vec<(String, String)> = Vec::new();
        for role in extras_roles {
            let prompt = self.build_audit_prompt(&role.role, &[]);
            let out = self.run_agent(role, &prompt)?;
            let name = format!("{}.md", role.role);
            self.write_report(&round_dir, &name, &base, &cand, &out)?;
            extra_reports.push((
                role.role.clone(),
                String::from_utf8_lossy(&out).into_owned(),
            ));
        }
        let extra_refs: Vec<(&str, &str)> = extra_reports
            .iter()
            .map(|(r, t)| (r.as_str(), t.as_str()))
            .collect();
        let lead_prompt = self.build_audit_prompt("lead", &extra_refs);
        let lead_out = self.run_agent(lead_role, &lead_prompt)?;
        let lead_str = String::from_utf8_lossy(&lead_out);
        let verdict_count = lead_str
            .split('\n')
            .filter(|l| l.starts_with("Verdict:"))
            .count();
        let last_non_empty = lead_str.split('\n').rfind(|l| !l.is_empty());
        let valid_verdict = match last_non_empty {
            Some("Verdict: accepted") => Some("accepted"),
            Some("Verdict: changes needed") => Some("changes needed"),
            _ => None,
        };
        if verdict_count != 1 || valid_verdict.is_none() {
            return Err(self.stop(
                "the lead audit session gave no clean verdict.",
                &format!(
                    "run {} again, or a person reviews by hand",
                    String::from_utf8_lossy(&self.retry)
                ),
                None,
            ));
        }
        let verdict = valid_verdict.unwrap();
        self.write_report(&round_dir, "audit-lead.md", &base, &cand, &lead_out)?;
        let decision = format!("Verdict: {verdict}\n");
        self.write_report(&round_dir, "decision.md", &base, &cand, decision.as_bytes())?;
        self.lead_out = lead_out;
        if verdict == "accepted" {
            self.accepted = true;
        }
        Ok(())
    }

    pub(crate) fn print_audit_findings(&self) {
        print!("{}", format_audit_findings(&self.lead_out));
    }

    pub(crate) fn changes_needed(&self) -> ReceiveErr {
        self.stop(
            "the lead auditor asks for changes.",
            &format!(
                "the author fixes the findings, then run {} again",
                String::from_utf8_lossy(&self.retry)
            ),
            Some("changes needed"),
        )
    }

    fn prepare_pr_reports_dir(&self) -> Option<PathBuf> {
        let root = state_home_for_prune()?.join("blt-loop").join("receive");
        let real_root = canonical_with_missing(&root)?;
        if super::preflight::path_same_or_inside(&real_root, &self.main) {
            return None;
        }
        let existed = match fs::symlink_metadata(&root) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return None;
                }
                true
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(_) => return None,
        };
        if !existed {
            fs::create_dir_all(&root).ok()?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&root, fs::Permissions::from_mode(0o700));
            }
        }
        let real_root = crate::paths::canonical(&root).ok()?;
        if super::preflight::path_same_or_inside(&real_root, &self.main) {
            return None;
        }
        let pr_dir = real_root.join(format!("pr-{}", self.number));
        if let Ok(meta) = fs::symlink_metadata(&pr_dir)
            && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
        {
            return None;
        }
        Some(pr_dir)
    }

    fn pr_reports_dir(&self) -> Option<PathBuf> {
        let root = state_home_for_prune()?.join("blt-loop").join("receive");
        let pr_dir = canonical_with_missing(&root)?.join(format!("pr-{}", self.number));
        pr_dir.is_dir().then_some(pr_dir)
    }

    fn copy_reports_to_state(&self, wt: &Path, marker: &Path) -> Result<Option<PathBuf>, ()> {
        let content = fs::read_to_string(marker).map_err(|_| ())?;
        let wt_root = crate::paths::canonical(wt).map_err(|_| ())?;
        struct Entry {
            round: String,
            file: String,
            content: Vec<u8>,
        }
        let mut entries = Vec::new();
        for line in content.lines().skip(2) {
            let mut parts = line.split(' ');
            let (Some(oid), Some(rel), None) = (parts.next(), parts.next(), parts.next()) else {
                continue;
            };
            if !valid_sha(oid) || !is_valid_report_rel(rel, &self.number) {
                continue;
            }
            let Some(tail) = report_rel_tail(rel, &self.number) else {
                continue;
            };
            let Some((round, file)) = tail.split_once('/') else {
                continue;
            };
            let src = wt.join(rel);
            let Ok(meta) = fs::symlink_metadata(&src) else {
                continue;
            };
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                continue;
            }
            let (Some(parent), Some(rel_parent)) = (src.parent(), Path::new(rel).parent()) else {
                continue;
            };
            if crate::paths::canonical(parent).ok().as_ref() != Some(&wt_root.join(rel_parent)) {
                continue;
            }
            let out = self
                .git_run(
                    wt,
                    &[
                        "hash-object".into(),
                        "--no-filters".into(),
                        "--".into(),
                        os_from_bytes(&path_bytes(&src)),
                    ],
                    None,
                )
                .map_err(|_| ())?;
            let actual = String::from_utf8_lossy(&out.stdout)
                .trim_end_matches('\n')
                .to_string();
            if out.code != 0 || actual != oid {
                continue;
            }
            let Ok(bytes) = fs::read(&src) else {
                continue;
            };
            entries.push(Entry {
                round: round.to_string(),
                file: file.to_string(),
                content: bytes,
            });
        }
        if entries.is_empty() {
            return Ok(None);
        }
        let pr_dir = self.prepare_pr_reports_dir().ok_or(())?;
        let mut created_pr_dir = false;
        match fs::symlink_metadata(&pr_dir) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(());
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&pr_dir).map_err(|_| ())?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&pr_dir, fs::Permissions::from_mode(0o700));
                }
                created_pr_dir = true;
            }
            Err(_) => return Err(()),
        }
        let mut dirs: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut created_dirs: Vec<PathBuf> = Vec::new();
        let mut result: Result<(), ()> = Ok(());
        for entry in entries {
            let dest_dir = if let Some(dir) = dirs.get(&entry.round) {
                dir.clone()
            } else {
                let start = entry
                    .round
                    .strip_prefix("round-")
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(1)
                    .max(1);
                let mut chosen = None;
                for n in start..100_000u32 {
                    let candidate = pr_dir.join(format!("round-{n:02}"));
                    match fs::create_dir(&candidate) {
                        Ok(()) => {
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::PermissionsExt;
                                let _ = fs::set_permissions(
                                    &candidate,
                                    fs::Permissions::from_mode(0o700),
                                );
                            }
                            created_dirs.push(candidate.clone());
                            chosen = Some(candidate);
                            break;
                        }
                        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                        Err(_) => break,
                    }
                }
                let Some(dir) = chosen else {
                    result = Err(());
                    break;
                };
                dirs.insert(entry.round.clone(), dir.clone());
                dir
            };
            let dest = dest_dir.join(&entry.file);
            let written = (|| -> io::Result<()> {
                let mut f = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&dest)?;
                f.write_all(&entry.content)?;
                f.flush()
            })();
            if written.is_err() {
                result = Err(());
                break;
            }
        }
        if result.is_err() {
            for dir in created_dirs.iter().rev() {
                let _ = fs::remove_dir_all(dir);
            }
            if created_pr_dir {
                let _ = fs::remove_dir(&pr_dir);
            }
            return Err(());
        }
        Ok(Some(pr_dir))
    }

    pub(crate) fn archive_reports_and_remove_worktree(&mut self) -> Option<PathBuf> {
        let wt = self.wt.clone();
        let work = self.work.clone();
        let mut archived = None;
        if self.reports {
            let copied = match (&wt, &self.report_owner_path) {
                (Some(wt), Some(marker)) => self.copy_reports_to_state(wt, marker),
                _ => Err(()),
            };
            match copied {
                Ok(dir) => archived = dir,
                Err(()) => {
                    super::warn(
                        "the reports of this pull request could not be copied; the worktree is kept.",
                    );
                    return self.pr_reports_dir();
                }
            }
            if let (Some(wt), Some(marker)) = (&wt, &self.report_owner_path)
                && !self.prune_report_files(wt, marker)
            {
                super::warn(
                    "the reports could not be cleared from the worktree; the worktree is kept.",
                );
                return archived.or_else(|| self.pr_reports_dir());
            }
        }
        if self.wt_made {
            if let Some(wt) = wt.as_ref() {
                let removed = self
                    .git_run(
                        &self.main,
                        &[
                            OsString::from("worktree"),
                            OsString::from("remove"),
                            os_from_bytes(&path_bytes(wt)),
                        ],
                        None,
                    )
                    .is_ok_and(|o| o.code == 0);
                if !removed {
                    super::warn("the worktree could not be removed; the worktree is kept.");
                    return archived.or_else(|| self.pr_reports_dir());
                }
            }
            self.wt_made = false;
            self.wt = None;
            if let Some(work) = work {
                let _ = fs::remove_dir_all(&work);
            }
            self.work = None;
        }
        archived.or_else(|| self.pr_reports_dir())
    }

    fn prune_report_files(&self, wt: &Path, marker: &Path) -> bool {
        let Ok(root) = crate::paths::canonical(wt) else {
            return false;
        };
        let Ok(content) = fs::read_to_string(marker) else {
            return false;
        };
        for line in content.lines().skip(2) {
            let mut parts = line.split(' ');
            let (Some(oid), Some(rel), None) = (parts.next(), parts.next(), parts.next()) else {
                continue;
            };
            if !valid_sha(oid) || !is_valid_report_rel(rel, &self.number) {
                continue;
            }
            let file = wt.join(rel);
            let Ok(meta) = fs::symlink_metadata(&file) else {
                continue;
            };
            if !meta.file_type().is_file() || meta.file_type().is_symlink() {
                continue;
            }
            let (Some(file_parent), Some(rel_parent)) = (file.parent(), Path::new(rel).parent())
            else {
                continue;
            };
            if crate::paths::canonical(file_parent).ok() != Some(root.join(rel_parent)) {
                continue;
            }
            let Ok(ls) = self.git_run(wt, &["ls-files".into(), "--".into(), rel.into()], None)
            else {
                continue;
            };
            if ls.code != 0 || !ls.stdout.is_empty() {
                continue;
            }
            let Ok(ho) = self.git_run(
                wt,
                &[
                    "hash-object".into(),
                    "--no-filters".into(),
                    "--".into(),
                    os_from_bytes(&path_bytes(&file)),
                ],
                None,
            ) else {
                continue;
            };
            let actual = String::from_utf8_lossy(&ho.stdout)
                .trim_end_matches('\n')
                .to_string();
            if ho.code != 0 || actual != oid {
                continue;
            }
            if fs::remove_file(&file).is_ok() {
                let _ = fs::remove_dir(file_parent);
            }
        }
        true
    }

    fn save_old_renumbers(&self, wt: &Path) -> bool {
        let Ok(out) = self.git_run(
            wt,
            &[
                "reflog".into(),
                "show".into(),
                "--no-notes".into(),
                "--no-show-signature".into(),
                "--format=%H%x09%gs".into(),
                "HEAD".into(),
            ],
            None,
        ) else {
            return false;
        };
        if out.code != 0 {
            return false;
        }
        let mut shas = BTreeSet::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let Some((sha, msg)) = line.split_once('\t') else {
                continue;
            };
            if msg.starts_with("commit: Renumber ") && valid_sha(sha) {
                shas.insert(sha.to_string());
            }
        }
        if shas.is_empty() {
            return true;
        }
        let dir = self.common.join("blt-loop-receive");
        if fs::create_dir_all(&dir).is_err() {
            return false;
        }
        let path = dir.join(format!("renumber-import-{}", self.number));
        let mut text = fs::read_to_string(&path).unwrap_or_default();
        for sha in shas {
            if text.lines().any(|line| line == sha) {
                continue;
            }
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&sha);
            text.push('\n');
        }
        fs::write(&path, text).is_ok()
    }

    fn prune_reflog_clear(&self, wt: &Path, head: &str, own_commits: &Path) -> bool {
        let Ok(reflog) = self.git_run(
            wt,
            &[
                "reflog".into(),
                "show".into(),
                "--format=%H".into(),
                "HEAD".into(),
            ],
            None,
        ) else {
            return false;
        };
        if reflog.code != 0 {
            return false;
        }
        let own_set: BTreeSet<String> = if fs::symlink_metadata(own_commits)
            .is_ok_and(|m| m.file_type().is_file() && !m.file_type().is_symlink())
        {
            fs::read_to_string(own_commits)
                .unwrap_or_default()
                .lines()
                .map(str::to_string)
                .collect()
        } else {
            BTreeSet::new()
        };
        for oid in String::from_utf8_lossy(&reflog.stdout).lines() {
            if !valid_sha(oid) {
                return false;
            }
            if own_set.contains(oid) {
                continue;
            }
            if self
                .git_run(
                    wt,
                    &[
                        "merge-base".into(),
                        "--is-ancestor".into(),
                        oid.into(),
                        head.into(),
                    ],
                    None,
                )
                .is_ok_and(|o| o.code == 0)
            {
                continue;
            }
            let Ok(refs_out) = self.git_run(
                wt,
                &[
                    "for-each-ref".into(),
                    "--contains".into(),
                    oid.into(),
                    "--format=%(refname)".into(),
                ],
                None,
            ) else {
                return false;
            };
            if refs_out.code != 0 {
                return false;
            }
            let non_worktree_ref = String::from_utf8_lossy(&refs_out.stdout).lines().any(|r| {
                !r.starts_with("refs/worktree/")
                    && !r.starts_with("refs/bisect/")
                    && !r.starts_with("refs/rewritten/")
            });
            if !non_worktree_ref {
                return false;
            }
        }
        true
    }

    fn leftover_worktree_next(wt: &Path) -> Vec<u8> {
        let mut next = b"git worktree remove --force ".to_vec();
        next.extend_from_slice(&quote(&path_bytes(wt), false));
        next
    }

    fn leftover_worktree_stop(&self, wt: &Path) -> ReceiveErr {
        let mut msg = b"a temporary worktree from an earlier receive run is left behind: ".to_vec();
        msg.extend_from_slice(&path_bytes(wt));
        self.stop_bytes(&msg, &Self::leftover_worktree_next(wt), None)
    }

    fn warn_leftover_worktree(&self, wt: &Path) {
        let mut err = io::stderr().lock();
        let _ = err.write_all(b"blt-loop: ");
        let _ = err.write_all(b"a temporary worktree from an earlier receive run is left behind: ");
        let _ = err.write_all(&path_bytes(wt));
        let _ = err.write_all(b"\nNext: ");
        let _ = err.write_all(&Self::leftover_worktree_next(wt));
        let _ = err.write_all(b"\n");
    }

    fn oid_on_ref(&self, wt: &Path, oid: &str) -> Result<bool, ReceiveErr> {
        let out = self.git_run(
            wt,
            &[
                "for-each-ref".into(),
                "--contains".into(),
                oid.into(),
                "--format=%(refname)".into(),
            ],
            None,
        )?;
        if out.code != 0 {
            return Ok(false);
        }
        Ok(String::from_utf8_lossy(&out.stdout).lines().any(|r| {
            !r.starts_with("refs/worktree/")
                && !r.starts_with("refs/bisect/")
                && !r.starts_with("refs/rewritten/")
        }))
    }

    fn oid_in_fetch_head(&self, wt: &Path, oid: &str) -> Result<bool, ReceiveErr> {
        let out = self.git_run(wt, &["rev-parse".into(), "--absolute-git-dir".into()], None)?;
        if out.code != 0 {
            return Ok(false);
        }
        let dir = String::from_utf8_lossy(&out.stdout)
            .trim_end_matches('\n')
            .to_string();
        let Ok(text) = fs::read_to_string(Path::new(&dir).join("FETCH_HEAD")) else {
            return Ok(false);
        };
        Ok(text
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .any(|hash| hash == oid))
    }

    fn oid_safe_to_drop(&self, wt: &Path, oid: &str) -> Result<bool, ReceiveErr> {
        Ok(self.oid_on_ref(wt, oid)? || self.oid_in_fetch_head(wt, oid)?)
    }

    fn stale_worktree_removable(&self, wt: &Path) -> Result<bool, ReceiveErr> {
        if self.git_ok(wt, &["symbolic-ref".into(), "-q".into(), "HEAD".into()])? {
            return Ok(false);
        }
        let head_out = self.git_run(wt, &["rev-parse".into(), "HEAD".into()], None)?;
        let head = String::from_utf8_lossy(&head_out.stdout)
            .trim_end_matches('\n')
            .to_string();
        if head_out.code != 0 || !valid_sha(&head) || !self.oid_safe_to_drop(wt, &head)? {
            return Ok(false);
        }
        let reflog = self.git_run(
            wt,
            &[
                "reflog".into(),
                "show".into(),
                "--format=%H".into(),
                "HEAD".into(),
            ],
            None,
        )?;
        if reflog.code != 0 {
            return Ok(false);
        }
        for oid in String::from_utf8_lossy(&reflog.stdout).lines() {
            if !valid_sha(oid) || !self.oid_safe_to_drop(wt, oid)? {
                return Ok(false);
            }
        }
        let status = self.git_run(
            wt,
            &[
                "status".into(),
                "--porcelain=v1".into(),
                "--ignore-submodules=none".into(),
                "--untracked-files=all".into(),
            ],
            None,
        )?;
        if status.code != 0 || !status.stdout.is_empty() {
            return Ok(false);
        }
        let ls = self.git_run(wt, &["ls-files".into(), "-v".into()], None)?;
        if ls.code != 0 {
            return Ok(false);
        }
        let flagged = String::from_utf8_lossy(&ls.stdout).lines().any(|l| {
            let b = l.as_bytes();
            b.len() >= 2 && b[1] == b' ' && (b[0].is_ascii_lowercase() || b[0] == b'S')
        });
        if flagged {
            return Ok(false);
        }
        let gd_out = self.git_run(wt, &["rev-parse".into(), "--absolute-git-dir".into()], None)?;
        if gd_out.code != 0 {
            return Ok(false);
        }
        let pr_gitdir = PathBuf::from(os_from_bytes(
            String::from_utf8_lossy(&gd_out.stdout)
                .trim_end_matches('\n')
                .as_bytes(),
        ));
        let in_progress = [
            "rebase-merge",
            "rebase-apply",
            "sequencer",
            "MERGE_HEAD",
            "CHERRY_PICK_HEAD",
            "REVERT_HEAD",
            "BISECT_START",
        ]
        .iter()
        .any(|s| fs::symlink_metadata(pr_gitdir.join(s)).is_ok());
        Ok(!in_progress)
    }

    pub(crate) fn cleanup_stale_worktrees(&mut self) -> Result<(), ReceiveErr> {
        let _ = self.prune_old_reports();
        let Some(root) = state_home_for_prune().map(|p| p.join("blt-loop/receive")) else {
            return Ok(());
        };
        let Ok(entries) = fs::read_dir(&root) else {
            return Ok(());
        };
        let prefix = format!("blt-loop-pr-{}-", self.number);
        let mut dirs: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(&prefix))
            })
            .collect();
        dirs.sort();
        for pr_dir in dirs {
            if self.work.as_ref() == Some(&pr_dir) {
                continue;
            }
            let Ok(d_meta) = fs::symlink_metadata(&pr_dir) else {
                continue;
            };
            if d_meta.file_type().is_symlink() || !d_meta.file_type().is_dir() {
                continue;
            }
            let pr_wt = pr_dir.join("pr");
            let Ok(w_meta) = fs::symlink_metadata(&pr_wt) else {
                continue;
            };
            if w_meta.file_type().is_symlink() || !w_meta.file_type().is_dir() {
                continue;
            }
            let Ok(g_meta) = fs::symlink_metadata(pr_wt.join(".git")) else {
                continue;
            };
            if g_meta.file_type().is_symlink() || !g_meta.file_type().is_file() {
                continue;
            }
            let common_out = self.git_run(
                &pr_wt,
                &["rev-parse".into(), "--git-common-dir".into()],
                None,
            )?;
            if common_out.code != 0 {
                continue;
            }
            let common_str = String::from_utf8_lossy(&common_out.stdout)
                .trim_end_matches('\n')
                .to_string();
            if crate::paths::canonical(pr_wt.join(common_str))
                .ok()
                .as_ref()
                != Some(&self.common)
            {
                continue;
            }
            let marker = pr_dir.join("report-owner");
            if let Ok(m_meta) = fs::symlink_metadata(&marker) {
                let ours = !m_meta.file_type().is_symlink()
                    && m_meta.file_type().is_file()
                    && fs::read_to_string(&marker)
                        .ok()
                        .and_then(|text| text.lines().next().map(str::to_string))
                        .as_deref()
                        == Some(self.report_owner_header().as_str());
                if ours {
                    self.warn_leftover_worktree(&pr_wt);
                }
                continue;
            }
            let run_marker = pr_dir.join(".receive");
            let Ok(m_meta) = fs::symlink_metadata(&run_marker) else {
                continue;
            };
            if m_meta.file_type().is_symlink() || !m_meta.file_type().is_file() {
                continue;
            }
            if !self.stale_worktree_removable(&pr_wt)? {
                return Err(self.leftover_worktree_stop(&pr_wt));
            }
            let removed = self
                .git_run(
                    &self.main,
                    &[
                        "worktree".into(),
                        "remove".into(),
                        os_from_bytes(&path_bytes(&pr_wt)),
                    ],
                    None,
                )
                .is_ok_and(|o| o.code == 0);
            if !removed {
                return Err(self.leftover_worktree_stop(&pr_wt));
            }
            let _ = fs::remove_dir_all(&pr_dir);
        }
        Ok(())
    }

    pub(crate) fn prune_old_reports(&self) -> Result<(), ReceiveErr> {
        let Some(root) = state_home_for_prune().map(|p| p.join("blt-loop/receive")) else {
            return Ok(());
        };
        let Ok(entries) = fs::read_dir(&root) else {
            return Ok(());
        };
        let prefix = format!("blt-loop-pr-{}-", self.number);
        let owner_expected = self.report_owner_header();
        for entry in entries.flatten() {
            let pr_dir = entry.path();
            if !entry
                .file_name()
                .to_str()
                .is_some_and(|n| n.starts_with(&prefix))
            {
                continue;
            }
            let pr_wt = pr_dir.join("pr");
            if Some(&pr_wt) == self.wt.as_ref() {
                continue;
            }
            let Ok(d_meta) = fs::symlink_metadata(&pr_dir) else {
                continue;
            };
            let Ok(w_meta) = fs::symlink_metadata(&pr_wt) else {
                continue;
            };
            let Ok(g_meta) = fs::symlink_metadata(pr_wt.join(".git")) else {
                continue;
            };
            if d_meta.file_type().is_symlink()
                || w_meta.file_type().is_symlink()
                || !w_meta.file_type().is_dir()
                || g_meta.file_type().is_symlink()
                || !g_meta.file_type().is_file()
            {
                continue;
            }
            let marker = pr_dir.join("report-owner");
            let Ok(m_meta) = fs::symlink_metadata(&marker) else {
                continue;
            };
            if !m_meta.file_type().is_file() || m_meta.file_type().is_symlink() {
                continue;
            }
            let Ok(marker_text) = fs::read_to_string(&marker) else {
                continue;
            };
            let mut mlines = marker_text.lines();
            if mlines.next() != Some(owner_expected.as_str()) {
                continue;
            }
            let Some(pr_head) = mlines.next() else {
                continue;
            };
            if !valid_sha(pr_head) {
                continue;
            }
            let Ok(common_out) = self.git_run(
                &pr_wt,
                &["rev-parse".into(), "--git-common-dir".into()],
                None,
            ) else {
                continue;
            };
            if common_out.code != 0 {
                continue;
            }
            let common_str = String::from_utf8_lossy(&common_out.stdout)
                .trim_end_matches('\n')
                .to_string();
            if crate::paths::canonical(pr_wt.join(common_str))
                .ok()
                .as_ref()
                != Some(&self.common)
            {
                continue;
            }
            if self.copy_reports_to_state(&pr_wt, &marker).is_err() {
                continue;
            }
            if !self.prune_report_files(&pr_wt, &marker) {
                continue;
            }
            if self
                .git_run(
                    &pr_wt,
                    &["symbolic-ref".into(), "-q".into(), "HEAD".into()],
                    None,
                )
                .is_ok_and(|o| o.code == 0)
            {
                continue;
            }
            let Ok(head_out) = self.git_run(&pr_wt, &["rev-parse".into(), "HEAD".into()], None)
            else {
                continue;
            };
            if head_out.code != 0
                || String::from_utf8_lossy(&head_out.stdout).trim_end_matches('\n') != pr_head
            {
                continue;
            }
            let Ok(st_out) = self.git_run(
                &pr_wt,
                &[
                    "status".into(),
                    "--porcelain=v1".into(),
                    "--ignore-submodules=none".into(),
                    "--untracked-files=all".into(),
                    "--ignored".into(),
                ],
                None,
            ) else {
                continue;
            };
            let dirty = String::from_utf8_lossy(&st_out.stdout)
                .lines()
                .any(|line| line != "!! .blt/.lock");
            if st_out.code != 0 || dirty {
                continue;
            }
            let Ok(ls_out) = self.git_run(&pr_wt, &["ls-files".into(), "-v".into()], None) else {
                continue;
            };
            if ls_out.code != 0 {
                continue;
            }
            let flagged = String::from_utf8_lossy(&ls_out.stdout).lines().any(|l| {
                let b = l.as_bytes();
                b.len() >= 2 && b[1] == b' ' && (b[0].is_ascii_lowercase() || b[0] == b'S')
            });
            if flagged {
                continue;
            }
            let Ok(gd_out) = self.git_run(
                &pr_wt,
                &["rev-parse".into(), "--absolute-git-dir".into()],
                None,
            ) else {
                continue;
            };
            if gd_out.code != 0 {
                continue;
            }
            let pr_gitdir = PathBuf::from(os_from_bytes(
                String::from_utf8_lossy(&gd_out.stdout)
                    .trim_end_matches('\n')
                    .as_bytes(),
            ));
            let in_progress = [
                "rebase-merge",
                "rebase-apply",
                "sequencer",
                "MERGE_HEAD",
                "CHERRY_PICK_HEAD",
                "REVERT_HEAD",
                "BISECT_START",
            ]
            .iter()
            .any(|s| fs::symlink_metadata(pr_gitdir.join(s)).is_ok());
            if in_progress {
                continue;
            }
            let commits_file = pr_dir.join("report-commits");
            if !self.prune_reflog_clear(&pr_wt, pr_head, &commits_file) {
                continue;
            }
            if !self.save_old_renumbers(&pr_wt) {
                continue;
            }
            let removed = self
                .git_run(
                    &self.main,
                    &[
                        "worktree".into(),
                        "remove".into(),
                        os_from_bytes(&path_bytes(&pr_wt)),
                    ],
                    None,
                )
                .is_ok_and(|o| o.code == 0);
            if removed {
                let _ = fs::remove_file(&marker);
                let _ = fs::remove_file(&commits_file);
                let _ = fs::remove_file(pr_dir.join(".receive"));
                let _ = fs::remove_dir(&pr_dir);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ExtractedFinding, ascii_json_string, extract_findings, format_audit_findings,
        format_prompt_json,
    };

    #[test]
    fn ascii_json_string_and_prompt_json_escape_controls_and_surrogates() {
        let mut s = String::new();
        ascii_json_string("a\x08\x0c\n\r\t\x1f\x7f\u{00e9}\u{1f600}", &mut s);
        assert_eq!(s, "\"a\\b\\f\\n\\r\\t\\u001f\\u007f\\u00e9\\ud83d\\ude00\"");

        let j = format_prompt_json("c\n", "d\t", &[("audit-2", "extra\x7f")]);
        assert!(j.starts_with(
            "{\n  \"contract\": \"c\\n\",\n  \"diff\": \"d\\t\",\n  \"extra_reports\": ["
        ));
        assert!(j.contains("\"role\": \"audit-2\""));
        assert!(j.contains("\"report\": \"extra\\u007f\""));
    }

    #[test]
    fn extract_findings_and_format_audit_findings_handle_fences_and_limits() {
        assert_eq!(
            format_audit_findings(b"\n\nVerdict: accepted\n"),
            "Findings:\n\n"
        );
        assert_eq!(
            format_audit_findings(b"Line one.\x07\nVerdict: changes needed\n"),
            "Findings:\n  Line one.?\n"
        );

        let long_place = "dir/".repeat(60);
        let long_prob = "p".repeat(120);
        let long_exp = "e".repeat(250);
        let input = format!(
            "```md\nFinding: [\"fenced\", \"skip\", \"skip\"]\n```\n\
             ~~~txt\nFinding: [\"tilde\", \"skip\", \"skip\"]\n~~~\n\
             Inline `ok`:\n\
             Finding: [\"src/a.rs\", \"bug\", \"fix\"]\n\
             Finding: [\"{long_place}\", \"{long_prob}\", \"{long_exp}\"]\n\
             Finding: [\"only-two\", \"items\"]\n"
        );
        let items = extract_findings(input.as_bytes());
        assert_eq!(items.len(), 3);
        assert_eq!(items[0], ExtractedFinding::Ok("src/a.rs: bug; fix".into()));
        match &items[1] {
            ExtractedFinding::Ok(text) => assert!(text.chars().count() <= 500, "{text}"),
            other => panic!("unexpected: {other:?}"),
        }
        assert!(matches!(items[2], ExtractedFinding::Bad(_)));
    }
}
