use crate::json::{self, J};
use crate::text as loop_text;
use crate::{issue, on_path, os_from_bytes, path_bytes, quote, refuse};
use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct ProjectConfig {
    pub shown: Vec<u8>,
    pub mode: Option<String>,
    pub problems: Vec<u8>,
    pub values: Vec<J>,
}

fn lines_with(text: &str, rewrite: impl Fn(&str) -> String) -> Vec<u8> {
    text.split('\n')
        .map(rewrite)
        .collect::<Vec<_>>()
        .join("\n")
        .into_bytes()
}

fn mode_filter(value: &J, out: &mut Vec<String>) {
    if value.fields().is_none() {
        out.push("problem: the file is not a JSON object".into());
        return;
    }
    let Some(section) = value.get("loop") else {
        out.push("unset".into());
        return;
    };
    let Some(keys) = section.fields() else {
        out.push("problem: the section is not a JSON object".into());
        return;
    };
    let mut problems = Vec::new();
    for (key, _) in keys {
        if key != "mode" && key != "navigator" {
            problems.push(format!(
                "problem: unknown key {}",
                J::Str(key.clone()).tojson()
            ));
        }
    }
    match section.get("mode") {
        None => {
            if !section.has("navigator") {
                problems.push("problem: no \"mode\" key".into());
            }
        }
        Some(mode) if !(mode.is("worktree") || mode.is("checkout")) => problems.push(format!(
            "problem: unknown mode {}; use \"worktree\" or \"checkout\"",
            mode.tojson()
        )),
        Some(_) => {}
    }
    if let Some(nav) = section.get("navigator") {
        match nav.str() {
            Some(text) if !text.is_empty() && !json::cntrl(text) => {
                if text.starts_with('/') || text.starts_with('~') {
                    problems.push("problem: \"navigator\" is not relative; give a path from the project root, for example \"../notes\"".into());
                }
            }
            _ => problems.push("problem: \"navigator\" is not a path".into()),
        }
    }
    if !problems.is_empty() {
        out.extend(problems);
    } else if let Some(mode) = section.get("mode").and_then(J::str) {
        out.push(format!("mode {mode}"));
    } else {
        out.push("unset".into());
    }
}

pub fn read_project(root: &Path, blt_dir: Option<&[u8]>) -> ProjectConfig {
    let (file, shown) = match blt_dir {
        Some(dir) if !dir.is_empty() => {
            let mut file = dir.to_vec();
            file.extend_from_slice(b"/config.json");
            (PathBuf::from(os_from_bytes(&file)), file)
        }
        _ => (
            root.join(".blt").join("config.json"),
            b".blt/config.json".to_vec(),
        ),
    };
    let mut config = ProjectConfig {
        shown,
        mode: None,
        problems: Vec::new(),
        values: Vec::new(),
    };
    let problem = |config: &mut ProjectConfig, what: &[u8]| {
        let mut text = b"- ".to_vec();
        text.extend_from_slice(&config.shown);
        text.extend_from_slice(what);
        config.problems = text;
    };
    if !fs::metadata(&file).is_ok_and(|meta| meta.is_file()) {
        problem(&mut config, b" is missing");
        return config;
    }
    let Some(values) = fs::read(&file).ok().and_then(|bytes| json::stream(&bytes)) else {
        problem(&mut config, b" is not valid JSON");
        return config;
    };
    let mut lines = Vec::new();
    for value in &values {
        mode_filter(value, &mut lines);
    }
    let result = lines.join("\n");
    if result == "unset" {
    } else if let Some(mode) = result.strip_prefix("mode ") {
        config.mode = Some(mode.to_string());
    } else {
        config.problems = lines_with(result.trim_end_matches('\n'), |line| {
            match line.strip_prefix("problem: ") {
                Some(rest) => format!("- {rest}"),
                None => line.to_string(),
            }
        });
        if result.is_empty() {
            config.problems.clear();
        }
    }
    config.values = values;
    config
}

impl ProjectConfig {
    pub fn prefix(&self) -> Option<String> {
        self.values
            .iter()
            .find_map(|value| value.get("prefix").and_then(J::str).map(str::to_string))
    }

    pub fn navigator(&self) -> String {
        let mut out = String::new();
        for value in &self.values {
            if let Some(text) = value
                .get("loop")
                .and_then(|section| section.get("navigator"))
                .and_then(J::str)
            {
                out.push_str(text);
            }
            out.push('\n');
        }
        out.trim_end_matches('\n').to_string()
    }
}

pub struct LoopFile {
    pub path: Vec<u8>,
    pub present: bool,
    pub problems: Vec<u8>,
    pub value: Option<J>,
    pub raw: Option<J>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SharedNotes {
    Missing,
    Refused,
    Path(String),
}

impl LoopFile {
    pub fn fs_path(&self, root: &Path) -> Option<PathBuf> {
        (!self.path.is_empty()).then(|| root.join(os_from_bytes(&self.path)))
    }
}

fn env_bytes(name: &str) -> Vec<u8> {
    env::var_os(name)
        .map(|value| path_bytes(Path::new(&value)).into_owned())
        .unwrap_or_default()
}

pub fn loop_file_path() -> Option<Vec<u8>> {
    if cfg!(windows) {
        let appdata = env_bytes("APPDATA");
        if !appdata.is_empty() {
            let mut out = appdata;
            out.extend_from_slice(b"/blt/loop.json");
            return Some(out);
        }
    }
    let mut out = env_bytes("XDG_CONFIG_HOME");
    if out.is_empty() {
        let home = env::var_os("HOME")?;
        out = path_bytes(Path::new(&home)).into_owned();
        out.extend_from_slice(b"/.config");
    }
    out.extend_from_slice(b"/blt/loop.json");
    Some(out)
}

fn tojson(text: &str) -> String {
    J::Str(text.to_string()).tojson()
}

fn text(p: &str, value: &J, key: &str, out: &mut Vec<String>) {
    match value.get(key) {
        None => out.push(format!("{p}: no \"{key}\" key")),
        Some(v) if v.str().is_none_or(str::is_empty) => out.push(format!("{p}.{key}: not a text")),
        Some(_) => {}
    }
}

fn entry_one(p: &str, value: &J, out: &mut Vec<String>) {
    let Some(fields) = value.fields() else {
        out.push(format!("{p}: not a JSON object"));
        return;
    };
    for (key, _) in fields {
        if !matches!(key.as_str(), "agent" | "model" | "effort" | "peak_hours") {
            out.push(format!("{p}: unknown key {}", tojson(key)));
        }
    }
    let mut agents: Vec<&str> = Vec::new();
    match value.get("agent") {
        None => out.push(format!("{p}: no \"agent\" key")),
        Some(J::Arr(items)) => {
            if items.is_empty() {
                out.push(format!("{p}.agent: empty list; give at least one agent"));
            }
            for (i, item) in items.iter().enumerate() {
                match item.str() {
                    Some(agent) if !agent.is_empty() => agents.push(agent),
                    _ => out.push(format!("{p}.agent[{i}]: not a text")),
                }
            }
        }
        Some(item) => match item.str() {
            Some(agent) if !agent.is_empty() => agents.push(agent),
            _ => out.push(format!("{p}.agent: not a text")),
        },
    }
    text(p, value, "model", out);
    let no_effort_empty = !agents.is_empty()
        && agents.iter().all(|agent| matches!(*agent, "agy" | "devin"))
        && value.get("effort").is_some_and(|e| e.is(""));
    if !no_effort_empty {
        text(p, value, "effort", out);
    }
    for agent in agents {
        if !matches!(
            agent,
            "claude" | "codex" | "agy" | "opencode" | "devin" | "pi"
        ) {
            out.push(format!(
                "{p}.agent: unsupported agent {}; use \"claude\", \"codex\", \"agy\", \"opencode\", \"devin\" or \"pi\"",
                tojson(agent)
            ));
        }
    }
    if let Some(peak) = value.get("peak_hours") {
        crate::peak::Peak::from_json(&format!("{p}.peak_hours"), peak, out);
    }
}

pub(crate) fn valid_agent_name(name: &str) -> bool {
    !name.is_empty()
        && name != "none"
        && !name.chars().any(|c| {
            c == ','
                || c == '='
                || c.is_whitespace()
                || matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}')
        })
}

fn entry_item(p: &str, value: &J, named: &[(String, J)], out: &mut Vec<String>) {
    match value {
        J::Str(name) => {
            if named.iter().any(|(known, _)| known == name) {
                return;
            }
            if named.is_empty() {
                out.push(format!(
                    "{p}: no agent named {}; the file has no named agents",
                    tojson(name)
                ));
            } else {
                let names: Vec<&str> = named.iter().map(|(known, _)| known.as_str()).collect();
                out.push(format!(
                    "{p}: no agent named {}; names: {}",
                    tojson(name),
                    names.join(", ")
                ));
            }
        }
        _ => entry_one(p, value, out),
    }
}

fn entry(p: &str, value: &J, named: &[(String, J)], out: &mut Vec<String>) {
    match value {
        J::Arr(items) => {
            if items.is_empty() {
                out.push(format!("{p}: empty list; give at least one role entry"));
            }
            for (i, item) in items.iter().enumerate() {
                entry_item(&format!("{p}[{i}]"), item, named, out);
            }
        }
        _ => entry_item(p, value, named, out),
    }
}

fn audit(p: &str, value: &J, named: &[(String, J)], out: &mut Vec<String>) {
    let Some(fields) = value.fields() else {
        out.push(format!("{p}: not a JSON object"));
        return;
    };
    for (key, _) in fields {
        if key != "lead" && key != "extra" {
            out.push(format!("{p}: unknown key {}", tojson(key)));
        }
    }
    match value.get("lead") {
        Some(lead) => entry(&format!("{p}.lead"), lead, named, out),
        None => out.push(format!("{p}: no \"lead\" key")),
    }
    match value.get("extra") {
        None => out.push(format!("{p}: no \"extra\" key")),
        Some(J::Arr(items)) => {
            for (i, item) in items.iter().enumerate() {
                entry(&format!("{p}.extra[{i}]"), item, named, out);
            }
        }
        Some(_) => out.push(format!("{p}.extra: not a JSON array")),
    }
}

fn whole(value: &J, max: f64) -> bool {
    value
        .num()
        .is_some_and(|n| !(n < 1.0 || n != n.floor() || n > max))
}

fn profile(p: &str, value: &J, named: &[(String, J)], out: &mut Vec<String>) {
    let Some(fields) = value.fields() else {
        out.push(format!("{p}: not a JSON object"));
        return;
    };
    if value.has("supervisor") {
        out.push(format!("{p}: \"supervisor\" is not a role here: choose the supervisor model in your own session"));
    }
    for (key, _) in fields {
        if !matches!(
            key.as_str(),
            "designer"
                | "architect"
                | "dev"
                | "gate"
                | "audit"
                | "closer"
                | "rounds"
                | "parallel"
                | "sessions"
                | "supervisor"
        ) {
            out.push(format!("{p}: unknown key {}", tojson(key)));
        }
    }
    if let Some(rounds) = value.get("rounds")
        && !whole(rounds, 9999.0)
    {
        out.push(format!("{p}.rounds: not a whole number from 1 to 9999"));
    }
    if let Some(parallel) = value.get("parallel")
        && !whole(parallel, 99.0)
    {
        out.push(format!("{p}.parallel: not a whole number from 1 to 99"));
    }
    if let Some(sessions) = value.get("sessions") {
        match sessions.fields() {
            None => out.push(format!("{p}.sessions: not a JSON object")),
            Some(entries) => {
                for (agent, count) in entries {
                    if !matches!(
                        agent.as_str(),
                        "claude" | "codex" | "agy" | "opencode" | "devin" | "pi"
                    ) {
                        out.push(format!(
                            "{p}.sessions.{agent}: unknown agent {}; use \"claude\", \"codex\", \"agy\", \"opencode\", \"devin\" or \"pi\"",
                            tojson(agent)
                        ));
                    } else if !whole(count, 99.0) {
                        out.push(format!(
                            "{p}.sessions.{agent}: not a whole number from 1 to 99"
                        ));
                    }
                }
            }
        }
    }
    for role in ["designer", "architect", "dev", "audit", "closer"] {
        if !value.has(role) {
            out.push(format!("{p}: no \"{role}\" key"));
        }
    }
    for role in ["designer", "architect", "dev", "gate", "closer"] {
        if let Some(item) = value.get(role) {
            entry(&format!("{p}.{role}"), item, named, out);
        }
    }
    if let Some(item) = value.get("audit") {
        audit(&format!("{p}.audit"), item, named, out);
    }
}

fn supervisor(s: &J, chosen: &str, out: &mut Vec<String>) {
    let Some(fields) = s.fields() else {
        out.push("supervisor: not a JSON object".into());
        return;
    };
    for (key, _) in fields {
        if key != "default" && key != "profiles" && key != "agents" && key != "projects" {
            out.push(format!("supervisor: unknown key {}", tojson(key)));
        }
    }
    let named: &[(String, J)] = s.get("agents").and_then(J::fields).unwrap_or(&[]);
    if let Some(agents) = s.get("agents") {
        match agents.fields() {
            None => out.push("supervisor.agents: not a JSON object".into()),
            Some(entries) => {
                for (name, item) in entries {
                    let path = format!("supervisor.agents.{name}");
                    if !valid_agent_name(name) {
                        out.push(format!(
                            "{path}: bad agent name; an agent name is not empty, not \"none\", and has no comma, \"=\", white space or control character"
                        ));
                    }
                    entry_one(&path, item, out);
                }
            }
        }
    }
    let profiles = s.get("profiles");
    let profile_object = profiles.and_then(J::fields);
    match profiles {
        None => out.push("supervisor: no \"profiles\" key".into()),
        Some(_) if profile_object.is_none() => {
            out.push("supervisor.profiles: not a JSON object".into())
        }
        Some(_) if profile_object.is_some_and(<[_]>::is_empty) => {
            out.push("supervisor.profiles: no profile".into())
        }
        Some(_) => {
            for (name, item) in profile_object.unwrap_or_default() {
                profile(&format!("supervisor.profiles.{name}"), item, named, out);
            }
        }
    }
    let missing = |name: &str| profiles.is_some_and(|p| p.fields().is_some() && !p.has(name));
    let missing_project =
        |name: &str| !profiles.is_some_and(|p| p.fields().is_some() && p.has(name));
    match s.get("default") {
        None => out.push("supervisor: no \"default\" key".into()),
        Some(J::Str(name)) => {
            if missing(name) {
                out.push(format!(
                    "supervisor.default: no profile named {}",
                    tojson(name)
                ));
            }
        }
        Some(J::Obj(entries)) if entries.is_empty() => {
            out.push("supervisor.default: no entry".into())
        }
        Some(J::Obj(entries)) => {
            for (agent, name) in entries {
                if !matches!(
                    agent.as_str(),
                    "claude" | "codex" | "agy" | "opencode" | "devin" | "pi" | "*"
                ) {
                    out.push(format!(
                        "supervisor.default: unknown agent {}; use \"claude\", \"codex\", \"agy\", \"opencode\", \"devin\", \"pi\" or \"*\"",
                        tojson(agent)
                    ));
                } else if name.str().is_none_or(str::is_empty) {
                    out.push(format!("supervisor.default.{agent}: not a text"));
                } else if let Some(name) = name.str()
                    && missing(name)
                {
                    out.push(format!(
                        "supervisor.default.{agent}: no profile named {}",
                        tojson(name)
                    ));
                }
            }
        }
        Some(_) => out.push("supervisor.default: not a text or a JSON object".into()),
    }
    if let Some(projects) = s.get("projects") {
        match projects.fields() {
            None => out.push("supervisor.projects: not a JSON object".into()),
            Some(entries) => {
                for (root, name) in entries {
                    if name.str().is_none() {
                        out.push(format!("supervisor.projects.{root}: not a text"));
                    } else if let Some(name) = name.str()
                        && missing_project(name)
                    {
                        out.push(format!(
                            "supervisor.projects.{root}: no profile named {}",
                            tojson(name)
                        ));
                    }
                }
            }
        }
    }
    if !chosen.is_empty() && missing(chosen) {
        let names: Vec<String> = s
            .get("profiles")
            .and_then(J::fields)
            .map(|items| items.iter().map(|(name, _)| name.clone()).collect())
            .unwrap_or_default();
        let list = if names.is_empty() {
            "none".to_string()
        } else {
            names.join(", ")
        };
        out.push(format!(
            "--profile: no profile named {}; profiles: {list}",
            tojson(chosen)
        ));
    }
}

pub fn loop_problems(value: &J, chosen: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(fields) = value.fields() else {
        out.push("the file is not a JSON object".into());
        return out;
    };
    for (key, _) in fields {
        if !matches!(
            key.as_str(),
            "invoke"
                | "signal"
                | "supervisor"
                | "navigator"
                | "receive"
                | "navigator_commit"
                | "stats"
        ) {
            out.push(format!("unknown key {}", tojson(key)));
        }
    }
    if let Some(stats) = value.get("stats")
        && !(stats.is("on") || stats.is("off"))
    {
        out.push(format!(
            "stats: unknown value {}; use \"on\" or \"off\"",
            stats.tojson()
        ));
    }
    if let Some(receive) = value.get("receive") {
        match receive.fields() {
            None => out.push("receive: not a JSON object".into()),
            Some(keys) => {
                for (key, _) in keys {
                    if key != "ci_wait_seconds" {
                        out.push(format!("receive: unknown key {}", tojson(key)));
                    }
                }
                if let Some(wait) = receive.get("ci_wait_seconds")
                    && !whole(wait, 2_147_483_647.0)
                {
                    out.push(
                        "receive.ci_wait_seconds: not a whole number from 1 to 2147483647".into(),
                    );
                }
            }
        }
    }
    if let Some(nav) = value.get("navigator") {
        match nav.fields() {
            None => out.push("navigator: not a JSON object".into()),
            Some(entries) => {
                for (key, item) in entries {
                    if key == "model" {
                        if item
                            .str()
                            .is_none_or(|text| text.is_empty() || json::cntrl(text))
                        {
                            out.push("navigator.model: not a text".into());
                        }
                        continue;
                    }
                    let label = tojson(key);
                    let Some(keys) = item.fields() else {
                        out.push(format!("navigator.{label}: not a JSON object"));
                        continue;
                    };
                    for (inner, _) in keys {
                        if !matches!(inner.as_str(), "dir" | "shared" | "talk") {
                            out.push(format!("navigator.{label}: unknown key {}", tojson(inner)));
                        }
                    }
                    if let Some(dir) = item.get("dir")
                        && dir
                            .str()
                            .is_none_or(|text| text.is_empty() || json::cntrl(text))
                    {
                        out.push(format!("navigator.{label}.dir: not a text"));
                    }
                    if let Some(shared) = item.get("shared")
                        && !(matches!(shared, J::Bool(false))
                            || shared
                                .str()
                                .is_some_and(|text| !text.is_empty() && !json::cntrl(text)))
                    {
                        out.push(format!("navigator.{label}.shared: not a path or false"));
                    }
                    if let Some(talk) = item.get("talk")
                        && !(talk.is("ask") || talk.is("free"))
                    {
                        out.push(format!(
                            "navigator.{label}.talk: unknown value {}; use \"ask\" or \"free\"",
                            talk.tojson()
                        ));
                    }
                }
            }
        }
    }
    if let Some(invoke) = value.get("invoke")
        && !(invoke.is("off") || invoke.is("here") || invoke.is("session"))
    {
        out.push(format!(
            "invoke: unknown value {}; use \"off\", \"here\" or \"session\"",
            invoke.tojson()
        ));
    }
    if let Some(commit) = value.get("navigator_commit")
        && !(commit.is("off") || commit.is("on"))
    {
        out.push(format!(
            "navigator_commit: unknown value {}; use \"off\" or \"on\"",
            commit.tojson()
        ));
    }
    if let Some(s) = value.get("supervisor") {
        supervisor(s, chosen, &mut out);
    }
    out
}

pub fn read_loop_file(root: &Path, chosen: &str) -> LoopFile {
    let mut file = LoopFile {
        path: loop_file_path().unwrap_or_default(),
        present: false,
        problems: Vec::new(),
        value: None,
        raw: None,
    };
    let Some(fs_path) = file.fs_path(root) else {
        return file;
    };
    if !fs::metadata(&fs_path).is_ok_and(|meta| meta.is_file()) {
        return file;
    }
    file.present = true;
    let Some(mut values) = fs::read(&fs_path)
        .ok()
        .and_then(|bytes| json::stream(&bytes))
    else {
        file.problems = b"- the file is not valid JSON".to_vec();
        return file;
    };
    if values.len() != 1 {
        file.problems = b"- the file must have one JSON object".to_vec();
        return file;
    }
    let value = values.remove(0);
    let problems = loop_problems(&value, chosen);
    file.raw = Some(value.clone());
    if !problems.is_empty() {
        file.problems = lines_with(&problems.join("\n"), |line| format!("- {line}"));
        return file;
    }
    file.value = Some(value);
    file
}

impl LoopFile {
    pub(crate) fn invoke_value(&self) -> Option<&str> {
        self.value.as_ref()?.get("invoke")?.str()
    }

    pub(crate) fn signal_mode(&self) -> crate::signal::SignalMode {
        let value = self
            .value
            .as_ref()
            .and_then(|value| value.get("signal"))
            .and_then(J::str);
        crate::signal::SignalMode::parse(value)
    }

    pub(crate) fn navigator_model(&self) -> Option<&str> {
        self.value.as_ref()?.get("navigator")?.get("model")?.str()
    }

    pub(crate) fn navigator_entry(&self, root: &[u8]) -> Option<&J> {
        let key = String::from_utf8_lossy(root);
        self.value.as_ref()?.get("navigator")?.get(&key)
    }

    pub(crate) fn shared_notes(&self, root: &[u8]) -> SharedNotes {
        let Some(entry) = self.navigator_entry(root) else {
            return SharedNotes::Missing;
        };
        match entry.get("shared") {
            None => SharedNotes::Missing,
            Some(J::Bool(false)) => SharedNotes::Refused,
            Some(J::Str(path)) if !path.is_empty() => SharedNotes::Path(path.clone()),
            _ => SharedNotes::Missing,
        }
    }

    pub(crate) fn other_shared_notes(&self, root: &[u8]) -> Vec<String> {
        let Some(entries) = self
            .value
            .as_ref()
            .and_then(|value| value.get("navigator"))
            .and_then(J::fields)
        else {
            return Vec::new();
        };
        let own = String::from_utf8_lossy(root);
        let mut dirs = BTreeSet::new();
        for (key, item) in entries {
            if key == "model" || key == own.as_ref() {
                continue;
            }
            let Some(path) = item.get("shared").and_then(J::str) else {
                continue;
            };
            if path.is_empty() {
                continue;
            }
            dirs.insert(normalize_shared_dir(key.as_bytes(), path.as_bytes()));
        }
        dirs.into_iter()
            .map(|dir| String::from_utf8_lossy(&dir).into_owned())
            .collect()
    }

    pub(crate) fn navigator_talk(&self, root: &[u8]) -> Option<&str> {
        self.navigator_entry(root)
            .and_then(|entry| entry.get("talk"))
            .and_then(J::str)
    }

    pub(crate) fn navigator_commit_on(&self) -> bool {
        self.value
            .as_ref()
            .and_then(|value| value.get("navigator_commit"))
            .and_then(J::str)
            == Some("on")
    }

    pub(crate) fn navigator_commit_value(&self) -> &'static str {
        if self.navigator_commit_on() {
            "on"
        } else {
            "off"
        }
    }

    pub(crate) fn stats_on(&self) -> bool {
        self.value
            .as_ref()
            .and_then(|value| value.get("stats"))
            .and_then(J::str)
            != Some("off")
    }

    pub(crate) fn stats_value(&self) -> &'static str {
        if self.stats_on() { "on" } else { "off" }
    }
}

fn parts_line(out: &mut impl Write, parts: &[&[u8]]) -> io::Result<()> {
    for part in parts {
        out.write_all(part)?;
    }
    out.write_all(b"\n")
}

fn indented(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    for line in loop_text::lines(bytes) {
        out.write_all(b"  ")?;
        out.write_all(line)?;
        out.write_all(b"\n")?;
    }
    Ok(())
}

pub(crate) fn mode_block(
    out: &mut impl Write,
    project: &ProjectConfig,
    loop_name: &[u8],
) -> io::Result<()> {
    if !project.problems.is_empty() {
        parts_line(
            out,
            &[
                b"Loop mode: the loop section of ",
                &project.shown,
                b" is not valid:",
            ],
        )?;
        return indented(out, &project.problems);
    }
    match &project.mode {
        Some(mode) => parts_line(
            out,
            &[b"Loop mode: ", mode.as_bytes(), b" (", &project.shown, b")"],
        ),
        None => parts_line(
            out,
            &[
                b"Loop mode: not set in ",
                &project.shown,
                b", so blt-loop works as in checkout; ",
                loop_name,
                b" config sets it",
            ],
        ),
    }
}

pub(crate) fn role_row(table: &mut String, agents: &mut BTreeSet<String>, role: &str, item: &J) {
    let model = item.get("model").and_then(J::str).unwrap_or_default();
    let effort = item.get("effort").and_then(J::str).unwrap_or_default();
    let peak = item
        .get("peak_hours")
        .and_then(crate::peak::canonical_json)
        .unwrap_or_default();
    let row = |agent: &str| {
        if peak.is_empty() {
            format!("{role}\t{agent}\t{model}\t{effort}")
        } else {
            format!("{role}\t{agent}\t{model}\t{effort}\t{peak}")
        }
    };
    match item.get("agent") {
        Some(J::Arr(list)) if !list.is_empty() => {
            for agent in list {
                let agent = agent.str().unwrap_or_default();
                agents.insert(agent.to_string());
                let _ = writeln!(table, "{}", row(agent));
            }
        }
        _ => {
            let agent = item.get("agent").and_then(J::str).unwrap_or_default();
            agents.insert(agent.to_string());
            let _ = writeln!(table, "{}", row(agent));
        }
    }
}

fn role_item(
    table: &mut String,
    agents: &mut BTreeSet<String>,
    role: &str,
    item: &J,
    named: &[(String, J)],
) {
    match item {
        J::Str(name) => {
            if let Some((_, entry)) = named.iter().find(|(known, _)| known == name) {
                role_row(table, agents, role, entry);
            }
        }
        J::Arr(items) if !items.is_empty() => {
            for entry in items {
                role_item(table, agents, role, entry, named);
            }
        }
        _ => role_row(table, agents, role, item),
    }
}

fn role_entries(
    table: &mut String,
    agents: &mut BTreeSet<String>,
    role: &str,
    item: &J,
    named: &[(String, J)],
) {
    role_item(table, agents, role, item, named);
}

pub(crate) fn entry_rows(
    role: &str,
    item: &J,
    named: &[(String, J)],
) -> (Vec<String>, BTreeSet<String>) {
    let mut table = String::new();
    let mut agents = BTreeSet::new();
    role_item(&mut table, &mut agents, role, item, named);
    let rows = table.lines().map(str::to_string).collect();
    (rows, agents)
}

fn setting_row(
    out: &mut impl Write,
    name: &[u8],
    agent: &[u8],
    model: &[u8],
    effort: &[u8],
    peak: &[u8],
) -> io::Result<()> {
    out.write_all(b"  ")?;
    out.write_all(name)?;
    for _ in name.len()..10 {
        out.write_all(b" ")?;
    }
    out.write_all(b" ")?;
    out.write_all(agent)?;
    out.write_all(b", ")?;
    out.write_all(if model.is_empty() {
        b"default model"
    } else {
        model
    })?;
    out.write_all(b", ")?;
    out.write_all(if effort.is_empty() {
        b"default effort"
    } else {
        effort
    })?;
    if !peak.is_empty() {
        out.write_all(b", peak hours ")?;
        out.write_all(peak)?;
        out.write_all(b" UTC")?;
    }
    out.write_all(b"\n")
}

pub(crate) fn role_rows(out: &mut impl Write, table: &[u8]) -> io::Result<()> {
    for line in loop_text::lines(table) {
        let mut fields = line.split(|b| *b == b'\t');
        let role = fields.next().unwrap_or_default();
        let agent = fields.next().unwrap_or_default();
        if role.starts_with(b"#") {
            continue;
        }
        if role == b"profile" {
            out.write_all(agent)?;
            out.write_all(b"\n")?;
            continue;
        }
        let model = fields.next().unwrap_or_default();
        let effort = fields.next().unwrap_or_default();
        let peak = fields.next().unwrap_or_default();
        setting_row(out, role, agent, model, effort, peak)?;
    }
    Ok(())
}

fn readable_agent_list(item: &J) -> Option<Vec<String>> {
    item.fields()?;
    let mut agents = Vec::new();
    match item.get("agent")? {
        J::Arr(list) => {
            if list.is_empty() {
                return None;
            }
            for entry in list {
                let name = entry.str()?;
                if name.is_empty() {
                    return None;
                }
                agents.push(name.to_string());
            }
        }
        other => {
            let name = other.str()?;
            if name.is_empty() {
                return None;
            }
            agents.push(name.to_string());
        }
    }
    Some(agents)
}

fn named_agents_block(
    out: &mut impl Write,
    supervisor: &J,
    agents: &mut BTreeSet<String>,
) -> io::Result<()> {
    if supervisor.get("agents").is_none() {
        return Ok(());
    }
    out.write_all(b"Agents:\n")?;
    let Some(entries) = supervisor.get("agents").and_then(J::fields) else {
        return Ok(());
    };
    for (name, item) in entries {
        let Some(list) = readable_agent_list(item) else {
            continue;
        };
        for agent in &list {
            agents.insert(agent.clone());
        }
        let model = item.get("model").and_then(J::str).unwrap_or_default();
        let effort = item.get("effort").and_then(J::str).unwrap_or_default();
        let peak = item
            .get("peak_hours")
            .and_then(crate::peak::canonical_json)
            .unwrap_or_default();
        let names = list.join(", ");
        setting_row(
            out,
            name.as_bytes(),
            names.as_bytes(),
            model.as_bytes(),
            effort.as_bytes(),
            peak.as_bytes(),
        )?;
    }
    Ok(())
}

fn is_skill_file(root: &Path, file: &[u8]) -> bool {
    fs::metadata(root.join(os_from_bytes(file))).is_ok_and(|meta| meta.is_file())
}

fn opencode_skill_file(root: &Path, home: &[u8], xdg: &[u8]) -> Vec<u8> {
    let mut base = if xdg.is_empty() {
        let mut base = home.to_vec();
        base.extend_from_slice(b"/.config");
        base
    } else {
        xdg.to_vec()
    };
    base.extend_from_slice(b"/opencode/skills/blt-loop/SKILL.md");
    let own = base;
    if is_skill_file(root, &own) {
        return own;
    }
    let mut claude = home.to_vec();
    claude.extend_from_slice(b"/.claude/skills/blt-loop/SKILL.md");
    if is_skill_file(root, &claude) {
        return claude;
    }
    let mut agents = home.to_vec();
    agents.extend_from_slice(b"/.agents/skills/blt-loop/SKILL.md");
    if is_skill_file(root, &agents) {
        return agents;
    }
    own
}

fn pi_skill_file(root: &Path, home: &[u8], agent_dir: &[u8]) -> Vec<u8> {
    let mut base = if agent_dir.is_empty() {
        let mut base = home.to_vec();
        base.extend_from_slice(b"/.pi/agent");
        base
    } else if agent_dir == b"~" {
        home.to_vec()
    } else if let Some(rest) = agent_dir.strip_prefix(b"~/").or_else(|| {
        if cfg!(windows) {
            agent_dir.strip_prefix(b"~\\")
        } else {
            None
        }
    }) {
        let mut base = home.to_vec();
        base.push(b'/');
        base.extend_from_slice(rest);
        base
    } else {
        agent_dir.to_vec()
    };
    base.extend_from_slice(b"/skills/blt-loop/SKILL.md");
    let own = base;
    if is_skill_file(root, &own) {
        return own;
    }
    let mut agents = home.to_vec();
    agents.extend_from_slice(b"/.agents/skills/blt-loop/SKILL.md");
    if is_skill_file(root, &agents) {
        return agents;
    }
    own
}

fn skill_file(agent: &str, root: &Path) -> Option<Vec<u8>> {
    let home = || env::var_os("HOME").map(|value| path_bytes(Path::new(&value)).into_owned());
    Some(match agent {
        "claude" => {
            let mut base = env_bytes("CLAUDE_CONFIG_DIR");
            if base.is_empty() {
                base = home()?;
                base.extend_from_slice(b"/.claude");
            }
            base.extend_from_slice(b"/skills/blt-loop/SKILL.md");
            base
        }
        "codex" | "devin" => {
            let mut out = home()?;
            out.extend_from_slice(b"/.agents/skills/blt-loop/SKILL.md");
            out
        }
        "agy" => {
            let mut first = home()?;
            let mut second = first.clone();
            first.extend_from_slice(b"/.gemini/antigravity-cli/skills/blt-loop/SKILL.md");
            if is_skill_file(root, &first) {
                return Some(first);
            }
            second.extend_from_slice(b"/.gemini/config/skills/blt-loop/SKILL.md");
            if is_skill_file(root, &second) {
                return Some(second);
            }
            first.extend_from_slice(b" or ");
            first.extend_from_slice(&second);
            first
        }
        "opencode" => {
            let home = home()?;
            let xdg = env_bytes("XDG_CONFIG_HOME");
            opencode_skill_file(root, &home, &xdg)
        }
        "pi" => {
            let home = home()?;
            let agent_dir = env_bytes("PI_CODING_AGENT_DIR");
            pi_skill_file(root, &home, &agent_dir)
        }
        _ => return None,
    })
}

pub(crate) fn agent_problems(agents: &BTreeSet<String>, root: &Path) -> Vec<u8> {
    let mut out = Vec::new();
    for agent in agents {
        if on_path(agent, Some(root)).is_none() {
            let _ = writeln!(out, "- agent {agent} is not on PATH");
        }
        let file = skill_file(agent, root);
        if !file
            .as_deref()
            .is_some_and(|path| is_skill_file(root, path))
        {
            out.extend_from_slice(b"- agent ");
            out.extend_from_slice(agent.as_bytes());
            out.extend_from_slice(b" has no blt-loop skill (");
            out.extend_from_slice(file.as_deref().unwrap_or_default());
            out.extend_from_slice(b" is missing); install the blt-loop skill for it\n");
        }
    }
    out
}

#[cfg(test)]
pub(crate) fn profile_table(item: &J) -> (String, BTreeSet<String>) {
    profile_table_with(&[], item)
}

pub(crate) fn profile_table_with(named: &[(String, J)], item: &J) -> (String, BTreeSet<String>) {
    let mut table = String::new();
    let mut agents = BTreeSet::new();
    role_entries(
        &mut table,
        &mut agents,
        "designer",
        item.get("designer").unwrap_or(&J::Null),
        named,
    );
    role_entries(
        &mut table,
        &mut agents,
        "architect",
        item.get("architect").unwrap_or(&J::Null),
        named,
    );
    role_entries(
        &mut table,
        &mut agents,
        "dev",
        item.get("dev").unwrap_or(&J::Null),
        named,
    );
    if let Some(gate) = item.get("gate") {
        role_entries(&mut table, &mut agents, "gate", gate, named);
    }
    let audit = item.get("audit").unwrap_or(&J::Null);
    role_entries(
        &mut table,
        &mut agents,
        "lead",
        audit.get("lead").unwrap_or(&J::Null),
        named,
    );
    if let Some(J::Arr(extras)) = audit.get("extra") {
        for (index, extra) in extras.iter().enumerate() {
            role_entries(
                &mut table,
                &mut agents,
                &format!("audit-{}", index + 2),
                extra,
                named,
            );
        }
    }
    role_entries(
        &mut table,
        &mut agents,
        "closer",
        item.get("closer").unwrap_or(&J::Null),
        named,
    );
    (table, agents)
}

fn profile_rows(out: &mut impl Write, supervisor: &J, root: &Path) -> io::Result<BTreeSet<String>> {
    let mut table = String::new();
    let mut agents = BTreeSet::new();
    let named: &[(String, J)] = supervisor.get("agents").and_then(J::fields).unwrap_or(&[]);
    let profiles = supervisor
        .get("profiles")
        .and_then(J::fields)
        .unwrap_or_default();
    let project_default = crate::session::project_profile(supervisor, root);
    for (name, item) in profiles {
        let mut mark = match supervisor.get("default") {
            Some(J::Str(default)) => {
                if default == name {
                    " (default)".to_string()
                } else {
                    String::new()
                }
            }
            Some(other) => {
                let keys: Vec<&str> = other
                    .fields()
                    .unwrap_or_default()
                    .iter()
                    .filter(|(_, value)| value.str() == Some(name.as_str()))
                    .map(|(key, _)| key.as_str())
                    .collect();
                if keys.is_empty() {
                    String::new()
                } else {
                    format!(" (default for {})", keys.join(", "))
                }
            }
            None => String::new(),
        };
        if project_default == Some(name.as_str()) {
            if mark.is_empty() {
                mark = " (default for this project, from project entry)".to_string();
            } else {
                mark.pop();
                mark.push_str(", and for this project from project entry)");
            }
        }
        let rounds = item.get("rounds").and_then(J::num).unwrap_or(3.0).floor();
        let parallel = item
            .get("parallel")
            .and_then(J::num)
            .map(|n| format!(", parallel: {}", n.floor()))
            .unwrap_or_default();
        let sessions = item
            .get("sessions")
            .map(|value| {
                let entries: Vec<String> = value
                    .fields()
                    .unwrap_or_default()
                    .iter()
                    .map(|(agent, count)| {
                        format!(
                            "{agent} {}",
                            count.num().map(|n| n.floor() as u64).unwrap_or_default()
                        )
                    })
                    .collect();
                if entries.is_empty() {
                    ", sessions: none".to_string()
                } else {
                    format!(", sessions: {}", entries.join(", "))
                }
            })
            .unwrap_or_default();
        let _ = writeln!(
            table,
            "profile\tProfile {name}{mark}, rounds: {rounds}{parallel}{sessions}"
        );
        let (rows, more) = profile_table_with(named, item);
        table.push_str(&rows);
        agents.extend(more);
    }
    role_rows(out, table.as_bytes())?;
    named_agents_block(out, supervisor, &mut agents)?;
    Ok(agents)
}

fn notes_entry(root: &Path, project: &ProjectConfig, file: &LoopFile) -> Option<(Vec<u8>, bool)> {
    let root_bytes = path_bytes(root);
    let root_text = String::from_utf8_lossy(&root_bytes);
    if let Some(dir) = file
        .value
        .as_ref()
        .and_then(|value| value.get("navigator"))
        .and_then(|value| value.get(&root_text))
        .and_then(|item| item.get("dir"))
        .and_then(J::str)
    {
        return Some((dir.as_bytes().to_vec(), true));
    }
    let project_dir = project.navigator();
    if !project_dir.is_empty() {
        return Some((project_dir.into_bytes(), true));
    }
    Some((b".navigator".to_vec(), false))
}

fn notes_inside_repo(root: &Path, project: &ProjectConfig, file: &LoopFile) -> bool {
    let Some((entry, explicit)) = notes_entry(root, project, file) else {
        return false;
    };
    let root_bytes = path_bytes(root);
    let Some(notes) = super::navigate::notes_dir(&root_bytes, &entry) else {
        return false;
    };
    let notes_path = PathBuf::from(os_from_bytes(&notes));
    if !explicit && !notes_path.is_dir() {
        return false;
    }
    let Some(out) = issue::command("git", root).ok().and_then(|mut cmd| {
        cmd.args(["rev-parse", "--show-toplevel"])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()
    }) else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let out_bytes = issue::strip_git_terminator(&out.stdout).to_vec();
    let top = PathBuf::from(os_from_bytes(&out_bytes));
    let Ok(top) = crate::paths::canonical(&top) else {
        return false;
    };
    notes_path.starts_with(&top)
}

fn normalize_shared_dir(project_root: &[u8], raw: &[u8]) -> Vec<u8> {
    let raw = slashes(raw);
    let mut path = if raw == b"~" || raw.starts_with(b"~/") || is_absolute_path(&raw) {
        raw
    } else {
        let root = slashes(project_root);
        let joined = join_shared(&root, &raw);
        collapse_path(&joined)
    };
    while path.len() > 1
        && path.ends_with(b"/")
        && !(cfg!(windows) && path.len() == 3 && path[0].is_ascii_alphabetic() && path[1] == b':')
    {
        path.pop();
    }
    show_path(&path)
}

fn slashes(raw: &[u8]) -> Vec<u8> {
    if cfg!(windows) {
        raw.iter()
            .map(|b| if *b == b'\\' { b'/' } else { *b })
            .collect()
    } else {
        raw.to_vec()
    }
}

fn is_drive_root(path: &[u8]) -> bool {
    cfg!(windows)
        && path.len() >= 3
        && path[0].is_ascii_alphabetic()
        && path[1] == b':'
        && path[2] == b'/'
}

fn is_absolute_path(path: &[u8]) -> bool {
    path.starts_with(b"/") || is_drive_root(path)
}

fn join_shared(root: &[u8], rel: &[u8]) -> Vec<u8> {
    if root.is_empty() {
        return rel.to_vec();
    }
    let mut out = root.to_vec();
    if !out.ends_with(b"/") {
        out.push(b'/');
    }
    out.extend_from_slice(rel);
    out
}

fn collapse_path(path: &[u8]) -> Vec<u8> {
    let (prefix, rest): (&[u8], &[u8]) = if cfg!(windows) && path.starts_with(b"//") {
        let after = &path[2..];
        let mut splits = after.splitn(3, |b| *b == b'/');
        let server = splits.next().unwrap_or(b"");
        let share = splits.next().unwrap_or(b"");
        let tail = splits.next().unwrap_or(b"");
        if !server.is_empty() && !share.is_empty() {
            (&path[..2 + server.len() + 1 + share.len()], tail)
        } else {
            (b"//", after)
        }
    } else if is_drive_root(path) {
        (&path[..3], &path[3..])
    } else if let Some(rest) = path.strip_prefix(b"/") {
        (b"/", rest)
    } else if let Some(rest) = path.strip_prefix(b"~/") {
        (b"~/", rest)
    } else {
        (b"", path)
    };
    let mut parts: Vec<&[u8]> = Vec::new();
    for part in rest.split(|b| *b == b'/') {
        if part.is_empty() || part == b"." {
            continue;
        }
        if part == b".." {
            if let Some(last) = parts.last()
                && *last != b".."
            {
                parts.pop();
            } else if prefix.is_empty() {
                parts.push(part);
            }
            continue;
        }
        parts.push(part);
    }
    if parts.is_empty() {
        return if prefix.is_empty() {
            b".".to_vec()
        } else {
            prefix.to_vec()
        };
    }
    let mut out = prefix.to_vec();
    if !out.is_empty() && !out.ends_with(b"/") {
        out.push(b'/');
    }
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out.push(b'/');
        }
        out.extend_from_slice(part);
    }
    out
}

fn show_path(path: &[u8]) -> Vec<u8> {
    let Some(home) = env::var_os("HOME").filter(|h| !h.is_empty()) else {
        return path.to_vec();
    };
    let home_bytes = path_bytes(Path::new(&home)).into_owned();
    let home_bytes = home_bytes
        .strip_suffix(b"/")
        .unwrap_or(&home_bytes)
        .to_vec();
    if path == home_bytes.as_slice() {
        return b"~".to_vec();
    }
    let mut prefix = home_bytes;
    prefix.push(b'/');
    if let Some(rest) = path.strip_prefix(prefix.as_slice()) {
        let mut out = b"~/".to_vec();
        out.extend_from_slice(rest);
        return out;
    }
    path.to_vec()
}

fn settings_block(
    out: &mut impl Write,
    file: &LoopFile,
    root: &Path,
    warning: bool,
) -> io::Result<()> {
    parts_line(
        out,
        &[
            b"Loop file: ",
            &file.path,
            if file.present {
                b""
            } else {
                b" (does not exist)"
            },
        ],
    )?;
    if !file.problems.is_empty() {
        parts_line(out, &[b"Invoke: off (the loop file is not valid)"])?;
        parts_line(out, &[b"Signal: off (the loop file is not valid)"])?;
        parts_line(out, &[b"Commit notes: off"])?;
        parts_line(out, &[b"Stats: on"])?;
        if warning {
            parts_line(out, &[b"Warning: the notes are inside the project repository; commits go on its current branch."])?;
        }
        parts_line(
            out,
            &[b"Profile: none: work refuses the file until its problems are corrected"],
        )?;
        let mut agents = BTreeSet::new();
        if let Some(supervisor) = file.raw.as_ref().and_then(|value| value.get("supervisor")) {
            named_agents_block(out, supervisor, &mut agents)?;
        }
        parts_line(out, &[b"Problems:"])?;
        indented(out, &file.problems)?;
        let install = agent_problems(&agents, root);
        if !install.is_empty() {
            indented(out, &install)?;
        }
        return Ok(());
    }
    if let Some(model) = file.navigator_model() {
        parts_line(out, &[b"Navigator model: ", model.as_bytes()])?;
    }
    match file.invoke_value() {
        Some(value) => parts_line(out, &[b"Invoke: ", value.as_bytes()])?,
        None => parts_line(out, &[b"Invoke: off (not set)"])?,
    }
    match file.value.as_ref().and_then(|value| value.get("signal")) {
        None => parts_line(out, &[b"Signal: off (not set)"])?,
        Some(value) => match value.str() {
            Some("all") => parts_line(out, &[b"Signal: all"])?,
            Some("bell") => parts_line(out, &[b"Signal: bell"])?,
            Some("off") => parts_line(out, &[b"Signal: off"])?,
            _ => parts_line(
                out,
                &[format!(
                    "Signal: off (unknown value {}; use \"all\", \"bell\" or \"off\")",
                    value.tojson()
                )
                .as_bytes()],
            )?,
        },
    }
    parts_line(
        out,
        &[b"Commit notes: ", file.navigator_commit_value().as_bytes()],
    )?;
    let root_bytes = path_bytes(root);
    match file.shared_notes(&root_bytes) {
        SharedNotes::Missing => parts_line(out, &[b"Shared notes: off (not set)"])?,
        SharedNotes::Refused => parts_line(out, &[b"Shared notes: off (refused)"])?,
        SharedNotes::Path(path) => {
            let shown = show_path(path.as_bytes());
            parts_line(out, &[b"Shared notes: ", &shown])?;
        }
    }
    match file.navigator_talk(&root_bytes) {
        None => parts_line(out, &[b"Talk: ask (not set)"])?,
        Some(value) => parts_line(out, &[b"Talk: ", value.as_bytes()])?,
    }
    parts_line(out, &[b"Stats: ", file.stats_value().as_bytes()])?;
    if warning {
        parts_line(out, &[b"Warning: the notes are inside the project repository; commits go on its current branch."])?;
    }
    let Some(supervisor) = file.value.as_ref().and_then(|v| v.get("supervisor")) else {
        parts_line(
            out,
            &[b"Profile: none: work runs every role in the agent of its own session, with that agent's default model and effort"],
        )?;
        return parts_line(out, &[b"Problems: none"]);
    };
    let agents = profile_rows(out, supervisor, root)?;
    let problems = agent_problems(&agents, root);
    if problems.is_empty() {
        parts_line(out, &[b"Problems: none"])
    } else {
        parts_line(out, &[b"Problems:"])?;
        indented(out, &problems)
    }
}

pub fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    let show = match args {
        [] => false,
        [arg] if arg.as_encoded_bytes() == b"--show" => true,
        _ => return refuse(b"usage: blt-loop config [--show]", None),
    };
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let project = read_project(&root, blt_dir.as_deref());
    let file = read_loop_file(&root, "");
    let loop_name = issue::loop_name(self_path);
    let root_bytes = path_bytes(&root);
    let mut out = io::stdout().lock();
    if !show {
        parts_line(&mut out, &[b"Role:  configurator"])?;
        parts_line(
            &mut out,
            &[
                b"Root:  ",
                &root_bytes,
                b" (paths below are relative to it)",
            ],
        )?;
    }
    mode_block(&mut out, &project, &loop_name)?;
    let warning = notes_inside_repo(&root, &project, &file);
    settings_block(&mut out, &file, &root, warning)?;
    if !show {
        parts_line(&mut out, &[b"Read:  ", &project.shown])?;
        parts_line(&mut out, &[b"       ", &file.path])?;
        parts_line(
            &mut out,
            &[
                b"Write: ",
                &project.shown,
                b" (only its loop section, after the person confirms)",
            ],
        )?;
        parts_line(
            &mut out,
            &[
                b"       ",
                &file.path,
                b" (after the person confirms the whole file)",
            ],
        )?;
        let mut blt = b"cd ".to_vec();
        blt.extend_from_slice(&quote(&root_bytes, false));
        blt.extend_from_slice(b" && ");
        if let Some(dir) = &blt_dir {
            blt.extend_from_slice(b"BLT_DIR=");
            blt.extend_from_slice(&quote(dir, false));
            blt.push(b' ');
        }
        blt.extend_from_slice(b"blt");
        let rendered_loop = loop_text::render_loop_name(self_path, &loop_name, blt_dir.as_deref());
        loop_text::instructions(
            &mut out,
            include_str!("../../loop/roles/config.md"),
            &[
                (b"CONFIG", &project.shown[..]),
                (b"LOOP_FILE", &file.path[..]),
                (b"BLT", &blt[..]),
                (b"LOOP", &rendered_loop[..]),
            ],
        )?;
    }
    Ok(0)
}

pub fn invoke(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    if !args.is_empty() {
        return refuse(b"usage: blt-loop invoke", None);
    }
    let file = read_loop_file(Path::new("."), "");
    let loop_name = issue::loop_name(self_path);
    let mut out = io::stdout().lock();
    let mut enabled = false;
    if !file.present {
        parts_line(
            &mut out,
            &[b"Invoke: off (no loop file at ", &file.path, b")"],
        )?;
    } else if !file.problems.is_empty() {
        parts_line(
            &mut out,
            &[
                b"Invoke: off (the loop file ",
                &file.path,
                b" is not valid:)",
            ],
        )?;
        indented(&mut out, &file.problems)?;
        parts_line(
            &mut out,
            &[b"Next: the person runs ", &loop_name, b" config"],
        )?;
    } else if let Some(value) = file.invoke_value() {
        parts_line(
            &mut out,
            &[
                b"Invoke: ",
                value.as_bytes(),
                b" (loop file ",
                &file.path,
                b")",
            ],
        )?;
        enabled = value != "off";
    } else {
        parts_line(
            &mut out,
            &[b"Invoke: off (no \"invoke\" key in ", &file.path, b")"],
        )?;
    }
    let template = if enabled {
        include_str!("../../loop/roles/invoke.md")
    } else {
        include_str!("../../loop/roles/invoke-off.md")
    };
    let rendered_loop = loop_text::render_loop_name(self_path, &loop_name, None);
    loop_text::instructions(&mut out, template, &[(b"LOOP", &rendered_loop[..])])?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(text: &str) -> Vec<String> {
        loop_problems(&json::stream(text.as_bytes()).unwrap()[0], "")
    }

    #[test]
    fn loop_filter_checks_entries_in_order() {
        assert_eq!(
            problems(
                r#"{"supervisor": {"default": "p", "profiles": {"p": {"designer": {"agent": "agy", "model": "m", "effort": ""}, "architect": {"agent": "x", "model": "m", "effort": "e"}, "dev": {"agent": "claude", "model": "m", "effort": "e"}, "audit": {"lead": {"agent": "codex", "model": "m", "effort": "e"}, "extra": []}, "closer": {"agent": "claude", "model": "m", "effort": "e"}}}}}"#
            ),
            vec![
                "supervisor.profiles.p.architect.agent: unsupported agent \"x\"; use \"claude\", \"codex\", \"agy\", \"opencode\", \"devin\" or \"pi\""
            ]
        );
        assert_eq!(
            problems(r#"{"supervisor": {"default": "q", "profiles": {"p": {}}}}"#)
                .last()
                .unwrap(),
            "supervisor.default: no profile named \"q\""
        );
        assert!(problems(r#"{"receive": {"ci_wait_seconds": 1e1}}"#).is_empty());
        assert_eq!(problems("[]"), vec!["the file is not a JSON object"]);
    }

    #[test]
    fn navigator_model_is_a_loop_file_text() {
        assert!(
            problems(r#"{"navigator": {"model": "MODEL", "/p": {"dir": "notes"}}}"#).is_empty()
        );
        for value in ["3", "\"\"", "\"a\\nb\"", "null", "[]", "{}"] {
            assert_eq!(
                problems(&format!(r#"{{"navigator": {{"model": {value}}}}}"#)),
                vec!["navigator.model: not a text"],
                "{value}"
            );
        }
    }

    #[test]
    fn stats_setting_is_on_or_off() {
        assert!(problems(r#"{"stats": "on"}"#).is_empty());
        assert!(problems(r#"{"stats": "off"}"#).is_empty());
        assert_eq!(
            problems(r#"{"stats": "yes"}"#),
            vec!["stats: unknown value \"yes\"; use \"on\" or \"off\""]
        );
    }

    #[test]
    fn signal_setting_accepts_values_and_ignores_a_wrong_one() {
        for value in ["all", "bell", "off", "loud", "3", "null", "[]"] {
            assert!(
                problems(&format!(
                    r#"{{"signal": {}}}"#,
                    if value == "3" || value == "null" || value == "[]" {
                        value.to_string()
                    } else {
                        format!("\"{value}\"")
                    }
                ))
                .is_empty(),
                "{value}"
            );
        }
    }

    #[test]
    fn opencode_is_a_known_profile_agent() {
        let text = r#"{"supervisor": {"default": {"opencode": "p"}, "profiles": {"p": {"designer": {"agent": "opencode", "model": "provider/model", "effort": "high"}, "architect": {"agent": "opencode", "model": "provider/model", "effort": "high"}, "dev": {"agent": "opencode", "model": "provider/model", "effort": "high"}, "audit": {"lead": {"agent": "opencode", "model": "provider/model", "effort": "high"}, "extra": []}, "closer": {"agent": "opencode", "model": "provider/model", "effort": "high"}}}}}"#;
        assert!(problems(text).is_empty());
        assert!(problems(&text.replace("opencode", "claude")).is_empty());
    }

    #[test]
    fn pi_is_a_known_profile_agent() {
        let text = r#"{"supervisor": {"default": {"pi": "p"}, "profiles": {"p": {"designer": {"agent": "pi", "model": "provider/model", "effort": "high"}, "architect": {"agent": "pi", "model": "provider/model", "effort": "high"}, "dev": {"agent": "pi", "model": "provider/model", "effort": "high"}, "audit": {"lead": {"agent": "pi", "model": "provider/model", "effort": "high"}, "extra": []}, "closer": {"agent": "pi", "model": "provider/model", "effort": "high"}}}}}"#;
        assert!(problems(text).is_empty());
        assert!(problems(&text.replace("pi", "claude")).is_empty());
        assert_eq!(
            problems(&text.replace(r#""effort": "high""#, r#""effort": """#))[0],
            "supervisor.profiles.p.designer.effort: not a text"
        );
    }

    #[test]
    fn devin_is_a_known_profile_agent_without_effort() {
        let text = r#"{"supervisor": {"default": {"devin": "p"}, "profiles": {"p": {"designer": {"agent": "devin", "model": "model-devin", "effort": ""}, "architect": {"agent": "devin", "model": "model-devin", "effort": "high"}, "dev": {"agent": "devin", "model": "model-devin", "effort": ""}, "audit": {"lead": {"agent": "devin", "model": "model-devin", "effort": ""}, "extra": []}, "closer": {"agent": "devin", "model": "model-devin", "effort": "low"}}}}}"#;
        assert!(problems(text).is_empty());
        let mixed = text.replace(
            r#""agent": "devin", "model": "model-devin", "effort": """#,
            r#""agent": ["claude", "devin"], "model": "model-devin", "effort": """#,
        );
        assert_eq!(
            problems(&mixed)[0],
            "supervisor.profiles.p.designer.effort: not a text"
        );
    }

    #[test]
    fn peak_hours_are_a_profile_entry_key() {
        let text = r#"{"supervisor": {"default": "p", "profiles": {"p": {
            "designer": {"agent": "claude", "model": "m", "effort": "e"},
            "architect": {"agent": "claude", "model": "m", "effort": "e"},
            "dev": {"agent": "claude", "model": "m", "effort": "e",
                    "peak_hours": [{"days": "mon-fri", "hours": ["01:00-04:00", "06:00-10:00"]}]},
            "audit": {"lead": {"agent": "claude", "model": "m", "effort": "e"}, "extra": []},
            "closer": {"agent": "claude", "model": "m", "effort": "e"}
        }}}}"#;
        assert!(problems(text).is_empty());
        let value = &json::stream(text.as_bytes()).unwrap()[0];
        let profile = value
            .get("supervisor")
            .and_then(|v| v.get("profiles"))
            .and_then(|v| v.get("p"))
            .unwrap();
        let (table, _) = profile_table(profile);
        assert!(
            table.contains("dev\tclaude\tm\te\tmon-fri 01:00-04:00,06:00-10:00\n"),
            "{table}"
        );
        let mut shown = Vec::new();
        role_rows(&mut shown, table.as_bytes()).unwrap();
        let shown = String::from_utf8(shown).unwrap();
        assert!(
            shown.contains(
                "  dev        claude, m, e, peak hours mon-fri 01:00-04:00,06:00-10:00 UTC\n"
            ),
            "{shown}"
        );
        let bad = text.replace(r#""days": "mon-fri""#, r#""days": "funday""#);
        let found = problems(&bad);
        assert_eq!(
            found[0],
            "supervisor.profiles.p.dev.peak_hours[0].days: unknown day \"funday\"; use mon, tue, wed, thu, fri, sat or sun"
        );
    }

    #[test]
    fn chosen_profile_must_exist() {
        let value = &json::stream(br#"{"supervisor": {"default": "p", "profiles": {"p": {}}}}"#)
            .unwrap()[0];
        assert_eq!(
            loop_problems(value, "z").last().unwrap(),
            "--profile: no profile named \"z\"; profiles: p"
        );
    }

    #[test]
    fn supervisor_projects_checks_object_text_and_profile() {
        let valid = r#"{"supervisor": {"default": "p", "projects": {"/no/such/dir": "p", "/empty": ""}, "profiles": {"p": {}, "": {}}}}"#;
        assert!(
            !problems(valid)
                .iter()
                .any(|line| line.starts_with("supervisor.projects")),
            "{:?}",
            problems(valid)
        );
        let empty = r#"{"supervisor": {"default": "p", "projects": {}, "profiles": {"p": {}}}}"#;
        assert!(
            !problems(empty)
                .iter()
                .any(|line| line.starts_with("supervisor.projects")),
            "{:?}",
            problems(empty)
        );
        let not_object =
            r#"{"supervisor": {"default": "p", "projects": ["p"], "profiles": {"p": {}}}}"#;
        assert!(
            problems(not_object)
                .iter()
                .any(|line| line == "supervisor.projects: not a JSON object"),
            "{:?}",
            problems(not_object)
        );
        let bad_entries = r#"{"supervisor": {"default": "p", "projects": {"/a": 3, "/b": "", "/c": "missing"}, "profiles": {"p": {}}}}"#;
        let found = problems(bad_entries);
        for expected in [
            "supervisor.projects./a: not a text",
            "supervisor.projects./b: no profile named \"\"",
            "supervisor.projects./c: no profile named \"missing\"",
        ] {
            assert!(
                found.iter().any(|line| line == expected),
                "missing {expected} in {found:?}"
            );
        }
        for (text, broken) in [
            (
                r#"{"supervisor": {"default": "p", "projects": {"/r": "missing"}}}"#,
                "supervisor: no \"profiles\" key",
            ),
            (
                r#"{"supervisor": {"default": "p", "projects": {"/r": "missing"}, "profiles": []}}"#,
                "supervisor.profiles: not a JSON object",
            ),
        ] {
            let found = problems(text);
            assert!(found.iter().any(|line| line == broken), "{found:?}");
            assert!(
                found
                    .iter()
                    .any(|line| line == "supervisor.projects./r: no profile named \"missing\""),
                "{found:?}"
            );
        }
    }

    #[test]
    fn role_and_agent_lists_expand_in_order() {
        let value = &json::stream(
            br#"{"supervisor":{"default":"p","profiles":{"p":{
                "designer":{"agent":"claude","model":"m","effort":"e"},
                "architect":{"agent":"claude","model":"m","effort":"e"},
                "dev":{"agent":["codex","claude"],"model":"m","effort":"e"},
                "audit":{"lead":{"agent":"claude","model":"m","effort":"e"},"extra":[]},
                "closer":[{"agent":"claude","model":"a","effort":"e"},{"agent":"codex","model":"b","effort":"e"}]
            }}}}"#,
        )
        .unwrap()[0];
        assert!(loop_problems(value, "").is_empty());
        let profile = value
            .get("supervisor")
            .and_then(|v| v.get("profiles"))
            .and_then(|v| v.get("p"))
            .unwrap();
        let (table, agents) = profile_table(profile);
        assert!(table.contains("dev\tcodex\tm\te\ndev\tclaude\tm\te\n"));
        assert!(table.contains("closer\tclaude\ta\te\ncloser\tcodex\tb\te\n"));
        assert!(agents.contains("codex") && agents.contains("claude"));
    }

    #[test]
    fn gate_profile_key_is_an_optional_role_entry() {
        let value = &json::stream(
            br#"{"supervisor":{"default":"p","profiles":{"p":{
                "designer":{"agent":"claude","model":"m","effort":"e"},
                "architect":{"agent":"claude","model":"m","effort":"e"},
                "dev":{"agent":"claude","model":"m","effort":"e"},
                "gate":{"agent":"claude","model":"m-gate","effort":"low"},
                "audit":{"lead":{"agent":"claude","model":"m","effort":"e"},"extra":[]},
                "closer":{"agent":"claude","model":"m","effort":"e"}
            }}}}"#,
        )
        .unwrap()[0];
        assert!(loop_problems(value, "").is_empty());
        let profile_value = value
            .get("supervisor")
            .and_then(|v| v.get("profiles"))
            .and_then(|v| v.get("p"))
            .unwrap();
        let (table, agents) = profile_table(profile_value);
        assert!(table.contains("gate\tclaude\tm-gate\tlow\n"), "{table}");
        assert!(agents.contains("claude"));
        let bad = value
            .tojson()
            .replace(r#""model":"m-gate""#, r#""model":"m-gate","x":1"#);
        let bad = &json::stream(bad.as_bytes()).unwrap()[0];
        assert!(
            loop_problems(bad, "")
                .iter()
                .any(|line| line == "supervisor.profiles.p.gate: unknown key \"x\""),
            "{:?}",
            loop_problems(bad, "")
        );
        let listed =
            json::stream(br#"{"gate":[],"designer":{"agent":"claude","model":"m","effort":"e"}}"#)
                .unwrap()[0]
                .clone();
        let mut problems = Vec::new();
        profile("p", &listed, &[], &mut problems);
        assert!(
            problems
                .iter()
                .any(|line| line == "p.gate: empty list; give at least one role entry"),
            "{problems:?}"
        );
    }

    #[test]
    fn empty_role_list_is_refused() {
        let value = &json::stream(
            br#"{"designer": [], "architect": {"agent": [], "model": "m", "effort": "e"}}"#,
        )
        .unwrap()[0];
        let mut problems = Vec::new();
        profile("p", value, &[], &mut problems);
        assert!(
            problems
                .iter()
                .any(|line| line == "p.designer: empty list; give at least one role entry"),
            "{problems:?}"
        );
        assert!(
            problems
                .iter()
                .any(|line| line == "p.architect.agent: empty list; give at least one agent"),
            "{problems:?}"
        );
    }

    #[test]
    fn opencode_skill_file_checks_order_and_fallback() {
        use std::process;
        use std::sync::atomic::{AtomicUsize, Ordering};

        static N: AtomicUsize = AtomicUsize::new(0);

        struct TestDir(PathBuf);

        impl Drop for TestDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        let base = env::temp_dir().join("billet-loop-config-tests");
        fs::create_dir_all(&base).unwrap();
        let dir = loop {
            let number = N.fetch_add(1, Ordering::SeqCst);
            let path = base.join(format!("opencode-skill-{}-{number}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break TestDir(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create {}: {error}", path.display()),
            }
        };

        let root = fs::canonicalize(&dir.0).unwrap();
        let home_dir = root.join("home");
        let xdg_dir = root.join("xdg");
        let home = path_bytes(&home_dir).into_owned();
        let xdg = path_bytes(&xdg_dir).into_owned();

        let own_xdg_path = xdg_dir.join("opencode/skills/blt-loop/SKILL.md");
        let own_default_path = home_dir.join(".config/opencode/skills/blt-loop/SKILL.md");
        let claude_path = home_dir.join(".claude/skills/blt-loop/SKILL.md");
        let agents_path = home_dir.join(".agents/skills/blt-loop/SKILL.md");

        let own_xdg = path_bytes(&own_xdg_path).into_owned();
        let own_default = path_bytes(&own_default_path).into_owned();
        let claude = path_bytes(&claude_path).into_owned();
        let agents = path_bytes(&agents_path).into_owned();

        let write_skill = |path: &Path| {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"skill\n").unwrap();
        };

        assert_eq!(opencode_skill_file(&root, &home, &xdg), own_xdg);
        assert_eq!(opencode_skill_file(&root, &home, b""), own_default);

        write_skill(&agents_path);
        assert_eq!(opencode_skill_file(&root, &home, &xdg), agents);
        assert_eq!(opencode_skill_file(&root, &home, b""), agents);

        write_skill(&claude_path);
        assert_eq!(opencode_skill_file(&root, &home, &xdg), claude);
        assert_eq!(opencode_skill_file(&root, &home, b""), claude);

        write_skill(&own_xdg_path);
        assert_eq!(opencode_skill_file(&root, &home, &xdg), own_xdg);
        assert_eq!(opencode_skill_file(&root, &home, b""), claude);

        write_skill(&own_default_path);
        assert_eq!(opencode_skill_file(&root, &home, b""), own_default);

        fs::remove_file(&own_xdg_path).unwrap();
        assert_eq!(opencode_skill_file(&root, &home, &xdg), claude);
        fs::remove_file(&claude_path).unwrap();
        assert_eq!(opencode_skill_file(&root, &home, &xdg), agents);
        fs::remove_file(&agents_path).unwrap();
        assert_eq!(opencode_skill_file(&root, &home, &xdg), own_xdg);
    }

    #[test]
    fn pi_skill_file_checks_own_and_agents_fallback() {
        use std::process;
        use std::sync::atomic::{AtomicUsize, Ordering};

        static N: AtomicUsize = AtomicUsize::new(0);

        struct TestDir(PathBuf);

        impl Drop for TestDir {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        let base = env::temp_dir().join("billet-loop-config-tests");
        fs::create_dir_all(&base).unwrap();
        let dir = loop {
            let number = N.fetch_add(1, Ordering::SeqCst);
            let path = base.join(format!("pi-skill-{}-{number}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break TestDir(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create {}: {error}", path.display()),
            }
        };

        let root = fs::canonicalize(&dir.0).unwrap();
        let home_dir = root.join("home");
        let custom_dir = root.join("custom-agent");
        let home = path_bytes(&home_dir).into_owned();
        let custom = path_bytes(&custom_dir).into_owned();

        let own_custom_path = custom_dir.join("skills/blt-loop/SKILL.md");
        let own_default_path = home_dir.join(".pi/agent/skills/blt-loop/SKILL.md");
        let agents_path = home_dir.join(".agents/skills/blt-loop/SKILL.md");

        let own_custom = path_bytes(&own_custom_path).into_owned();
        let own_default = path_bytes(&own_default_path).into_owned();
        let agents = path_bytes(&agents_path).into_owned();

        let write_skill = |path: &Path| {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"skill\n").unwrap();
        };

        assert_eq!(pi_skill_file(&root, &home, &custom), own_custom);
        assert_eq!(pi_skill_file(&root, &home, b""), own_default);
        let own_home = home_dir.join("home-agent/skills/blt-loop/SKILL.md");
        let home_form = path_bytes(Path::new("~/home-agent")).into_owned();
        assert_eq!(
            pi_skill_file(&root, &home, &home_form),
            path_bytes(&own_home).into_owned()
        );

        write_skill(&agents_path);
        assert_eq!(pi_skill_file(&root, &home, &custom), agents);
        assert_eq!(pi_skill_file(&root, &home, b""), agents);

        write_skill(&own_custom_path);
        assert_eq!(pi_skill_file(&root, &home, &custom), own_custom);
        assert_eq!(pi_skill_file(&root, &home, b""), agents);

        write_skill(&own_default_path);
        assert_eq!(pi_skill_file(&root, &home, b""), own_default);

        fs::remove_file(&own_custom_path).unwrap();
        assert_eq!(pi_skill_file(&root, &home, &custom), agents);
        fs::remove_file(&agents_path).unwrap();
        assert_eq!(pi_skill_file(&root, &home, &custom), own_custom);
    }

    #[test]
    fn normalize_shared_dir_resolves_relative_paths_from_project_root() {
        let cases = [
            ("/other/elsewhere/app", "../team", "/other/elsewhere/team"),
            ("/other/elsewhere/app/", "../team", "/other/elsewhere/team"),
            ("/other/elsewhere/app", "x/y", "/other/elsewhere/app/x/y"),
            ("/other/elsewhere/app", "x/y/", "/other/elsewhere/app/x/y"),
            (
                "/other/elsewhere/app",
                "x//y/./z/../w",
                "/other/elsewhere/app/x/y/w",
            ),
            ("/other/elsewhere/app", ".", "/other/elsewhere/app"),
            ("/other/elsewhere/app", "./", "/other/elsewhere/app"),
            ("/app", "..", "/"),
            ("/app", "../../team", "/team"),
            ("/", "team", "/team"),
            ("/", "..", "/"),
            ("rel/app", "../team", "rel/team"),
            ("app", "../../team", "../team"),
            ("app", "..", "."),
            ("", "../team", "../team"),
            ("/other/elsewhere/app", "~", "~"),
            ("/other/elsewhere/app", "~/", "~"),
            ("/other/elsewhere/app", "~/team/", "~/team"),
            ("/other/elsewhere/app", "/other/abs/", "/other/abs"),
            ("~/elsewhere/app", "../team", "~/elsewhere/team"),
            ("~/app", "..", "~"),
        ];
        for (root, raw, expected) in cases {
            assert_eq!(
                String::from_utf8(normalize_shared_dir(root.as_bytes(), raw.as_bytes())).unwrap(),
                expected,
                "root={root} raw={raw}"
            );
        }
    }
}
