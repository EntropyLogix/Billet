use crate::json::{self, J};
use crate::{os_from_bytes, path_bytes};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ProjectConfig {
    pub shown: Vec<u8>,
    #[allow(dead_code)]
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
}

impl LoopFile {
    pub fn fs_path(&self, root: &Path) -> PathBuf {
        root.join(os_from_bytes(&self.path))
    }
}

fn env_bytes(name: &str) -> Vec<u8> {
    env::var_os(name)
        .map(|value| path_bytes(Path::new(&value)).into_owned())
        .unwrap_or_default()
}

pub fn loop_file_path() -> Vec<u8> {
    if cfg!(windows) {
        let appdata = env_bytes("APPDATA");
        if !appdata.is_empty() {
            let mut out = appdata;
            out.extend_from_slice(b"/blt/loop.json");
            return out;
        }
    }
    let mut out = env_bytes("XDG_CONFIG_HOME");
    if out.is_empty() {
        out = env_bytes("HOME");
        out.extend_from_slice(b"/.config");
    }
    out.extend_from_slice(b"/blt/loop.json");
    out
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

fn entry(p: &str, value: &J, out: &mut Vec<String>) {
    let Some(fields) = value.fields() else {
        out.push(format!("{p}: not a JSON object"));
        return;
    };
    for (key, _) in fields {
        if !matches!(key.as_str(), "agent" | "model" | "effort") {
            out.push(format!("{p}: unknown key {}", tojson(key)));
        }
    }
    text(p, value, "agent", out);
    text(p, value, "model", out);
    let agy_empty = value.get("agent").is_some_and(|a| a.is("agy"))
        && value.get("effort").is_some_and(|e| e.is(""));
    if !agy_empty {
        text(p, value, "effort", out);
    }
    if let Some(agent) = value.get("agent").and_then(J::str)
        && !agent.is_empty()
        && !matches!(agent, "claude" | "codex" | "agy")
    {
        out.push(format!(
            "{p}.agent: unsupported agent {}; use \"claude\", \"codex\" or \"agy\"",
            tojson(agent)
        ));
    }
}

fn audit(p: &str, value: &J, out: &mut Vec<String>) {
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
        Some(lead) => entry(&format!("{p}.lead"), lead, out),
        None => out.push(format!("{p}: no \"lead\" key")),
    }
    match value.get("extra") {
        None => out.push(format!("{p}: no \"extra\" key")),
        Some(J::Arr(items)) => {
            for (i, item) in items.iter().enumerate() {
                entry(&format!("{p}.extra[{i}]"), item, out);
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

fn profile(p: &str, value: &J, out: &mut Vec<String>) {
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
            "designer" | "architect" | "dev" | "audit" | "closer" | "rounds" | "supervisor"
        ) {
            out.push(format!("{p}: unknown key {}", tojson(key)));
        }
    }
    if let Some(rounds) = value.get("rounds")
        && !whole(rounds, 9999.0)
    {
        out.push(format!("{p}.rounds: not a whole number from 1 to 9999"));
    }
    for role in ["designer", "architect", "dev", "audit", "closer"] {
        if !value.has(role) {
            out.push(format!("{p}: no \"{role}\" key"));
        }
    }
    for role in ["designer", "architect", "dev", "closer"] {
        if let Some(item) = value.get(role) {
            entry(&format!("{p}.{role}"), item, out);
        }
    }
    if let Some(item) = value.get("audit") {
        audit(&format!("{p}.audit"), item, out);
    }
}

fn supervisor(s: &J, chosen: &str, out: &mut Vec<String>) {
    let Some(fields) = s.fields() else {
        out.push("supervisor: not a JSON object".into());
        return;
    };
    for (key, _) in fields {
        if key != "default" && key != "profiles" {
            out.push(format!("supervisor: unknown key {}", tojson(key)));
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
                profile(&format!("supervisor.profiles.{name}"), item, out);
            }
        }
    }
    let missing = |name: &str| profiles.is_some_and(|p| p.fields().is_some() && !p.has(name));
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
                if !matches!(agent.as_str(), "claude" | "codex" | "agy" | "*") {
                    out.push(format!(
                        "supervisor.default: unknown agent {}; use \"claude\", \"codex\", \"agy\" or \"*\"",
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
    if !chosen.is_empty() && missing(chosen) {
        out.push(format!("--profile: no profile named {}", tojson(chosen)));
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
            "invoke" | "supervisor" | "navigator" | "receive"
        ) {
            out.push(format!("unknown key {}", tojson(key)));
        }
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
                    let label = tojson(key);
                    let Some(keys) = item.fields() else {
                        out.push(format!("navigator.{label}: not a JSON object"));
                        continue;
                    };
                    for (inner, _) in keys {
                        if inner != "dir" {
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
    if let Some(s) = value.get("supervisor") {
        supervisor(s, chosen, &mut out);
    }
    out
}

pub fn read_loop_file(root: &Path, chosen: &str) -> LoopFile {
    let path = loop_file_path();
    let mut file = LoopFile {
        path,
        present: false,
        problems: Vec::new(),
        value: None,
    };
    let fs_path = file.fs_path(root);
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
    if !problems.is_empty() {
        file.problems = lines_with(&problems.join("\n"), |line| format!("- {line}"));
        return file;
    }
    file.value = Some(value);
    file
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
                "supervisor.profiles.p.architect.agent: unsupported agent \"x\"; use \"claude\", \"codex\" or \"agy\""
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
    fn chosen_profile_must_exist() {
        let value = &json::stream(br#"{"supervisor": {"default": "p", "profiles": {"p": {}}}}"#)
            .unwrap()[0];
        assert_eq!(
            loop_problems(value, "z").last().unwrap(),
            "--profile: no profile named \"z\""
        );
    }
}
