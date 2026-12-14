use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const TOOLS: &[&str] = &["blt", "git", "gh", "claude", "codex", "agy"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Recorded,
    Written,
}

pub struct Recipe {
    pub source: Source,
    pub ported: bool,
    pub unix_only: bool,
    pub windows_only: bool,
    pub linux_only: bool,
    pub skip_shell_macos: bool,
    pub skip_git_internal: bool,
    pub entry: Option<String>,
    pub env: BTreeMap<String, String>,
    pub repos: BTreeMap<String, String>,
    pub stubs: BTreeMap<String, Vec<StubReply>>,
    pub setup: Vec<Step>,
    pub calls: Vec<Call>,
}

pub struct StubReply {
    pub args: Vec<Vec<u8>>,
    pub status: i64,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub write_flag: Option<String>,
    pub git_checkout: Option<(String, String)>,
    pub git_push: Option<(String, String, String, String)>,
    pub capture: Option<(String, String)>,
}

pub struct Call {
    pub args: Vec<String>,
    pub cwd: String,
    pub env: BTreeMap<String, String>,
    pub unset_env: Vec<String>,
    pub stdin: Option<Vec<u8>>,
    pub setup: Vec<Step>,
    pub wait_for_file: Option<String>,
    pub normalize: Vec<Rule>,
    pub git_rebase_stderr: bool,
    pub pins: BTreeMap<String, Pin>,
    pub captures: BTreeMap<String, Capture>,
}

pub struct Capture {
    pub stderr: bool,
    pub before: Vec<u8>,
    pub after: Vec<u8>,
    pub conflict_key: bool,
}

pub enum PinTarget {
    Rev(String),
    Subject(String),
    FromStdout { before: Vec<u8>, after: Vec<u8> },
}

pub struct Pin {
    pub repo: String,
    pub target: PinTarget,
}

pub enum Step {
    Write {
        path: String,
        bytes: Vec<u8>,
    },
    WriteExpanded {
        path: String,
        text: String,
    },
    Mkdir {
        path: String,
    },
    Rename {
        from: String,
        to: String,
    },
    Chmod {
        path: String,
        mode: u32,
    },
    Symlink {
        path: String,
        target: String,
    },
    LinkGit {
        path: String,
    },
    LinkJq {
        path: String,
    },
    WrapTool {
        tool: String,
        dir: String,
    },
    Git {
        args: Vec<String>,
        cwd: String,
    },
    Blt {
        args: Vec<String>,
        cwd: String,
    },
    Pin {
        name: String,
        repo: String,
        rev: String,
    },
}

pub enum Target {
    Stdout,
    Stderr,
    File(String),
    Paths,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Commit,
    Iso,
    Utc,
    Duration,
    Tokens,
    Claim,
    Uuid,
    Pid,
    Temp,
    Version,
    Day,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Commit => "commit",
            Kind::Iso => "iso",
            Kind::Utc => "utc",
            Kind::Duration => "duration",
            Kind::Tokens => "tokens",
            Kind::Claim => "claim",
            Kind::Uuid => "uuid",
            Kind::Pid => "pid",
            Kind::Temp => "temp",
            Kind::Version => "version",
            Kind::Day => "day",
        }
    }
}

pub struct Rule {
    pub target: Target,
    pub before: Vec<u8>,
    pub after: Vec<u8>,
    pub unless: Option<Vec<u8>>,
    pub kind: Kind,
    pub name: Option<String>,
}

fn keys<'a>(
    value: &'a Value,
    allowed: &[&str],
    ctx: &str,
) -> Result<&'a Map<String, Value>, String> {
    let map = value
        .as_object()
        .ok_or_else(|| format!("{ctx}: must be an object"))?;
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("{ctx}: unknown key {key:?}"));
        }
    }
    Ok(map)
}

fn get<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    map.get(key)
}

fn string(value: &Value, ctx: &str) -> Result<String, String> {
    value
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("{ctx}: must be a string"))
}

fn boolean(map: &Map<String, Value>, key: &str, ctx: &str) -> Result<bool, String> {
    match get(map, key) {
        None => Ok(false),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| format!("{ctx}.{key}: must be a boolean")),
    }
}

fn bytes(value: &Value, ctx: &str) -> Result<Vec<u8>, String> {
    match value {
        Value::String(text) => Ok(text.as_bytes().to_vec()),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let n = item
                    .as_u64()
                    .ok_or_else(|| format!("{ctx}: byte must be a number"))?;
                if n > 255 {
                    return Err(format!("{ctx}: byte {n} out of range"));
                }
                out.push(n as u8);
            }
            Ok(out)
        }
        _ => Err(format!("{ctx}: must be a string or a byte array")),
    }
}

fn strings(value: &Value, ctx: &str) -> Result<Vec<String>, String> {
    let items = value
        .as_array()
        .ok_or_else(|| format!("{ctx}: must be an array"))?;
    items
        .iter()
        .enumerate()
        .map(|(i, item)| string(item, &format!("{ctx}[{i}]")))
        .collect()
}

fn env_map(value: &Value, ctx: &str) -> Result<BTreeMap<String, String>, String> {
    let map = value
        .as_object()
        .ok_or_else(|| format!("{ctx}: must be an object"))?;
    let mut out = BTreeMap::new();
    for (key, value) in map {
        out.insert(key.clone(), string(value, &format!("{ctx}.{key}"))?);
    }
    Ok(out)
}

pub fn check_rel(path: &str, ctx: &str) -> Result<(), String> {
    if path == "." {
        return Ok(());
    }
    if path.is_empty() {
        return Err(format!("{ctx}: empty path"));
    }
    if path.starts_with('/') || path.starts_with('\\') || path.starts_with('~') {
        return Err(format!("{ctx}: absolute path {path:?}"));
    }
    if path.contains('\\') || path.contains(':') || path.contains('\0') {
        return Err(format!("{ctx}: bad path {path:?}"));
    }
    for part in path.split('/') {
        if part.is_empty() || part == ".." {
            return Err(format!("{ctx}: bad component in {path:?}"));
        }
    }
    Ok(())
}

pub fn check_name(name: &str, ctx: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '-'))
        && !name.contains("..")
        && !name.ends_with('/')
        && !name.contains("//");
    if ok {
        Ok(())
    } else {
        Err(format!("{ctx}: bad name {name:?}"))
    }
}

fn step(value: &Value, ctx: &str) -> Result<Step, String> {
    let map = value
        .as_object()
        .ok_or_else(|| format!("{ctx}: step must be an object"))?;
    if map.contains_key("write") {
        let map = keys(value, &["write", "text", "bytes"], ctx)?;
        let path = string(&map["write"], &format!("{ctx}.write"))?;
        check_rel_or_root(&path, &format!("{ctx}.write"))?;
        let bytes = match (get(map, "text"), get(map, "bytes")) {
            (Some(v), None) | (None, Some(v)) => bytes(v, &format!("{ctx}.text"))?,
            (None, None) => Vec::new(),
            (Some(_), Some(_)) => {
                return Err(format!("{ctx}: write takes text or bytes, not both"));
            }
        };
        return Ok(Step::Write { path, bytes });
    }
    if map.contains_key("write_expanded") {
        let map = keys(value, &["write_expanded", "text"], ctx)?;
        let path = string(&map["write_expanded"], &format!("{ctx}.write_expanded"))?;
        check_rel_or_root(&path, &format!("{ctx}.write_expanded"))?;
        let text = match get(map, "text") {
            Some(v) => string(v, &format!("{ctx}.text"))?,
            None => String::new(),
        };
        return Ok(Step::WriteExpanded { path, text });
    }
    if map.contains_key("rename") {
        let map = keys(value, &["rename", "to"], ctx)?;
        let from = string(&map["rename"], &format!("{ctx}.rename"))?;
        let to = string(
            map.get("to").ok_or_else(|| format!("{ctx}.to: required"))?,
            &format!("{ctx}.to"),
        )?;
        check_rel(&from, &format!("{ctx}.rename"))?;
        check_rel(&to, &format!("{ctx}.to"))?;
        return Ok(Step::Rename { from, to });
    }
    if map.contains_key("mkdir") {
        keys(value, &["mkdir"], ctx)?;
        let path = string(&map["mkdir"], &format!("{ctx}.mkdir"))?;
        check_rel_or_root(&path, &format!("{ctx}.mkdir"))?;
        return Ok(Step::Mkdir { path });
    }
    if map.contains_key("chmod") {
        let map = keys(value, &["chmod", "mode"], ctx)?;
        let path = string(&map["chmod"], &format!("{ctx}.chmod"))?;
        check_rel_or_root(&path, &format!("{ctx}.chmod"))?;
        let mode = match get(map, "mode") {
            Some(Value::String(text)) => u32::from_str_radix(text, 8)
                .ok()
                .filter(|mode| *mode <= 0o777)
                .ok_or_else(|| format!("{ctx}.mode: must be an octal mode"))?,
            _ => return Err(format!("{ctx}.mode: must be an octal mode")),
        };
        return Ok(Step::Chmod { path, mode });
    }
    if map.contains_key("symlink") {
        let map = keys(value, &["symlink", "target"], ctx)?;
        let path = string(&map["symlink"], &format!("{ctx}.symlink"))?;
        check_rel_or_root(&path, &format!("{ctx}.symlink"))?;
        let target = match get(map, "target") {
            Some(value) => string(value, &format!("{ctx}.target"))?,
            None => return Err(format!("{ctx}.target: required")),
        };
        return Ok(Step::Symlink { path, target });
    }
    if map.contains_key("link_git") {
        keys(value, &["link_git"], ctx)?;
        let path = string(&map["link_git"], &format!("{ctx}.link_git"))?;
        check_rel_or_root(&path, &format!("{ctx}.link_git"))?;
        return Ok(Step::LinkGit { path });
    }
    if map.contains_key("link_jq") {
        keys(value, &["link_jq"], ctx)?;
        let path = string(&map["link_jq"], &format!("{ctx}.link_jq"))?;
        check_rel_or_root(&path, &format!("{ctx}.link_jq"))?;
        return Ok(Step::LinkJq { path });
    }
    if map.contains_key("wrap_tool") {
        let map = keys(value, &["wrap_tool"], ctx)?;
        let map = keys(&map["wrap_tool"], &["tool", "dir"], ctx)?;
        let tool = string(&map["tool"], &format!("{ctx}.wrap_tool.tool"))?;
        if !TOOLS.contains(&tool.as_str()) && tool != "mkdir" {
            return Err(format!("{ctx}.wrap_tool.tool: unknown tool {tool:?}"));
        }
        let dir = string(&map["dir"], &format!("{ctx}.wrap_tool.dir"))?;
        if dir != "${BIN}" {
            check_rel_or_root(&dir, &format!("{ctx}.wrap_tool.dir"))?;
        }
        return Ok(Step::WrapTool { tool, dir });
    }
    if map.contains_key("git") {
        let map = keys(value, &["git", "cwd"], ctx)?;
        let args = strings(&map["git"], &format!("{ctx}.git"))?;
        let cwd = cwd_of(map, ctx)?;
        return Ok(Step::Git { args, cwd });
    }
    if map.contains_key("blt") {
        let map = keys(value, &["blt", "cwd"], ctx)?;
        let args = strings(&map["blt"], &format!("{ctx}.blt"))?;
        let cwd = cwd_of(map, ctx)?;
        return Ok(Step::Blt { args, cwd });
    }
    if map.contains_key("pin") {
        let map = keys(value, &["pin", "repo", "rev"], ctx)?;
        let name = string(&map["pin"], &format!("{ctx}.pin"))?;
        check_name(&name, &format!("{ctx}.pin"))?;
        let repo = match get(map, "repo") {
            Some(v) => string(v, &format!("{ctx}.repo"))?,
            None => ".".into(),
        };
        check_rel(&repo, &format!("{ctx}.repo"))?;
        let rev = match get(map, "rev") {
            Some(v) => string(v, &format!("{ctx}.rev"))?,
            None => "HEAD".into(),
        };
        return Ok(Step::Pin { name, repo, rev });
    }
    Err(format!("{ctx}: unknown step"))
}

fn cwd_of(map: &Map<String, Value>, ctx: &str) -> Result<String, String> {
    let cwd = match get(map, "cwd") {
        Some(v) => string(v, &format!("{ctx}.cwd"))?,
        None => ".".into(),
    };
    check_rel_or_root(&cwd, &format!("{ctx}.cwd"))?;
    Ok(cwd)
}

fn check_rel_or_root(path: &str, ctx: &str) -> Result<(), String> {
    if let Some(rest) = path
        .strip_prefix("${CASE}/")
        .or_else(|| path.strip_prefix("${HOME}/"))
    {
        check_rel(rest, ctx)
    } else if path == "${CASE}" || path == "${HOME}" {
        Ok(())
    } else if let Some(rest) = path.strip_prefix("${STATE:") {
        let Some(end) = rest.find('}') else {
            return Err(format!("{ctx}: bad path {path:?}"));
        };
        check_rel(&rest[..end], ctx)?;
        let tail = &rest[end + 1..];
        if tail.is_empty() {
            Ok(())
        } else if let Some(tail) = tail.strip_prefix('/') {
            check_rel(tail, ctx)
        } else {
            Err(format!("{ctx}: bad path {path:?}"))
        }
    } else {
        check_rel(path, ctx)
    }
}

fn steps(value: &Value, ctx: &str) -> Result<Vec<Step>, String> {
    let items = value
        .as_array()
        .ok_or_else(|| format!("{ctx}: must be an array"))?;
    items
        .iter()
        .enumerate()
        .map(|(i, item)| step(item, &format!("{ctx}[{i}]")))
        .collect()
}

fn kind(name: &str, ctx: &str) -> Result<Kind, String> {
    Ok(match name {
        "commit" => Kind::Commit,
        "iso" => Kind::Iso,
        "utc" => Kind::Utc,
        "duration" => Kind::Duration,
        "tokens" => Kind::Tokens,
        "claim" => Kind::Claim,
        "uuid" => Kind::Uuid,
        "pid" => Kind::Pid,
        "temp" => Kind::Temp,
        "version" => Kind::Version,
        "day" => Kind::Day,
        _ => return Err(format!("{ctx}: unknown kind {name:?}")),
    })
}

fn check_target_file(path: &str, ctx: &str) -> Result<(), String> {
    let mut scrubbed = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(start) = rest.find("<commit:") {
        scrubbed.push_str(&rest[..start]);
        let after = &rest[start + 8..];
        let Some(end) = after.find('>') else {
            return Err(format!("{ctx}: bad path {path:?}"));
        };
        scrubbed.push_str("commit");
        rest = &after[end + 1..];
    }
    scrubbed.push_str(rest);
    check_rel(&scrubbed, ctx)
}

fn rule(value: &Value, ctx: &str) -> Result<Rule, String> {
    let map = keys(
        value,
        &["target", "before", "after", "unless", "kind", "name"],
        ctx,
    )?;
    let target = match get(map, "target") {
        Some(v) => string(v, &format!("{ctx}.target"))?,
        None => return Err(format!("{ctx}.target: required")),
    };
    let target = match target.as_str() {
        "stdout" => Target::Stdout,
        "stderr" => Target::Stderr,
        "paths" => Target::Paths,
        file if file.starts_with("file:") => {
            let path = &file[5..];
            check_target_file(path, &format!("{ctx}.target"))?;
            Target::File(path.to_string())
        }
        _ => return Err(format!("{ctx}.target: unknown target {target:?}")),
    };
    let before = match get(map, "before") {
        Some(v) => bytes(v, &format!("{ctx}.before"))?,
        None => Vec::new(),
    };
    let after = match get(map, "after") {
        Some(v) => bytes(v, &format!("{ctx}.after"))?,
        None => Vec::new(),
    };
    let unless = match get(map, "unless") {
        Some(v) => Some(bytes(v, &format!("{ctx}.unless"))?),
        None => None,
    };
    let kind = match get(map, "kind") {
        Some(v) => kind(&string(v, &format!("{ctx}.kind"))?, &format!("{ctx}.kind"))?,
        None => return Err(format!("{ctx}.kind: required")),
    };
    let name = match get(map, "name") {
        Some(v) => {
            let name = string(v, &format!("{ctx}.name"))?;
            check_name(&name, &format!("{ctx}.name"))?;
            Some(name)
        }
        None => None,
    };
    Ok(Rule {
        target,
        before,
        after,
        unless,
        kind,
        name,
    })
}

fn stub_reply(value: &Value, ctx: &str) -> Result<StubReply, String> {
    let map = keys(
        value,
        &[
            "args",
            "status",
            "stdout",
            "stderr",
            "write_flag",
            "git_checkout",
            "git_push",
            "capture",
        ],
        ctx,
    )?;
    let args = match get(map, "args") {
        Some(v) => v
            .as_array()
            .ok_or_else(|| format!("{ctx}.args: must be an array"))?
            .iter()
            .enumerate()
            .map(|(i, v)| bytes(v, &format!("{ctx}.args[{i}]")))
            .collect::<Result<_, String>>()?,
        None => return Err(format!("{ctx}.args: required")),
    };
    let status = match get(map, "status") {
        Some(v) => {
            let n = v
                .as_i64()
                .ok_or_else(|| format!("{ctx}.status: must be a number"))?;
            if !(0..=255).contains(&n) {
                return Err(format!("{ctx}.status: {n} out of range"));
            }
            n
        }
        None => 0,
    };
    let stdout = match get(map, "stdout") {
        Some(v) => bytes(v, &format!("{ctx}.stdout"))?,
        None => Vec::new(),
    };
    let stderr = match get(map, "stderr") {
        Some(v) => bytes(v, &format!("{ctx}.stderr"))?,
        None => Vec::new(),
    };
    let write_flag = match get(map, "write_flag") {
        Some(v) => {
            let flag = string(v, &format!("{ctx}.write_flag"))?;
            if flag.is_empty() {
                return Err(format!("{ctx}.write_flag: must not be empty"));
            }
            Some(flag)
        }
        None => None,
    };
    let git_checkout = match get(map, "git_checkout") {
        Some(v) => {
            let items = strings(v, &format!("{ctx}.git_checkout"))?;
            if items.len() != 2 || items[0].is_empty() || items[1].is_empty() {
                return Err(format!("{ctx}.git_checkout: must be [repo, rev]"));
            }
            let mut iter = items.into_iter();
            Some((iter.next().unwrap(), iter.next().unwrap()))
        }
        None => None,
    };
    let git_push = match get(map, "git_push") {
        Some(v) => {
            let items = strings(v, &format!("{ctx}.git_push"))?;
            if items.len() != 4 || items.iter().any(String::is_empty) {
                return Err(format!(
                    "{ctx}.git_push: must be [from_repo, to_repo, ref, rev]"
                ));
            }
            let mut iter = items.into_iter();
            Some((
                iter.next().unwrap(),
                iter.next().unwrap(),
                iter.next().unwrap(),
                iter.next().unwrap(),
            ))
        }
        None => None,
    };
    let capture = match get(map, "capture") {
        Some(v) => {
            let map = keys(v, &["path", "input"], &format!("{ctx}.capture"))?;
            let path = match get(map, "path") {
                Some(v) => string(v, &format!("{ctx}.capture.path"))?,
                None => return Err(format!("{ctx}.capture.path: required")),
            };
            let input = match get(map, "input") {
                Some(v) => string(v, &format!("{ctx}.capture.input"))?,
                None => return Err(format!("{ctx}.capture.input: required")),
            };
            if path.is_empty() {
                return Err(format!("{ctx}.capture.path: must not be empty"));
            }
            if !(input == "stdin" || input == "last" || input.starts_with("--")) {
                return Err(format!(
                    "{ctx}.capture.input: must be \"stdin\", \"last\" or a --flag"
                ));
            }
            Some((path, input))
        }
        None => None,
    };
    Ok(StubReply {
        args,
        status,
        stdout,
        stderr,
        write_flag,
        git_checkout,
        git_push,
        capture,
    })
}

fn pin(value: &Value, ctx: &str) -> Result<Pin, String> {
    let map = keys(value, &["repo", "rev", "subject", "from_stdout"], ctx)?;
    let repo = match get(map, "repo") {
        Some(v) => string(v, &format!("{ctx}.repo"))?,
        None => ".".into(),
    };
    check_rel(&repo, &format!("{ctx}.repo"))?;
    let target = match (
        get(map, "rev"),
        get(map, "subject"),
        get(map, "from_stdout"),
    ) {
        (Some(v), None, None) => PinTarget::Rev(string(v, &format!("{ctx}.rev"))?),
        (None, Some(v), None) => {
            let subject = string(v, &format!("{ctx}.subject"))?;
            if subject.is_empty() {
                return Err(format!("{ctx}.subject: must not be empty"));
            }
            PinTarget::Subject(subject)
        }
        (None, None, Some(v)) => {
            let m = keys(v, &["before", "after"], &format!("{ctx}.from_stdout"))?;
            let before = bytes(
                m.get("before")
                    .ok_or_else(|| format!("{ctx}.from_stdout.before: required"))?,
                &format!("{ctx}.from_stdout.before"),
            )?;
            let after = bytes(
                m.get("after")
                    .ok_or_else(|| format!("{ctx}.from_stdout.after: required"))?,
                &format!("{ctx}.from_stdout.after"),
            )?;
            if before.is_empty() || after.is_empty() {
                return Err(format!("{ctx}.from_stdout: empty anchor"));
            }
            PinTarget::FromStdout { before, after }
        }
        (None, None, None) => PinTarget::Rev("HEAD".into()),
        _ => {
            return Err(format!(
                "{ctx}: pin takes at most one of rev, subject, or from_stdout"
            ));
        }
    };
    Ok(Pin { repo, target })
}

fn capture(value: &Value, ctx: &str) -> Result<Capture, String> {
    let map = keys(value, &["target", "before", "after", "kind"], ctx)?;
    let target = match get(map, "target") {
        Some(v) => string(v, &format!("{ctx}.target"))?,
        None => return Err(format!("{ctx}.target: required")),
    };
    let stderr = match target.as_str() {
        "stdout" => false,
        "stderr" => true,
        _ => return Err(format!("{ctx}.target: unknown target {target:?}")),
    };
    let before = match get(map, "before") {
        Some(v) => bytes(v, &format!("{ctx}.before"))?,
        None => Vec::new(),
    };
    let after = match get(map, "after") {
        Some(v) => bytes(v, &format!("{ctx}.after"))?,
        None => Vec::new(),
    };
    if before.is_empty() || after.is_empty() {
        return Err(format!("{ctx}: empty anchor"));
    }
    let conflict_key = match get(map, "kind") {
        Some(v) => match string(v, &format!("{ctx}.kind"))?.as_str() {
            "temp" => false,
            "conflict_key" => true,
            other => return Err(format!("{ctx}.kind: unknown kind {other:?}")),
        },
        None => return Err(format!("{ctx}.kind: required")),
    };
    Ok(Capture {
        stderr,
        before,
        after,
        conflict_key,
    })
}

fn call(value: &Value, ctx: &str) -> Result<Call, String> {
    let map = keys(
        value,
        &[
            "args",
            "cwd",
            "env",
            "unset_env",
            "stdin",
            "setup",
            "wait_for_file",
            "normalize",
            "git_rebase_stderr",
            "pins",
            "captures",
        ],
        ctx,
    )?;
    let args = match get(map, "args") {
        Some(v) => strings(v, &format!("{ctx}.args"))?,
        None => return Err(format!("{ctx}.args: required")),
    };
    let cwd = cwd_of(map, ctx)?;
    let env = match get(map, "env") {
        Some(v) => env_map(v, &format!("{ctx}.env"))?,
        None => BTreeMap::new(),
    };
    let unset_env = match get(map, "unset_env") {
        Some(v) => strings(v, &format!("{ctx}.unset_env"))?,
        None => Vec::new(),
    };
    let stdin = match get(map, "stdin") {
        Some(v) => Some(bytes(v, &format!("{ctx}.stdin"))?),
        None => None,
    };
    let setup = match get(map, "setup") {
        Some(v) => steps(v, &format!("{ctx}.setup"))?,
        None => Vec::new(),
    };
    let wait_for_file = get(map, "wait_for_file")
        .map(|v| {
            let at = format!("{ctx}.wait_for_file");
            let path = string(v, &at)?;
            check_rel(&path, &at)?;
            Ok::<_, String>(path)
        })
        .transpose()?;
    let normalize = match get(map, "normalize") {
        Some(v) => {
            let items = v
                .as_array()
                .ok_or_else(|| format!("{ctx}.normalize: must be an array"))?;
            items
                .iter()
                .enumerate()
                .map(|(i, item)| rule(item, &format!("{ctx}.normalize[{i}]")))
                .collect::<Result<_, String>>()?
        }
        None => Vec::new(),
    };
    let pins = match get(map, "pins") {
        Some(v) => {
            let map = v
                .as_object()
                .ok_or_else(|| format!("{ctx}.pins: must be an object"))?;
            let mut out = BTreeMap::new();
            for (name, value) in map {
                check_name(name, &format!("{ctx}.pins"))?;
                out.insert(name.clone(), pin(value, &format!("{ctx}.pins.{name}"))?);
            }
            out
        }
        None => BTreeMap::new(),
    };
    let captures = match get(map, "captures") {
        Some(v) => {
            let map = v
                .as_object()
                .ok_or_else(|| format!("{ctx}.captures: must be an object"))?;
            let mut out = BTreeMap::new();
            for (name, value) in map {
                check_name(name, &format!("{ctx}.captures"))?;
                out.insert(
                    name.clone(),
                    capture(value, &format!("{ctx}.captures.{name}"))?,
                );
            }
            out
        }
        None => BTreeMap::new(),
    };
    Ok(Call {
        args,
        cwd,
        env,
        unset_env,
        stdin,
        setup,
        wait_for_file,
        normalize,
        git_rebase_stderr: boolean(map, "git_rebase_stderr", ctx)?,
        pins,
        captures,
    })
}

pub fn parse(value: &Value) -> Result<Recipe, String> {
    let map = keys(
        value,
        &[
            "source",
            "ported",
            "unix_only",
            "windows_only",
            "linux_only",
            "skip_shell_macos",
            "skip_git_internal",
            "entry",
            "env",
            "repos",
            "stubs",
            "setup",
            "calls",
        ],
        "recipe",
    )?;
    let source = match get(map, "source") {
        Some(v) => match string(v, "recipe.source")?.as_str() {
            "recorded" => Source::Recorded,
            "written" => Source::Written,
            other => return Err(format!("recipe.source: unknown source {other:?}")),
        },
        None => return Err("recipe.source: required".into()),
    };
    let entry = get(map, "entry")
        .map(|value| -> Result<String, String> {
            let name = string(value, "recipe.entry")?;
            check_rel(&name, "recipe.entry")?;
            if name == "." || name.contains('/') {
                return Err("recipe.entry: must be a file name".into());
            }
            Ok(name)
        })
        .transpose()?;
    let repos = match get(map, "repos") {
        Some(v) => {
            let map = v.as_object().ok_or("recipe.repos: must be an object")?;
            let mut out = BTreeMap::new();
            for (name, value) in map {
                check_name(name, "recipe.repos")?;
                let path = string(value, &format!("recipe.repos.{name}"))?;
                check_rel(&path, &format!("recipe.repos.{name}"))?;
                out.insert(name.clone(), path);
            }
            out
        }
        None => BTreeMap::new(),
    };
    let stubs = match get(map, "stubs") {
        Some(v) => {
            let map = v.as_object().ok_or("recipe.stubs: must be an object")?;
            let mut out = BTreeMap::new();
            for (tool, value) in map {
                if !TOOLS.contains(&tool.as_str()) {
                    return Err(format!("recipe.stubs: unknown tool {tool:?}"));
                }
                let items = value
                    .as_array()
                    .ok_or_else(|| format!("recipe.stubs.{tool}: must be an array"))?;
                let list = items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| stub_reply(item, &format!("recipe.stubs.{tool}[{i}]")))
                    .collect::<Result<_, String>>()?;
                out.insert(tool.clone(), list);
            }
            out
        }
        None => BTreeMap::new(),
    };
    let calls: Vec<Call> = match get(map, "calls") {
        Some(v) => {
            let items = v.as_array().ok_or("recipe.calls: must be an array")?;
            if items.is_empty() {
                return Err("recipe.calls: must not be empty".into());
            }
            items
                .iter()
                .enumerate()
                .map(|(i, item)| call(item, &format!("calls[{i}]")))
                .collect::<Result<_, String>>()?
        }
        None => return Err("recipe.calls: required".into()),
    };
    let unix_only = boolean(map, "unix_only", "recipe")?;
    let linux_only = boolean(map, "linux_only", "recipe")?;
    let windows_only = boolean(map, "windows_only", "recipe")?;
    if windows_only && (unix_only || linux_only || source != Source::Written) {
        return Err("recipe.windows_only: needs a written case for Windows only".into());
    }
    let mut captured = std::collections::BTreeSet::new();
    for (i, call) in calls.iter().enumerate() {
        if call.env.contains_key("BLT_TEST_NAV_FAIL_AT")
            && !(source == Source::Written && linux_only)
        {
            return Err(format!(
                "calls[{i}].env: BLT_TEST_NAV_FAIL_AT needs a written linux_only case"
            ));
        }
        for name in call.captures.keys() {
            if !captured.insert(name) {
                return Err(format!("calls[{i}].captures: duplicate name {name:?}"));
            }
        }
    }
    Ok(Recipe {
        source,
        ported: boolean(map, "ported", "recipe")?,
        unix_only,
        linux_only,
        windows_only,
        skip_shell_macos: boolean(map, "skip_shell_macos", "recipe")?,
        skip_git_internal: boolean(map, "skip_git_internal", "recipe")?,
        entry,
        env: match get(map, "env") {
            Some(v) => env_map(v, "recipe.env")?,
            None => BTreeMap::new(),
        },
        repos,
        stubs,
        setup: match get(map, "setup") {
            Some(v) => steps(v, "recipe.setup")?,
            None => Vec::new(),
        },
        calls,
    })
}

pub fn load(path: &Path) -> Result<Recipe, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&value)
}
