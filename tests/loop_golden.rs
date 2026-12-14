#[path = "loop_golden/commits.rs"]
mod commits;
#[path = "loop_golden/normalize.rs"]
mod normalize;
#[path = "loop_golden/prompts.rs"]
mod prompts;
#[path = "loop_golden/recipe.rs"]
mod recipe;
#[path = "loop_golden/sandbox.rs"]
mod sandbox;
#[path = "loop_golden/stubs.rs"]
mod stubs;

use commits::CommitNames;
use normalize::CallOut;
use recipe::{Kind, Recipe, Source, Step};
use sandbox::{Entry, Sandbox};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;

const RELEASE_SCRIPT_BLOB: &str = "83d9728070ddc5b8d96386573fa923b278dbefaa";
#[cfg(unix)]
const RELEASE_SKILL_VERSION: &[u8] = b"1.5.0\n";

fn record_requested(value: Option<&str>, linux: bool) -> Result<bool, String> {
    match value {
        None => Ok(false),
        Some("record") if linux => Ok(true),
        Some("record") => Err("goldens can be recorded only on Linux".into()),
        Some(_) => Err("BLT_LOOP_GOLDEN must be record or unset".into()),
    }
}

fn manifest() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn saved_path() -> &'static OsStr {
    static PATH: OnceLock<OsString> = OnceLock::new();
    PATH.get_or_init(|| std::env::var_os("PATH").unwrap_or_default())
}

fn find_on_path(name: &str) -> Result<PathBuf, String> {
    for dir in std::env::split_paths(saved_path()) {
        for candidate in [dir.join(name), dir.join(format!("{name}.exe"))] {
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    Err(format!("{name} is not on PATH"))
}

fn real_git() -> Result<PathBuf, String> {
    static GIT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    GIT.get_or_init(|| find_on_path("git")).clone()
}

fn real_tar() -> Result<PathBuf, String> {
    static TAR: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    TAR.get_or_init(|| find_on_path("tar")).clone()
}

fn real_blt() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_blt"))
}

fn rust_loop() -> Result<&'static str, String> {
    option_env!("CARGO_BIN_EXE_blt-loop")
        .ok_or_else(|| "case needs the Rust blt-loop binary but none is built".to_string())
}

fn native_name() -> &'static str {
    if cfg!(windows) {
        "blt-loop.exe"
    } else {
        "blt-loop"
    }
}

fn rust_entry(sand: &Sandbox) -> PathBuf {
    sand.home.join("loop/bin").join(native_name())
}

fn harness_git(args: &[&str], cwd: &Path) -> Result<String, String> {
    let out = Command::new(real_git()?)
        .args(args)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    String::from_utf8(out.stdout).map_err(|_| "git output is not UTF-8".to_string())
}

fn child_path(sand: &Sandbox) -> Result<OsString, String> {
    let mut parts: Vec<PathBuf> = vec![sand.bin.clone(), sand.home.join("loop/bin")];
    if let Some(dir) = real_blt().parent() {
        parts.push(dir.to_path_buf());
    }
    parts.extend(std::env::split_paths(saved_path()));
    std::env::join_paths(parts).map_err(|e| format!("PATH: {e}"))
}

enum Mode {
    Shell(PathBuf),
    Handoff(PathBuf, String),
    Rust(String),
}

impl Mode {
    fn name(&self) -> &'static str {
        match self {
            Mode::Shell(_) => "shell",
            Mode::Handoff(..) => "handoff",
            Mode::Rust(_) => "rust",
        }
    }
}

fn expand_env(sand: &Sandbox, env: &BTreeMap<String, String>, out: &mut Vec<(OsString, OsString)>) {
    for (key, value) in env {
        let value = value
            .replace("${BIN}", &sand.bin.to_string_lossy())
            .replace("${PATH_SEP}", if cfg!(windows) { ";" } else { ":" });
        #[cfg(windows)]
        let value = value.replace("${GIT_CMD}", &git_cmd().to_string_lossy());
        out.push((key.clone().into(), sand.expand(&value).into()));
    }
}

#[cfg(windows)]
fn git_cmd() -> PathBuf {
    let out = Command::new(real_git().unwrap())
        .arg("--exec-path")
        .output()
        .unwrap();
    let exec = PathBuf::from(
        String::from_utf8(out.stdout)
            .unwrap()
            .trim()
            .replace('/', "\\"),
    );
    if let Some(root) = exec.ancestors().nth(3) {
        let cmd = root.join("cmd");
        if cmd.join("git.exe").is_file() && !cmd.join("sh.exe").is_file() {
            return cmd;
        }
    }
    exec.parent().and_then(Path::parent).unwrap().join("bin")
}

fn step_env(
    sand: &Sandbox,
    recipe_env: &BTreeMap<String, String>,
    call_env: Option<&BTreeMap<String, String>>,
) -> Result<Vec<(OsString, OsString)>, String> {
    let mut env = sand.env(&child_path(sand)?);
    expand_env(sand, recipe_env, &mut env);
    if let Some(call_env) = call_env {
        expand_env(sand, call_env, &mut env);
    }
    Ok(env)
}

#[cfg(target_os = "linux")]
fn nav_fault(sand: &Sandbox) -> Result<PathBuf, String> {
    let so = sand.store.join("nav-fault.so");
    if so.exists() {
        return Ok(so);
    }
    let out = Command::new("cc")
        .args(["-shared", "-fPIC", "-o"])
        .arg(&so)
        .arg(manifest().join("tests/loop_navigator_fault.c"))
        .arg("-ldl")
        .output()
        .map_err(|e| format!("cc: {e}"))?;
    if !out.status.success() {
        return Err(format!("cc: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(so)
}

fn checked(cmd: &mut Command, ctx: &str) -> Result<Output, String> {
    cmd.stdin(Stdio::null());
    let out = cmd.output().map_err(|e| format!("{ctx}: spawn: {e}"))?;
    Ok(out)
}

fn run_steps(
    sand: &Sandbox,
    steps: &[Step],
    env: &[(OsString, OsString)],
    stub: &Path,
    names: &mut CommitNames,
    ctx: &str,
) -> Result<(), String> {
    for (i, step) in steps.iter().enumerate() {
        let at = format!("{ctx} setup[{i}]");
        match step {
            Step::Write { path, bytes } => {
                let file = sand.place(path)?;
                if let Some(dir) = file.parent() {
                    fs::create_dir_all(dir).map_err(|e| format!("{at}: {}: {e}", dir.display()))?;
                }
                fs::write(&file, bytes).map_err(|e| format!("{at}: {}: {e}", file.display()))?;
            }
            Step::WriteExpanded { path, text } => {
                let file = sand.place(path)?;
                if let Some(dir) = file.parent() {
                    fs::create_dir_all(dir).map_err(|e| format!("{at}: {}: {e}", dir.display()))?;
                }
                fs::write(&file, sand.expand_text(text))
                    .map_err(|e| format!("{at}: {}: {e}", file.display()))?;
            }
            Step::Rename { from, to } => {
                let old = sand.place(from)?;
                let new = sand.place(to)?;
                if new.symlink_metadata().is_ok() {
                    return Err(format!("{at}: {} already exists", new.display()));
                }
                fs::rename(&old, &new)
                    .map_err(|e| format!("{at}: {} to {}: {e}", old.display(), new.display()))?;
            }
            Step::Mkdir { path } => {
                let dir = sand.place(path)?;
                fs::create_dir_all(&dir).map_err(|e| format!("{at}: {}: {e}", dir.display()))?;
            }
            Step::Chmod { path, mode } => {
                let target = sand.place(path)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&target, fs::Permissions::from_mode(*mode))
                        .map_err(|e| format!("{at}: {}: {e}", target.display()))?;
                }
                #[cfg(not(unix))]
                return Err(format!(
                    "{at}: {}: chmod {mode:o} is Unix only",
                    target.display()
                ));
            }
            Step::Symlink { path, target } => {
                let link = sand.place(path)?;
                #[cfg(unix)]
                std::os::unix::fs::symlink(target, &link)
                    .map_err(|e| format!("{at}: {}: {e}", link.display()))?;
                #[cfg(not(unix))]
                return Err(format!(
                    "{at}: {} -> {target}: symlink is Unix only",
                    link.display()
                ));
            }
            Step::LinkGit { path } | Step::LinkJq { path } => {
                let link = sand.place(path)?;
                #[cfg(unix)]
                {
                    let target = match step {
                        Step::LinkGit { .. } => real_git()?,
                        Step::LinkJq { .. } => std::env::split_paths(saved_path())
                            .map(|dir| dir.join("jq"))
                            .find(|path| path.is_file())
                            .ok_or("jq is not on PATH")?,
                        _ => unreachable!(),
                    };
                    std::os::unix::fs::symlink(
                        std::path::absolute(&target)
                            .map_err(|e| format!("{at}: tool path: {e}"))?,
                        &link,
                    )
                    .map_err(|e| format!("{at}: {}: {e}", link.display()))?;
                }
                #[cfg(not(unix))]
                return Err(format!("{at}: {}: tool link is Unix only", link.display()));
            }
            Step::WrapTool { tool, dir } => {
                let target = match tool.as_str() {
                    "git" => Some(real_git()?),
                    "blt" => Some(real_blt().to_path_buf()),
                    "mkdir" => Some(find_on_path("mkdir")?),
                    "gh" | "claude" | "codex" | "agy" => None,
                    _ => unreachable!(),
                };
                let dir = if dir == "${BIN}" {
                    sand.bin.clone()
                } else {
                    sand.place(dir)?
                };
                stubs::install_wrapper(
                    &dir,
                    stub,
                    tool,
                    &sand.state.join("stub"),
                    target.as_deref(),
                )
                .map_err(|e| format!("{at}: wrap_tool {tool}: {e}"))?;
            }
            Step::Git { args, cwd } | Step::Blt { args, cwd } => {
                let (tool, label) = match step {
                    Step::Git { .. } => (real_git()?, "git"),
                    _ => (real_blt().to_path_buf(), "blt"),
                };
                let out = checked(
                    Command::new(tool)
                        .args(
                            args.iter()
                                .map(|a| expand_pins(&sand.expand_text(a), names))
                                .collect::<Vec<_>>(),
                        )
                        .current_dir(sand.place(cwd)?)
                        .env_clear()
                        .envs(env.iter().cloned()),
                    &at,
                )?;
                if !out.status.success() {
                    return Err(format!(
                        "{at}: {label} {} failed: {}",
                        args.join(" "),
                        String::from_utf8_lossy(&out.stderr)
                    ));
                }
            }
            Step::Pin { name, repo, rev } => {
                let dir = sand.work(repo);
                let id =
                    commits_id(sand, &dir, rev).map_err(|e| format!("{at}: pin {name}: {e}"))?;
                names.pin(&id, name).map_err(|e| format!("{at}: {e}"))?;
            }
        }
    }
    Ok(())
}

fn commits_id(sand: &Sandbox, dir: &Path, rev: &str) -> Result<String, String> {
    let env = step_env(sand, &BTreeMap::new(), None)?;
    let out = Command::new(real_git()?)
        .arg("-C")
        .arg(dir)
        .arg("rev-parse")
        .arg("--verify")
        .arg(format!("{rev}^{{commit}}"))
        .env_clear()
        .envs(env)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git rev-parse: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "rev-parse {rev} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    String::from_utf8(out.stdout)
        .map(|s| s.trim().to_string())
        .map_err(|_| "commit id is not UTF-8".to_string())
}

fn commit_by_subject(sand: &Sandbox, dir: &Path, subject: &str) -> Result<String, String> {
    let env = step_env(sand, &BTreeMap::new(), None)?;
    let cat = Command::new(real_git()?)
        .arg("-C")
        .arg(dir)
        .args([
            "cat-file",
            "--batch-all-objects",
            "--batch-check=%(objecttype)\t%(objectname)",
        ])
        .env_clear()
        .envs(env.iter().cloned())
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git cat-file: {e}"))?;
    if !cat.status.success() {
        return Err(format!(
            "git cat-file failed: {}",
            String::from_utf8_lossy(&cat.stderr)
        ));
    }
    let commits: Vec<&str> = std::str::from_utf8(&cat.stdout)
        .map_err(|_| "git cat-file output is not UTF-8".to_string())?
        .lines()
        .filter_map(|line| line.strip_prefix("commit\t"))
        .collect();
    if commits.is_empty() {
        return Err(format!("no commit with subject {subject:?}"));
    }
    let out = Command::new(real_git()?)
        .arg("-C")
        .arg(dir)
        .args(["log", "--no-walk=unsorted", "--format=%H%x09%s"])
        .args(&commits)
        .env_clear()
        .envs(env)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git log: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git log failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text =
        String::from_utf8(out.stdout).map_err(|_| "git log output is not UTF-8".to_string())?;
    let mut matches = Vec::new();
    for line in text.lines() {
        if let Some((id, subj)) = line.split_once('\t')
            && subj == subject
        {
            matches.push(id.to_string());
        }
    }
    match matches.len() {
        1 => Ok(matches.pop().unwrap()),
        0 => Err(format!("no commit with subject {subject:?}")),
        n => Err(format!("{n} commits with subject {subject:?}")),
    }
}

fn needs_commits(recipe: &Recipe) -> bool {
    recipe.setup.iter().any(|s| matches!(s, Step::Pin { .. }))
        || recipe.calls.iter().any(|c| {
            !c.pins.is_empty()
                || c.setup.iter().any(|s| matches!(s, Step::Pin { .. }))
                || c.normalize.iter().any(|r| r.kind == Kind::Commit)
        })
}

fn repos(sand: &Sandbox, recipe: &Recipe) -> Vec<(Option<String>, PathBuf)> {
    let mut out = Vec::new();
    if recipe.repos.is_empty() {
        return out;
    }
    let multi = recipe.repos.len() > 1;
    for (alias, rel) in &recipe.repos {
        let dir = sand.work(rel);
        if dir.exists() {
            out.push((multi.then(|| alias.clone()), dir));
        }
    }
    out
}

fn default_repo(sand: &Sandbox, recipe: &Recipe) -> Vec<(Option<String>, PathBuf)> {
    if !recipe.repos.is_empty() {
        return repos(sand, recipe);
    }
    let (work, env) = match (real_git(), step_env(sand, &BTreeMap::new(), None)) {
        (Ok(_), Ok(env)) => (sand.work.clone(), env),
        _ => return Vec::new(),
    };
    let ok = Command::new(real_git().unwrap())
        .arg("-C")
        .arg(&work)
        .args(["rev-parse", "--git-dir"])
        .env_clear()
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok { vec![(None, work)] } else { Vec::new() }
}

fn scan_commits(
    sand: &Sandbox,
    recipe: &Recipe,
    names: &mut CommitNames,
    call: usize,
) -> Result<(), String> {
    let env = step_env(sand, &recipe.env, None)?;
    for (alias, dir) in default_repo(sand, recipe) {
        scan_repo(&env, &dir, alias.as_deref(), names, call)?;
    }
    Ok(())
}

fn scan_repo(
    env: &[(OsString, OsString)],
    dir: &Path,
    alias: Option<&str>,
    names: &mut CommitNames,
    call: usize,
) -> Result<(), String> {
    let mut run = |args: &[&str]| -> Result<String, String> {
        let out = Command::new(real_git()?)
            .arg("-C")
            .arg(dir)
            .args(args)
            .env_clear()
            .envs(env.iter().cloned())
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
        if !out.status.success() {
            return Err(format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        String::from_utf8(out.stdout).map_err(|_| "git output is not UTF-8".to_string())
    };
    commits::scan_git(dir, alias, names, call, &mut run)
}

fn exec_call(
    sand: &Sandbox,
    mode: &Mode,
    entry: Option<&Path>,
    args: &[String],
    cwd: &Path,
    env: &[(OsString, OsString)],
    stdin: Option<&[u8]>,
) -> Result<Output, String> {
    let mut cmd = match (entry, mode) {
        (Some(entry), _) => Command::new(entry),
        (None, Mode::Rust(_)) => Command::new(rust_entry(sand)),
        (None, Mode::Shell(_) | Mode::Handoff(..)) => Command::new(sand.bin.join("blt-loop")),
    };
    cmd.args(args.iter().map(|a| sand.expand(a)).collect::<Vec<_>>())
        .current_dir(cwd)
        .env_clear()
        .envs(env.iter().cloned());
    if let Mode::Handoff(_, exe) = mode {
        cmd.env("BLT_LOOP_RUST", exe);
    }
    #[cfg(target_os = "linux")]
    if env
        .iter()
        .any(|(key, _)| key.as_encoded_bytes() == b"BLT_TEST_NAV_FAIL_AT")
    {
        cmd.env("LD_PRELOAD", nav_fault(sand)?);
    }
    let Some(bytes) = stdin else {
        return checked(&mut cmd, "call");
    };
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("call: spawn: {e}"))?;
    {
        let mut pipe = child.stdin.take().ok_or("call: no stdin")?;
        let _ = pipe.write_all(bytes);
    }
    child
        .wait_with_output()
        .map_err(|e| format!("call: wait: {e}"))
}

fn expand_pins(text: &str, names: &CommitNames) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("${PIN:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 6..];
        if let Some(end) = after.find('}') {
            let name = &after[..end];
            if let Some(id) = names.by_name(name) {
                out.push_str(id);
                rest = &after[end + 1..];
                continue;
            }
        }
        out.push_str("${PIN:");
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(unix)]
fn copy_skill(source: &Path, target: &Path) -> std::io::Result<()> {
    fs::create_dir_all(target)?;
    for item in fs::read_dir(source)? {
        let item = item?;
        let dest = target.join(item.file_name());
        if item.file_type()?.is_dir() {
            copy_skill(&item.path(), &dest)?;
        } else {
            fs::copy(item.path(), dest)?;
        }
    }
    Ok(())
}

fn set_up_mode(
    sand: &Sandbox,
    mode: &Mode,
    entry: Option<&Path>,
    stub: &Path,
) -> Result<(), String> {
    let script = match mode {
        Mode::Shell(script) | Mode::Handoff(script, _) => script,
        Mode::Rust(exe) => {
            let default_entry = rust_entry(sand);
            let target = entry.unwrap_or(&default_entry);
            fs::create_dir_all(target.parent().ok_or("entry must be in a folder")?)
                .map_err(|e| format!("entry folder: {e}"))?;
            stubs::copy_executable(stub, Path::new(exe), target)?;
            return Ok(());
        }
    };
    #[cfg(unix)]
    {
        let skill = sand.home.join("loop");
        let local_script = skill.join("bin/loop");
        if script != &local_script {
            let source = script
                .parent()
                .and_then(Path::parent)
                .ok_or("script has no skill dir")?;
            copy_skill(source, &skill).map_err(|e| format!("copy skill: {e}"))?;
        }
        fs::write(skill.join("VERSION"), RELEASE_SKILL_VERSION)
            .map_err(|e| format!("VERSION: {e}"))?;
        use std::os::unix::fs::PermissionsExt;
        let mut mode = fs::metadata(&local_script)
            .map_err(|e| format!("script mode: {e}"))?
            .permissions();
        mode.set_mode(mode.mode() | 0o111);
        fs::set_permissions(&local_script, mode).map_err(|e| format!("script mode: {e}"))?;
        if let Some(entry) = entry {
            if entry != local_script {
                fs::rename(&local_script, entry).map_err(|e| format!("move entry: {e}"))?;
            }
            return Ok(());
        }
        let link = sand.bin.join("blt-loop");
        if link.exists() {
            fs::remove_file(&link).map_err(|e| format!("blt-loop link: {e}"))?;
        }
        std::os::unix::fs::symlink(&local_script, &link)
            .map_err(|e| format!("blt-loop link: {e}"))?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = (sand, script, entry);
        Err("shell mode is Unix only".into())
    }
}

fn enc(bytes: &[u8]) -> Value {
    match std::str::from_utf8(bytes) {
        Ok(text) => Value::String(text.to_string()),
        Err(_) => Value::Array(bytes.iter().map(|b| Value::from(*b)).collect()),
    }
}

fn files_json(files: &BTreeMap<String, Option<Entry>>) -> Value {
    let mut map = Map::new();
    for (key, entry) in files {
        let value = match entry {
            None => Value::Null,
            Some(Entry::File(bytes)) => {
                let mut m = Map::new();
                m.insert("file".into(), enc(bytes));
                Value::Object(m)
            }
            Some(Entry::Link(bytes)) => {
                let mut m = Map::new();
                m.insert("symlink".into(), enc(bytes));
                Value::Object(m)
            }
            Some(Entry::Dir) => {
                let mut m = Map::new();
                m.insert("directory".into(), Value::Bool(true));
                Value::Object(m)
            }
        };
        map.insert(key.clone(), value);
    }
    Value::Object(map)
}

fn out_json(out: &CallOut) -> Value {
    let mut m = Map::new();
    m.insert("status".into(), out.status.into());
    m.insert("stdout".into(), enc(&out.stdout));
    m.insert("stderr".into(), enc(&out.stderr));
    m.insert("files".into(), files_json(&out.files));
    Value::Object(m)
}

fn expand_capture_arg(arg: &str, seen: &BTreeMap<String, String>) -> Result<String, String> {
    match arg
        .strip_prefix("${CAPTURE:")
        .and_then(|arg| arg.strip_suffix('}'))
    {
        Some(name) => seen
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown capture {name}")),
        None => Ok(arg.to_owned()),
    }
}

fn capture_value<'a>(bytes: &'a [u8], before: &[u8], after: &[u8]) -> Option<&'a [u8]> {
    if before.is_empty() || after.is_empty() {
        return None;
    }
    let mut starts = bytes
        .windows(before.len())
        .enumerate()
        .filter(|(_, window)| *window == before);
    let start = starts.next()?.0 + before.len();
    if starts.next().is_some() {
        return None;
    }
    let rest = &bytes[start..];
    let end = rest
        .windows(after.len())
        .position(|window| window == after)?;
    Some(&rest[..end])
}

fn normalize_call(
    out: &mut CallOut,
    call: &recipe::Call,
    names: &CommitNames,
    roots: &normalize::Roots,
    ctx: &str,
) -> Result<(), String> {
    let (stdout, stderr) = (out.stdout.clone(), out.stderr.clone());
    if call.git_rebase_stderr {
        out.stderr = normalize::git_rebase_stderr(&stderr);
    }
    normalize::normalize(out, &call.normalize, names, roots, ctx).map_err(|error| {
        format!(
            "{error}\nexit code: {}\nstdout: {:?}\nstderr: {:?}",
            out.status,
            String::from_utf8_lossy(&stdout),
            String::from_utf8_lossy(&stderr),
        )
    })
}

fn run_case(
    sand: &Sandbox,
    recipe: &Recipe,
    mode: &Mode,
    stub: &Path,
    ctx: &str,
) -> Result<Vec<Value>, String> {
    stubs::install(&sand.bin, stub, &recipe.stubs)?;
    let git_bin = real_git()?;
    let write_stubs = |names: &CommitNames| {
        stubs::write_cfg(&sand.state.join("stub"), &recipe.stubs, &git_bin, &|s| {
            expand_pins(&sand.expand_text(s), names)
        })
    };
    let mut names = CommitNames::default();
    write_stubs(&names)?;
    let entry = recipe
        .entry
        .as_ref()
        .map(|name| sand.home.join("loop/bin").join(name));
    set_up_mode(sand, mode, entry.as_deref(), stub)?;
    let env = step_env(sand, &recipe.env, None)?;
    run_steps(sand, &recipe.setup, &env, stub, &mut names, ctx)?;
    write_stubs(&names)?;
    let roots = normalize::roots(sand);
    let watch_commits = needs_commits(recipe);
    let mut results = Vec::new();
    let mut captured = BTreeMap::new();
    for (i, call) in recipe.calls.iter().enumerate() {
        let at = format!("{ctx} call {i}");
        let mut env = step_env(sand, &recipe.env, Some(&call.env))?;
        run_steps(sand, &call.setup, &env, stub, &mut names, &at)?;
        write_stubs(&names)?;
        env.retain(|(key, _)| !call.unset_env.iter().any(|name| key == name.as_str()));
        let args = call
            .args
            .iter()
            .map(|arg| expand_capture_arg(arg, &captured))
            .collect::<Result<Vec<String>, _>>()
            .map_err(|e| format!("{at}: {e}"))?;
        let before = sandbox::snapshot(&sand.root, recipe.skip_git_internal)
            .map_err(|e| format!("{at}: {e}"))?;
        let completion = call
            .wait_for_file
            .as_ref()
            .map(|path| sand.place(path))
            .transpose()?;
        if let Some(path) = &completion
            && path.exists()
        {
            return Err(format!("{at}: {} already exists", path.display()));
        }
        let first_day = normalize::days_now();
        let output = exec_call(
            sand,
            mode,
            entry.as_deref(),
            &args,
            &sand.place(&call.cwd)?,
            &env,
            call.stdin.as_deref(),
        )
        .map_err(|e| format!("{at}: {e}"))?;
        if let Some(path) = &completion {
            if !output.status.success() {
                return Err(format!(
                    "{at}: call failed before it could write {}: {}",
                    path.display(),
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while !path.is_file() {
                if std::time::Instant::now() >= deadline {
                    return Err(format!("{at}: {} was not written", path.display()));
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        for (name, cap) in &call.captures {
            let bytes = if cap.stderr {
                &output.stderr
            } else {
                &output.stdout
            };
            let value = capture_value(bytes, &cap.before, &cap.after)
                .ok_or_else(|| format!("{at}: capture {name}: no match"))?;
            let ok = if cap.conflict_key {
                let mut parts = value.split(|b| *b == b':');
                let hex40 = |part: Option<&[u8]>| {
                    part.is_some_and(|part| {
                        part.len() == 40
                            && part
                                .iter()
                                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
                    })
                };
                hex40(parts.next()) && hex40(parts.next()) && parts.next().is_none()
            } else {
                value.len() == 12 && value.iter().all(|b| b.is_ascii_alphanumeric())
            };
            if !ok {
                return Err(format!(
                    "{at}: capture {name}: bad value {:?}",
                    String::from_utf8_lossy(value)
                ));
            }
            if captured
                .insert(name.clone(), String::from_utf8_lossy(value).into_owned())
                .is_some()
            {
                return Err(format!("{at}: capture {name}: duplicate name"));
            }
        }
        let after = sandbox::snapshot(&sand.root, recipe.skip_git_internal)
            .map_err(|e| format!("{at}: {e}"))?;
        let mut out = CallOut {
            status: output
                .status
                .code()
                .ok_or_else(|| format!("{at}: ended by signal"))?
                .into(),
            stdout: output.stdout,
            stderr: output.stderr,
            files: sandbox::delta(&before, &after),
            days: vec![first_day, normalize::days_now()],
        };
        let mut pending: Vec<(&String, &recipe::Pin)> = call.pins.iter().collect();
        while !pending.is_empty() {
            let mut next = Vec::new();
            let before_len = pending.len();
            for (name, pin) in pending {
                let dir = sand.work(&pin.repo);
                let id = match &pin.target {
                    recipe::PinTarget::Rev(rev) => {
                        let expanded = expand_pins(rev, &names);
                        if expanded.contains("${PIN:") {
                            next.push((name, pin));
                            continue;
                        }
                        commits_id(sand, &dir, &expanded)
                    }
                    recipe::PinTarget::Subject(subject) => commit_by_subject(sand, &dir, subject),
                    recipe::PinTarget::FromStdout { before, after } => {
                        let raw = capture_value(&out.stdout, before, after)
                            .ok_or_else(|| format!("{at}: pin {name}: stdout anchor not found"))?;
                        let sha = std::str::from_utf8(raw)
                            .map_err(|_| format!("{at}: pin {name}: commit id is not UTF-8"))?;
                        commits_id(sand, &dir, sha)
                    }
                }
                .map_err(|e| format!("{at}: pin {name}: {e}"))?;
                names.pin(&id, name).map_err(|e| format!("{at}: {e}"))?;
            }
            if next.len() == before_len {
                let (name, _) = next[0];
                return Err(format!("{at}: pin {name}: unresolved pin reference"));
            }
            pending = next;
        }
        if watch_commits {
            scan_commits(sand, recipe, &mut names, i).map_err(|e| format!("{at}: {e}"))?;
        }
        normalize_call(&mut out, call, &names, &roots, &at)?;
        if let Some(bad) = stubs::violations(&sand.state.join("stub"))? {
            return Err(format!("{at}: unexpected tool call:\n{bad}"));
        }
        results.push(out_json(&out));
    }
    Ok(results)
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| format!("{value:?}"))
}

fn compare(actual: &[Value], expected: &[Value], ctx: &str) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err(format!(
            "{ctx}: {} calls, expected {}",
            actual.len(),
            expected.len()
        ));
    }
    for (i, (a, e)) in actual.iter().zip(expected).enumerate() {
        if a != e {
            return Err(format!(
                "{ctx} call {i}:\nactual {}\nexpected {}",
                pretty(a),
                pretty(e)
            ));
        }
    }
    Ok(())
}

fn verify_release_script(script: &Path) -> Result<(), String> {
    let out = Command::new(real_git()?)
        .arg("hash-object")
        .arg("--no-filters")
        .arg("--")
        .arg(script)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .map_err(|e| format!("hash-object: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "hash-object failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let hash = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if hash != RELEASE_SCRIPT_BLOB {
        return Err(format!(
            "script is not the v1.5.0 loop blob {RELEASE_SCRIPT_BLOB}: {hash}"
        ));
    }
    Ok(())
}

fn extract_release(sand: &Sandbox, repo: &Path) -> Result<PathBuf, String> {
    let tar = sand.store.join("loop.tar");
    harness_git(
        &[
            "archive",
            "--format=tar",
            &format!("--output={}", tar.display()),
            "v1.5.0",
            "loop",
        ],
        repo,
    )?;
    let src = &sand.home;
    let out = Command::new(real_tar()?)
        .arg("-xf")
        .arg(&tar)
        .arg("-C")
        .arg(src)
        .output()
        .map_err(|e| format!("tar: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "tar failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(src.join("loop/bin/loop"))
}

fn release_script(sand: &Sandbox, repo: &Path) -> Result<PathBuf, String> {
    let script = extract_release(sand, repo)?;
    verify_release_script(&script)?;
    Ok(script)
}

fn record_case(
    dir: &Path,
    recipe: &Recipe,
    stub: &Path,
    ctx: &str,
    release_repo: &Path,
) -> Result<(), String> {
    let sand = Sandbox::new("rec")?;
    let script = release_script(&sand, release_repo)?;
    let results = run_case(&sand, recipe, &Mode::Shell(script), stub, ctx)?;
    let text = format!("{}\n", pretty(&Value::Array(results)));
    fs::write(dir.join("expected.json"), text).map_err(|e| format!("{ctx}: expected.json: {e}"))
}

fn modes(recipe: &Recipe) -> Result<Vec<Mode>, String> {
    if recipe.unix_only && !cfg!(unix) {
        return Ok(Vec::new());
    }
    if recipe.linux_only && !cfg!(target_os = "linux") {
        return Ok(Vec::new());
    }
    if recipe.windows_only && !cfg!(windows) {
        return Ok(Vec::new());
    }
    let shell_required = recipe.source == Source::Recorded
        && cfg!(unix)
        && !(cfg!(target_os = "macos") && recipe.skip_shell_macos);
    let mut out = Vec::new();
    match recipe.source {
        Source::Written => out.push(Mode::Rust(rust_loop()?.to_string())),
        Source::Recorded => {
            if shell_required {
                out.push(Mode::Shell(manifest().join("loop/bin/loop")));
            }
            if recipe.ported {
                let exe = rust_loop()?.to_string();
                if cfg!(unix) {
                    out.push(Mode::Handoff(manifest().join("loop/bin/loop"), exe));
                } else {
                    out.push(Mode::Rust(exe));
                }
            }
        }
    }
    if shell_required && !out.iter().any(|mode| matches!(mode, Mode::Shell(_))) {
        return Err("recorded case needs shell replay".into());
    }
    if out.is_empty() && (recipe.source == Source::Written || recipe.ported) {
        return Err("case has no replay mode".into());
    }
    Ok(out)
}

fn replay_case(dir: &Path, recipe: &Recipe, stub: &Path, ctx: &str) -> Result<(), String> {
    let text = fs::read_to_string(dir.join("expected.json"))
        .map_err(|_| format!("{ctx}: expected.json missing (record first)"))?;
    let text = match recipe.source {
        Source::Recorded => text,
        Source::Written => text.replace("${BUILD_VERSION}", env!("CARGO_PKG_VERSION")),
    };
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("{ctx}: expected.json: {e}"))?;
    let expected = value
        .as_array()
        .ok_or_else(|| format!("{ctx}: expected.json: must be an array"))?
        .clone();
    for mode in modes(recipe)? {
        let at = format!("{ctx} [{}]", mode.name());
        let sand = Sandbox::new("run")?;
        let actual = run_case(&sand, recipe, &mode, stub, &at)?;
        compare(&actual, &expected, &at)?;
    }
    Ok(())
}

fn run_recipe(
    dir: &Path,
    recipe: &Recipe,
    stub: &Path,
    ctx: &str,
    record: bool,
) -> Result<(), String> {
    if record {
        match recipe.source {
            Source::Recorded => record_case(dir, recipe, stub, ctx, manifest()),
            Source::Written => Ok(()),
        }
    } else {
        replay_case(dir, recipe, stub, ctx)
    }
}

fn discover(base: &Path) -> Result<Vec<PathBuf>, String> {
    let mut cases = Vec::new();
    let commands = fs::read_dir(base)
        .map_err(|e| format!("{}: {e}", base.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", base.display()))?;
    for command in commands {
        let command = command.path();
        if !command.is_dir() {
            continue;
        }
        for case in fs::read_dir(&command)
            .map_err(|e| format!("{}: {e}", command.display()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("{}: {e}", command.display()))?
        {
            let case = case.path();
            if !case.is_dir() {
                continue;
            }
            if !case.join("recipe.json").is_file() {
                return Err(format!("{}: no recipe.json", case.display()));
            }
            cases.push(
                case.strip_prefix(base)
                    .map_err(|_| "case path".to_string())?
                    .to_path_buf(),
            );
        }
    }
    cases.sort();
    if cases.is_empty() {
        return Err(format!("{}: no golden cases found", base.display()));
    }
    Ok(cases)
}

#[test]
fn loop_goldens() {
    let base = manifest().join("tests/golden/loop");
    let cases = discover(&base).unwrap_or_else(|e| panic!("{e}"));
    let flag = match std::env::var("BLT_LOOP_GOLDEN") {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(std::env::VarError::NotUnicode(_)) => panic!("BLT_LOOP_GOLDEN is not UTF-8"),
    };
    let record = record_requested(flag.as_deref(), cfg!(target_os = "linux"))
        .unwrap_or_else(|e| panic!("{e}"));
    let stub_dir = sandbox::Temp::new("stub-bin").unwrap_or_else(|e| panic!("{e}"));
    let stub = stubs::build(stub_dir.path()).unwrap_or_else(|e| panic!("{e}"));
    let record_prefix = if record {
        std::env::var("BLT_LOOP_GOLDEN_RECORD_PREFIX").ok()
    } else {
        None
    };
    let mut matched = false;
    let mut failed = Vec::new();
    for case in &cases {
        let dir = base.join(case);
        let name = case.to_string_lossy().replace('\\', "/");
        if record_prefix
            .as_ref()
            .is_some_and(|prefix| !name.starts_with(prefix))
        {
            continue;
        }
        matched = true;
        let result = (|| {
            let recipe = recipe::load(&dir.join("recipe.json"))?;
            run_recipe(&dir, &recipe, &stub, &name, record)
        })();
        if let Err(e) = result {
            failed.push(format!("{name}: {e}"));
        }
    }
    assert!(matched, "no golden case matches the record prefix");
    if !failed.is_empty() {
        panic!("golden cases failed:\n{}", failed.join("\n"));
    }
}

#[test]
fn normalization_failure_shows_call_output() {
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded",
        "calls": [{
            "args": ["close", "B1", "--rebase"],
            "git_rebase_stderr": true,
            "normalize": [{"target": "stdout", "before": "HEAD ", "after": "\n", "kind": "commit"}]
        }]
    }))
    .unwrap();
    let sand = Sandbox::new("normalize-output").unwrap();
    let raw_stderr = b"Rebasing (1/1)\rblt-loop: test refusal\n";
    let mut out = CallOut {
        status: 2,
        stdout: b"no commit here\n".to_vec(),
        stderr: raw_stderr.to_vec(),
        files: BTreeMap::new(),
        days: Vec::new(),
    };
    let err = normalize_call(
        &mut out,
        &recipe.calls[0],
        &CommitNames::default(),
        &normalize::roots(&sand),
        "close/branch [rust] call 0",
    )
    .unwrap_err();
    assert_eq!(
        err,
        "close/branch [rust] call 0 normalize[0]: rule commit anchor not found\n\
         exit code: 2\nstdout: \"no commit here\\n\"\n\
         stderr: \"Rebasing (1/1)\\rblt-loop: test refusal\\n\""
    );
}

#[test]
fn git_rebase_stderr_keeps_loop_output_and_commit_names() {
    let stderr = b"Rebasing (1/1)\rAuto-merging code.txt\n\
                   hint: Disable this message with \"git config set advice.mergeConflict false\"\n\
                   Could not apply abcdef1... # Add code\n\
                   blt-loop: conflict.\nNext: check # result\n";
    assert_eq!(
        normalize::git_rebase_stderr(stderr),
        b"Auto-merging code.txt\nCould not apply abcdef1... Add code\n\
          blt-loop: conflict.\nNext: check # result\n"
    );
    for stderr in [
        b"Rebasing (1/1)\r\r     \rSuccessfully rebased\n".as_slice(),
        b"Rebasing (1/1)\r\r\x1b[KSuccessfully rebased\n",
        b"Rebasing (1/1)\rSuccessfully rebased\n",
    ] {
        assert_eq!(
            normalize::git_rebase_stderr(stderr),
            b"Successfully rebased\n"
        );
    }
}

#[test]
fn record_flag() {
    assert_eq!(record_requested(None, true), Ok(false));
    assert_eq!(record_requested(Some("record"), true), Ok(true));
    assert!(record_requested(Some("record"), false).is_err());
    assert!(record_requested(Some("replay"), true).is_err());
    assert!(record_requested(Some(""), true).is_err());
}

#[test]
fn capture_value_bounds() {
    let bytes = b"Save the pass: close B1 --gates-passed abcdefghijkl\n";
    assert_eq!(
        capture_value(bytes, b" --gates-passed ", b"\n"),
        Some(&b"abcdefghijkl"[..])
    );
    assert_eq!(capture_value(bytes, b" --check-base ", b"\n"), None);
    assert_eq!(capture_value(bytes, b" --gates-passed ", b"!"), None);
    assert_eq!(capture_value(bytes, b"", b"\n"), None);
    assert_eq!(capture_value(bytes, b" --gates-passed ", b""), None);
    let two = b"--gates-passed abcdefghijkl\n--gates-passed mnopqrstuvwx\n";
    assert_eq!(capture_value(two, b" --gates-passed ", b"\n"), None);
    let prefix = b"--gates-passed abcdefghijkl";
    assert_eq!(capture_value(prefix, b" --gates-passed ", b"\n"), None);
}

#[test]
fn expand_capture_arg_whole_arg() {
    let mut seen = BTreeMap::new();
    seen.insert("g1".to_string(), "abcdefghijkl".to_string());
    assert_eq!(
        expand_capture_arg("${CAPTURE:g1}", &seen).unwrap(),
        "abcdefghijkl"
    );
    assert_eq!(expand_capture_arg("plain", &seen).unwrap(), "plain");
    assert!(expand_capture_arg("${CAPTURE:nope}", &seen).is_err());
    assert_eq!(
        expand_capture_arg("x${CAPTURE:g1}", &seen).unwrap(),
        "x${CAPTURE:g1}"
    );
    assert_eq!(
        expand_capture_arg("${CAPTURE:g1", &seen).unwrap(),
        "${CAPTURE:g1"
    );
    assert!(expand_capture_arg("${CAPTURE:}", &seen).is_err());
}

#[test]
fn captures_parse_rejects_bad_shapes() {
    let base = serde_json::json!({"source": "written", "calls": [{"args": ["flow"]}]});
    let mut bad = base.clone();
    bad["calls"][0]["captures"] = serde_json::json!({
        "c": {"target": "file", "before": "a", "after": "b", "kind": "temp"}
    });
    assert!(recipe::parse(&bad).is_err());
    let mut bad = base.clone();
    bad["calls"][0]["captures"] = serde_json::json!({
        "c": {"target": "stdout", "before": "", "after": "b", "kind": "temp"}
    });
    assert!(recipe::parse(&bad).is_err());
    let mut bad = base.clone();
    bad["calls"][0]["captures"] = serde_json::json!({
        "c": {"target": "stderr", "before": "a", "after": "b", "kind": "commit"}
    });
    assert!(recipe::parse(&bad).is_err());
    let mut bad = base.clone();
    bad["calls"][0]["captures"] = serde_json::json!({
        "c": {"target": "stdout", "before": "a", "after": "b"}
    });
    assert!(recipe::parse(&bad).is_err());
    let mut bad = serde_json::json!({
        "source": "written",
        "calls": [
            {"args": ["flow"], "captures": {"c": {"target": "stdout", "before": "a", "after": "b", "kind": "temp"}}},
            {"args": ["flow"], "captures": {"c": {"target": "stdout", "before": "a", "after": "b", "kind": "temp"}}}
        ]
    });
    assert!(recipe::parse(&bad).is_err());
    bad = serde_json::json!({
        "source": "written",
        "calls": [{"args": ["flow"], "captures": {"c": {"target": "stdout", "before": "a", "after": "b", "kind": "conflict_key"}}}]
    });
    assert!(recipe::parse(&bad).is_ok());
}

#[cfg(target_os = "linux")]
#[test]
fn version_warning_records_and_replays() {
    let temp = sandbox::Temp::new("warning").unwrap();
    let dir = temp.path();
    let stub = stubs::build(dir).unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded",
        "stubs": {"blt": [{"args": ["--version"], "stdout": "blt 1.5.1\n"}]},
        "calls": [{"args": ["flow"]}]
    }))
    .unwrap();
    let expected = dir.join("expected.json");
    run_recipe(dir, &recipe, &stub, "warning", true).unwrap();
    let first = fs::read(&expected).unwrap();
    let golden: Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(golden[0]["status"], 0);
    assert_eq!(
        golden[0]["stderr"],
        "blt-loop: the skill is 1.5.0, blt is 1.5.1; install the skill again: ~/loop/install.sh\n"
    );
    run_recipe(dir, &recipe, &stub, "warning", true).unwrap();
    assert_eq!(fs::read(&expected).unwrap(), first);
    run_recipe(dir, &recipe, &stub, "warning", false).unwrap();
}

#[cfg(unix)]
#[test]
fn rust_version_warning_quotes_reinstall_commands() {
    use std::os::unix::fs::PermissionsExt;

    let temp = sandbox::Temp::new("native-reinstall").unwrap();
    let stub = stubs::build(temp.path()).unwrap();
    let sand = Sandbox::new("native-reinstall").unwrap();
    let skill = sand.home.join("my skills/blt-loop");
    let entry = skill.join("bin/loop");
    let mode = Mode::Rust(rust_loop().unwrap().to_string());
    set_up_mode(&sand, &mode, Some(&entry), &stub).unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded",
        "stubs": {"blt": vec![serde_json::json!({"args": ["--version"], "stdout": "blt 999999.0.0\n"}); 4]},
        "calls": [{"args": ["--help"]}]
    }))
    .unwrap();
    stubs::install(&sand.bin, &stub, &recipe.stubs).unwrap();
    stubs::write_cfg(
        &sand.state.join("stub"),
        &recipe.stubs,
        &real_git().unwrap(),
        &|s| sand.expand_text(s),
    )
    .unwrap();
    let env = step_env(&sand, &recipe.env, None).unwrap();
    let check = |command: &str| {
        let out = exec_call(
            &sand,
            &mode,
            Some(&entry),
            &recipe.calls[0].args,
            &sand.work,
            &env,
            None,
        )
        .unwrap();
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stderr, format!("blt-loop: the skill is {}, blt is 999999.0.0; install the skill again: {command}\n", env!("CARGO_PKG_VERSION")).as_bytes());
    };

    let installer = skill.join("install.sh");
    fs::write(&installer, "").unwrap();
    fs::set_permissions(&installer, fs::Permissions::from_mode(0o750)).unwrap();
    check("~/'my skills/blt-loop/install.sh'");
    fs::set_permissions(&installer, fs::Permissions::from_mode(0o644)).unwrap();
    check("sh ~/'my skills/blt-loop/install.sh'");
    fs::set_permissions(&installer, fs::Permissions::from_mode(0o650)).unwrap();
    let executable = Command::new("/bin/sh")
        .args(["-c", "test -x \"$1\"", "sh"])
        .arg(&installer)
        .status()
        .unwrap();
    check(match executable.code() {
        Some(0) => "~/'my skills/blt-loop/install.sh'",
        Some(1) => "sh ~/'my skills/blt-loop/install.sh'",
        _ => panic!("test -x failed: {executable}"),
    });

    let outside = sand.work.join("O'Brien install.sh");
    fs::write(&outside, "").unwrap();
    fs::set_permissions(&outside, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(skill.join("SOURCE"), format!("{}\n", outside.display())).unwrap();
    let work = sand.work.display().to_string().replace('\'', "'\\''");
    check(&format!("'{work}/O'\\''Brien install.sh'"));
}

#[cfg(unix)]
#[test]
fn rust_version_warning_skips_failed_and_internal_checks() {
    let temp = sandbox::Temp::new("native-version-silent").unwrap();
    let stub = stubs::build(temp.path()).unwrap();
    let sand = Sandbox::new("native-version-silent").unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded",
        "stubs": {"blt": [
            {"args": ["--version"], "stdout": "blt 999999.0.0\n", "status": 1},
            {"args": ["--version"], "stdout": "blt 999999.0.0\n"}
        ]},
        "calls": [{"args": []}, {"args": [], "env": {"BLT_LOOP_INTERNAL": "1"}}]
    }))
    .unwrap();
    let mode = Mode::Rust(rust_loop().unwrap().to_string());
    let actual = run_case(&sand, &recipe, &mode, &stub, "native-version-silent").unwrap();
    let usage: Vec<Value> =
        serde_json::from_str(include_str!("golden/loop/usage/no-args/expected.json")).unwrap();
    assert_eq!(actual, [usage[0].clone(), usage[0].clone()]);
    let state = sand.state.join("stub");
    assert!(state.join("used-blt-0").is_file());
    assert!(!state.join("used-blt-1").exists());
}

#[cfg(unix)]
#[test]
fn rust_renamed_command_prints_real_path_when_called_through_link() {
    let sand = Sandbox::new("native-link").unwrap();
    let stub = stubs::build(&sand.store).unwrap();
    let entry = sand.home.join("my skills/blt-loop/bin/loop");
    let link = sand.bin.join("blt-loop");
    let mode = Mode::Rust(rust_loop().unwrap().to_string());
    set_up_mode(&sand, &mode, Some(&entry), &stub).unwrap();
    std::os::unix::fs::symlink(&entry, &link).unwrap();
    let env = step_env(
        &sand,
        &BTreeMap::from([("BLT_LOOP_INTERNAL".into(), "1".into())]),
        None,
    )
    .unwrap();
    let out = exec_call(
        &sand,
        &mode,
        Some(&link),
        &["nav".into(), "open".into(), "a b".into()],
        &sand.work,
        &env,
        None,
    )
    .unwrap();
    let home = sand.home.display().to_string().replace('\'', "'\\''");
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(out.stderr, format!("blt-loop: the old name \"nav\" is no longer used.\nNext: env -u BLT_DIR '{home}/my skills/blt-loop/bin/loop' navigate open 'a b'\n").as_bytes());
}

#[cfg(unix)]
#[test]
fn handoff_execs_ported_but_not_unported_commands() {
    let temp = sandbox::Temp::new("handoff-dispatch").unwrap();
    let stub = stubs::build(temp.path()).unwrap();
    let sand = Sandbox::new("handoff-dispatch").unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded",
        "stubs": {
            "blt": [
                {"args": ["--version"], "stdout": "blt 1.5.1\n"},
                {"args": ["--version"], "stdout": "blt 1.5.0\n"},
                {"args": ["--version"], "stdout": "blt 1.5.0\n"},
                {"args": ["--version"], "stdout": "blt 1.5.0\n"},
                {"args": ["--version"], "stdout": "blt 1.5.0\n"},
                {"args": ["--version"], "stdout": "blt 1.5.0\n"},
                {"args": ["--version"], "stdout": "blt 1.5.0\n"}
            ],
            "claude": [
                {"args": ["help", "a b"], "stdout": "handed off\n", "status": 37},
                {"args": ["status"], "stdout": "handed off\n", "status": 37},
                {"args": ["report", "B9"], "stdout": "handed off\n", "status": 37},
                {"args": ["navigate", "bogus"], "stdout": "handed off\n", "status": 37},
                {"args": ["config", "--show"], "stdout": "handed off\n", "status": 37},
                {"args": ["invoke", "x"], "stdout": "handed off\n", "status": 37},
                {"args": ["session", "bogus"], "stdout": "handed off\n", "status": 37}
            ]
        },
        "calls": [
            {"args": ["help", "a b"]},
            {"args": ["status"]},
            {"args": ["report", "B9"]},
            {"args": ["navigate", "bogus"]},
            {"args": ["config", "--show"]},
            {"args": ["invoke", "x"]},
            {"args": ["session", "bogus"]}
        ]
    }))
    .unwrap();
    let mode = Mode::Handoff(
        manifest().join("loop/bin/loop"),
        sand.bin.join("claude").to_str().unwrap().to_string(),
    );
    let actual = run_case(&sand, &recipe, &mode, &stub, "handoff-dispatch").unwrap();
    assert_eq!(
        actual,
        [
            serde_json::json!({"status": 37, "stdout": "handed off\n", "stderr": "blt-loop: the skill is 1.5.0, blt is 1.5.1; install the skill again: ~/loop/install.sh\n", "files": {}}),
            serde_json::json!({"status": 37, "stdout": "handed off\n", "stderr": "", "files": {}}),
            serde_json::json!({"status": 37, "stdout": "handed off\n", "stderr": "", "files": {}}),
            serde_json::json!({"status": 37, "stdout": "handed off\n", "stderr": "", "files": {}}),
            serde_json::json!({"status": 37, "stdout": "handed off\n", "stderr": "", "files": {}}),
            serde_json::json!({"status": 37, "stdout": "handed off\n", "stderr": "", "files": {}}),
            serde_json::json!({"status": 37, "stdout": "handed off\n", "stderr": "", "files": {}}),
        ]
    );
}

#[cfg(unix)]
#[test]
fn handoff_routes_contract_review_and_archive_forms() {
    let temp = sandbox::Temp::new("contract-route").unwrap();
    let stub = stubs::build(temp.path()).unwrap();
    let sand = Sandbox::new("contract-route").unwrap();
    let show = |id: &str, state: &str, number: u8| {
        let key = format!("100000000{number}a");
        let info = serde_json::json!({
            "id": id, "key": key, "status": state,
            "docs_dir": format!(".blt/docs/{key}/"), "notes": "",
            "history": if state == "review" { "- 2026-01-01 00:00:00 UTC submitted for review\n" } else { "" }
        });
        serde_json::json!({"args": ["show", id, "--json"], "stdout": format!("{info}\n")})
    };
    let handoff =
        |args: &[&str]| serde_json::json!({"args": args, "status": 37, "stdout": "handed off\n"});
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded",
        "env": {"BLT_LOOP_INTERNAL": "1"},
        "setup": [{"mkdir": "work/.blt"}, {"mkdir": "work/sub"}],
        "stubs": {
            "blt": [show("B1", "open", 1), show("B2", "review", 2),
                    show("B3", "closed", 3), show("B3", "closed", 3), show("B3", "closed", 3)],
            "claude": [handoff(&["design", "B1"]), handoff(&["arch", "B1"]), handoff(&["audit", "B1"]),
                       handoff(&["audit", "B2"]), handoff(&["audit", "B3"]), handoff(&["audit", "B3", "B3"]),
                       handoff(&["audit", "B1", "--extra", "1"]),
                       handoff(&["audit", "B2", "--extra"]), handoff(&["dev"]), handoff(&["dev", "B2"]),
                       handoff(&["audit"]), handoff(&["close", "B3"]), handoff(&["close", "B3", "B3"]),
                       handoff(&["archive", "B3"]), handoff(&["archive", "--finish", "B3"]),
                       handoff(&["session", "bogus"])]
        },
        "calls": [
            {"args": ["design", "B1"], "cwd": "work/sub"},
            {"args": ["arch", "B1"], "cwd": "work/sub"},
            {"args": ["audit", "B1"], "cwd": "work/sub"},
            {"args": ["audit", "B2"], "cwd": "work/sub"},
            {"args": ["audit", "B3"], "cwd": "work/sub"},
            {"args": ["audit", "B3", "B3"], "cwd": "work/sub"},
            {"args": ["audit", "B1", "--extra", "1"], "cwd": "work/sub"},
            {"args": ["audit", "B2", "--extra"], "cwd": "work/sub"},
            {"args": ["dev"], "cwd": "work/sub"},
            {"args": ["dev", "B2"], "cwd": "work/sub"},
            {"args": ["audit"], "cwd": "work/sub"},
            {"args": ["close", "B3"], "cwd": "work/sub"},
            {"args": ["close", "B3", "B3"], "cwd": "work/sub"},
            {"args": ["archive", "B3"], "cwd": "work/sub"},
            {"args": ["archive", "--finish", "B3"], "cwd": "work/sub"},
            {"args": ["session", "bogus"], "cwd": "work/sub"}
        ]
    })).unwrap();
    let mode = Mode::Handoff(
        manifest().join("loop/bin/loop"),
        "../../../bin/claude".into(),
    );
    let actual = run_case(&sand, &recipe, &mode, &stub, "contract-route").unwrap();
    for out in &actual {
        assert_eq!(out["status"], 37);
        assert_eq!(out["stdout"], "handed off\n");
    }
}

#[cfg(unix)]
#[test]
fn invoke_needs_no_tools_and_config_needs_only_blt_and_git() {
    let sand = Sandbox::new("native-tool-paths").unwrap();
    let stub = stubs::build(&sand.store).unwrap();
    let mode = Mode::Rust(rust_loop().unwrap().to_string());
    set_up_mode(&sand, &mode, None, &stub).unwrap();
    let entry = rust_entry(&sand);
    fs::create_dir_all(sand.root.join("xdg/config/blt")).unwrap();
    fs::write(
        sand.root.join("xdg/config/blt/loop.json"),
        "{\"invoke\": \"here\"}\n",
    )
    .unwrap();
    let bare = sand.tmp.join("bare");
    fs::create_dir(&bare).unwrap();
    let out = Command::new(&entry)
        .arg("invoke")
        .current_dir(&sand.work)
        .env_clear()
        .envs(sand.env(bare.as_os_str()))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        out.stdout.starts_with(b"Invoke: here (loop file "),
        "{out:?}"
    );

    let tools = sand.tmp.join("tools");
    fs::create_dir(&tools).unwrap();
    std::os::unix::fs::symlink(real_blt(), tools.join("blt")).unwrap();
    std::os::unix::fs::symlink(real_git().unwrap(), tools.join("git")).unwrap();
    fs::create_dir(sand.work.join(".blt")).unwrap();
    let out = Command::new(&entry)
        .args(["config", "--show"])
        .current_dir(&sand.work)
        .env_clear()
        .envs(sand.env(tools.as_os_str()))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let shown = String::from_utf8_lossy(&out.stdout);
    assert!(shown.contains("Loop file: "), "{out:?}");
    assert!(shown.contains("Problems: none"), "{out:?}");
}

#[cfg(windows)]
#[test]
fn invoke_prefers_appdata_over_xdg_config_home() {
    let sand = Sandbox::new("invoke-appdata").unwrap();
    let stub = stubs::build(&sand.store).unwrap();
    let mode = Mode::Rust(rust_loop().unwrap().to_string());
    set_up_mode(&sand, &mode, None, &stub).unwrap();
    let entry = rust_entry(&sand);
    let appdata = sand.home.join("AppData/Roaming/blt");
    fs::create_dir_all(&appdata).unwrap();
    fs::write(appdata.join("loop.json"), "{\"invoke\": \"here\"}\n").unwrap();
    fs::create_dir_all(sand.root.join("xdg/config/blt")).unwrap();
    fs::write(
        sand.root.join("xdg/config/blt/loop.json"),
        "{\"invoke\": \"off\"}\n",
    )
    .unwrap();
    let run = |appdata: &OsStr| {
        Command::new(&entry)
            .arg("invoke")
            .current_dir(&sand.work)
            .env_clear()
            .envs(sand.env(sand.bin.as_os_str()))
            .env("APPDATA", appdata)
            .output()
            .unwrap()
    };
    let out = run(sand.home.join("AppData/Roaming").as_os_str());
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        out.stdout.starts_with(b"Invoke: here (loop file "),
        "{out:?}"
    );
    let out = run(OsStr::new(""));
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        out.stdout.starts_with(b"Invoke: off (loop file "),
        "{out:?}"
    );
}

#[cfg(unix)]
#[test]
fn handoff_execs_the_checked_file_for_a_bare_name() {
    let sand = Sandbox::new("handoff-bare-name").unwrap();
    let stub = stubs::build(&sand.store).unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded",
        "stubs": {"claude": vec![serde_json::json!({"args": ["help", "a b"], "stdout": "handed off\n", "status": 37}); 2]},
        "calls": [{"args": ["help", "a b"]}]
    }))
    .unwrap();
    stubs::write_cfg(
        &sand.state.join("stub"),
        &recipe.stubs,
        &real_git().unwrap(),
        &|s| sand.expand_text(s),
    )
    .unwrap();
    std::os::unix::fs::symlink(stub, sand.work.join("claude")).unwrap();
    std::os::unix::fs::symlink(real_blt(), sand.bin.join("claude")).unwrap();
    for path in [sand.root.join("absent"), sand.bin.clone()] {
        let out = Command::new(manifest().join("loop/bin/loop"))
            .args(&recipe.calls[0].args)
            .current_dir(&sand.work)
            .env_clear()
            .envs(sand.env(path.as_os_str()))
            .env("BLT_LOOP_RUST", "claude")
            .env("BLT_LOOP_INTERNAL", "1")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(37), "{out:?}");
        assert_eq!(out.stdout, b"handed off\n");
        assert!(out.stderr.is_empty(), "{out:?}");
    }
}

#[cfg(unix)]
#[test]
fn fingerprint_uses_the_default_path_only_when_unset() {
    let sand = Sandbox::new("fingerprint-default-path").unwrap();
    let env = step_env(&sand, &BTreeMap::new(), None).unwrap();
    git_at(&sand.work, &env, &["init", "-q", "--object-format=sha1"]);
    let run = |entry: &Path, missing: bool| {
        let mut cmd = Command::new(entry);
        cmd.arg("fingerprint")
            .current_dir(&sand.work)
            .env_clear()
            .envs(env.iter().cloned())
            .env("BLT_LOOP_INTERNAL", "1");
        if missing {
            cmd.env("PATH", sand.root.join("absent"));
        } else {
            cmd.env_remove("PATH");
        }
        cmd.output().unwrap()
    };
    for missing in [false, true] {
        let shell = run(&manifest().join("loop/bin/loop"), missing);
        let native = run(Path::new(rust_loop().unwrap()), missing);
        if missing || !shell.status.success() {
            assert_eq!(shell.status.code(), Some(2), "{shell:?}");
            assert_eq!(
                shell.stderr,
                b"blt-loop: git is required but not installed\n"
            );
            assert!(shell.stdout.is_empty(), "{shell:?}");
        } else {
            assert_eq!(
                shell.stdout,
                b"HEAD none diff e69de29bb2d1 untracked e69de29bb2d1\n"
            );
            assert!(shell.stderr.is_empty(), "{shell:?}");
        }
        assert_eq!(native.status, shell.status, "{native:?}");
        assert_eq!(native.stdout, shell.stdout);
        assert_eq!(native.stderr, shell.stderr);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn recorder_refuses_changed_release_script() {
    let sand = Sandbox::new("wrong-release").unwrap();
    let repo = &sand.work;
    let env = step_env(&sand, &BTreeMap::new(), None).unwrap();
    git_at(repo, &env, &["init", "-q", "-b", "main"]);
    fs::create_dir_all(repo.join("loop/bin")).unwrap();
    fs::write(repo.join("loop/bin/loop"), b"#!/bin/sh\nexit 0\n").unwrap();
    git_at(repo, &env, &["add", "loop/bin/loop"]);
    commit(repo, &env, "Add a different loop script");
    git_at(repo, &env, &["tag", "v1.5.0"]);
    let dir = &sand.store;
    let stub = stubs::build(dir).unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded", "calls": [{"args": []}]
    }))
    .unwrap();
    let err = record_case(dir, &recipe, &stub, "wrong-release", repo).unwrap_err();
    assert!(
        err.starts_with("script is not the v1.5.0 loop blob"),
        "{err}"
    );
    assert!(!dir.join("expected.json").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn recorder_keeps_written_expected() {
    let temp = sandbox::Temp::new("written").unwrap();
    let dir = temp.path();
    let stub = stubs::build(dir).unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "written", "calls": [{"args": []}]
    }))
    .unwrap();
    let expected = dir.join("expected.json");
    let original = b"[]\n";
    fs::write(&expected, original).unwrap();
    run_recipe(dir, &recipe, &stub, "written", true).unwrap();
    assert_eq!(fs::read(&expected).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn recorded_case_runs_against_shell() {
    let temp = sandbox::Temp::new("shell-replay").unwrap();
    let dir = temp.path();
    let stub = stubs::build(dir).unwrap();
    let recipe =
        recipe::load(&manifest().join("tests/golden/loop/usage/no-args/recipe.json")).unwrap();
    fs::write(dir.join("expected.json"), b"[]\n").unwrap();
    let err = replay_case(dir, &recipe, &stub, "shell-replay").unwrap_err();
    assert_eq!(err, "shell-replay [shell]: 1 calls, expected 0");
}

#[cfg(unix)]
#[test]
fn unexpected_tool_call_fails_case() {
    let sand = Sandbox::new("unexpected").unwrap();
    let stub = stubs::build(&sand.store).unwrap();
    let recipe = recipe::parse(&serde_json::json!({
        "source": "recorded", "stubs": {"blt": []}, "calls": [{"args": []}]
    }))
    .unwrap();
    let err = run_case(
        &sand,
        &recipe,
        &Mode::Shell(manifest().join("loop/bin/loop")),
        &stub,
        "unexpected",
    )
    .unwrap_err();
    assert_eq!(
        err,
        "unexpected call 0: unexpected tool call:\nbad blt 2d2d76657273696f6e\n"
    );
}

#[test]
fn snapshot_reports_what_changed() {
    let sand = Sandbox::new("snap").unwrap();
    fs::write(sand.work.join("before"), "old\n").unwrap();
    let first = sandbox::snapshot(&sand.root, false).unwrap();
    let same = sandbox::snapshot(&sand.root, false).unwrap();
    assert!(sandbox::delta(&first, &same).is_empty());
    fs::write(sand.work.join("before"), "changed\n").unwrap();
    fs::write(sand.work.join("added"), "new\n").unwrap();
    fs::create_dir_all(sand.work.join("dir/deep")).unwrap();
    let second = sandbox::snapshot(&sand.root, false).unwrap();
    assert_eq!(
        sandbox::delta(&first, &second),
        BTreeMap::from([
            (
                "work/added".to_string(),
                Some(Entry::File(b"new\n".to_vec()))
            ),
            (
                "work/before".to_string(),
                Some(Entry::File(b"changed\n".to_vec()))
            ),
            ("work/dir".to_string(), Some(Entry::Dir)),
            ("work/dir/deep".to_string(), Some(Entry::Dir)),
        ])
    );
    fs::remove_file(sand.work.join("added")).unwrap();
    fs::remove_file(sand.work.join("before")).unwrap();
    let third = sandbox::snapshot(&sand.root, false).unwrap();
    let delta = sandbox::delta(&second, &third);
    assert_eq!(delta.get("work/added"), Some(&None));
    assert_eq!(delta.get("work/before"), Some(&None));
    let lock = sand.tmp.join("blt-loop-navigator-123");
    fs::create_dir(&lock).unwrap();
    fs::write(sand.tmp.join("other"), b"x").unwrap();
    let snap = sandbox::snapshot(&sand.root, false).unwrap();
    assert!(snap.contains_key("tmp/blt-loop-navigator-123"));
    assert!(snap.contains_key("tmp/other"));
    fs::write(lock.join("active"), b"[]").unwrap();
    let snap = sandbox::snapshot(&sand.root, false).unwrap();
    assert!(snap.contains_key("tmp/blt-loop-navigator-123"));
    assert!(snap.contains_key("tmp/blt-loop-navigator-123/active"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("missing-target", sand.work.join("link")).unwrap();
        let snap = sandbox::snapshot(&sand.root, false).unwrap();
        assert_eq!(
            snap.get("work/link"),
            Some(&Entry::Link(b"missing-target".to_vec()))
        );
        let fifo = sand.work.join("pipe");
        assert!(
            Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        let err = sandbox::snapshot(&sand.root, false).unwrap_err();
        assert!(err.contains("unsupported file type"), "{err}");
    }
}

#[test]
fn snapshot_skips_git_internal_but_keeps_close_state() {
    let sand = Sandbox::new("snap-git").unwrap();
    fs::create_dir_all(sand.work.join(".git/worktrees/code")).unwrap();
    fs::create_dir_all(sand.work.join(".git/refs/heads")).unwrap();
    fs::write(sand.work.join(".git/loop-close-conflict-test"), b"old\n").unwrap();
    fs::write(
        sand.work.join(".git/worktrees/code/loop-close-gates-test"),
        b"old\n",
    )
    .unwrap();
    let first = sandbox::snapshot(&sand.root, true).unwrap();
    fs::write(sand.work.join(".git/loop-close-conflict-test"), b"new\n").unwrap();
    fs::write(
        sand.work.join(".git/worktrees/code/loop-close-gates-test"),
        b"new\n",
    )
    .unwrap();
    fs::write(sand.work.join(".git/refs/heads/main"), b"tip\n").unwrap();
    fs::create_dir(sand.work.join(".git/logs")).unwrap();
    fs::create_dir(sand.work.join(".git/worktrees/code/refs")).unwrap();
    fs::write(sand.work.join(".git/ORIG_HEAD"), b"ignored\n").unwrap();
    fs::write(sand.work.join(".git/worktrees/code/index"), b"ignored\n").unwrap();
    let files = sand.work.join(".git/loop-close-files.test");
    fs::create_dir(&files).unwrap();
    fs::write(files.join("state"), b"root\n").unwrap();
    let report = sand.work.join(".git/worktrees/code/loop-close-report.test");
    fs::create_dir_all(report.join("parts")).unwrap();
    fs::write(report.join("parts/state"), b"linked\n").unwrap();
    let second = sandbox::snapshot(&sand.root, true).unwrap();
    assert_eq!(
        sandbox::delta(&first, &second),
        BTreeMap::from([
            (
                "work/.git/loop-close-conflict-test".to_string(),
                Some(Entry::File(b"new\n".to_vec()))
            ),
            (
                "work/.git/loop-close-files.test".to_string(),
                Some(Entry::Dir)
            ),
            (
                "work/.git/loop-close-files.test/state".to_string(),
                Some(Entry::File(b"root\n".to_vec()))
            ),
            (
                "work/.git/refs/heads/main".to_string(),
                Some(Entry::File(b"tip\n".to_vec()))
            ),
            (
                "work/.git/worktrees/code/loop-close-gates-test".to_string(),
                Some(Entry::File(b"new\n".to_vec()))
            ),
            (
                "work/.git/worktrees/code/loop-close-report.test".to_string(),
                Some(Entry::Dir)
            ),
            (
                "work/.git/worktrees/code/loop-close-report.test/parts".to_string(),
                Some(Entry::Dir)
            ),
            (
                "work/.git/worktrees/code/loop-close-report.test/parts/state".to_string(),
                Some(Entry::File(b"linked\n".to_vec()))
            ),
        ])
    );
}

fn rule(target: recipe::Target, before: &str, after: &str, kind: Kind) -> recipe::Rule {
    recipe::Rule {
        target,
        before: before.as_bytes().to_vec(),
        after: after.as_bytes().to_vec(),
        unless: None,
        kind,
        name: None,
    }
}

fn normalize_stdout(
    text: &[u8],
    rules: &[recipe::Rule],
    names: &CommitNames,
) -> Result<Vec<u8>, String> {
    let mut out = CallOut {
        status: 0,
        stdout: text.to_vec(),
        stderr: Vec::new(),
        files: BTreeMap::new(),
        days: vec![normalize::days_now()],
    };
    let sand = Sandbox::new("norm")?;
    let roots = normalize::roots(&sand);
    normalize::normalize(&mut out, rules, names, &roots, "test")?;
    Ok(out.stdout)
}

#[test]
fn normalizer_day_replaces_only_the_call_dates() {
    let names = CommitNames::default();
    let day_rule = rule(recipe::Target::Stdout, "", "", Kind::Day);
    let mut out = CallOut {
        status: 0,
        stdout: b"- 2026-12-10: a\n- 2026-01-01: b\n12026-12-10 2026-12-11\n".to_vec(),
        stderr: Vec::new(),
        files: BTreeMap::new(),
        days: vec![20_797, 20_798],
    };
    let sand = Sandbox::new("norm").unwrap();
    let roots = normalize::roots(&sand);
    normalize::normalize(&mut out, &[day_rule], &names, &roots, "test").unwrap();
    assert_eq!(
        out.stdout,
        b"- <day>: a\n- 2026-01-01: b\n12026-12-10 <day>\n".to_vec()
    );
    let mut none = CallOut {
        status: 0,
        stdout: b"- 2026-01-01: b\n".to_vec(),
        stderr: Vec::new(),
        files: BTreeMap::new(),
        days: vec![20_797],
    };
    let day_rule = rule(recipe::Target::Stdout, "", "", Kind::Day);
    assert!(normalize::normalize(&mut none, &[day_rule], &names, &roots, "test").is_err());
}

#[test]
fn normalizer_kinds_and_anchors() {
    for (kind, text, ok) in [
        (Kind::Iso, "2026-12-09T15:31:16Z", true),
        (Kind::Iso, "2026-12-09 15:31:16Z", false),
        (Kind::Iso, "2026-12-09T15:31:16", false),
        (Kind::Utc, "2026-12-09 15:31:16 UTC", true),
        (Kind::Utc, "2026-12-09T15:31:16 UTC", false),
        (Kind::Duration, "15m37s", true),
        (Kind::Duration, "4s", true),
        (Kind::Duration, "1h2m3s", true),
        (Kind::Duration, "3s2m", false),
        (Kind::Duration, "10x", false),
        (Kind::Tokens, "12345", true),
        (Kind::Pid, "7", true),
        (Kind::Tokens, "12a", false),
        (Kind::Claim, "0123456789abcdef0123456789abcdef", true),
        (Kind::Claim, "0123456789abcdef", false),
        (Kind::Claim, "0123456789ABCDEF0123456789abcdef", false),
        (Kind::Uuid, "1b4e28ba-2fa1-11d2-883f-0016d3cca427", true),
        (Kind::Uuid, "1B4E28BA-2FA1-11D2-883F-0016D3CCA427", false),
        (Kind::Temp, "tmp.abc-DEF_9", true),
        (Kind::Temp, "-bad", false),
        (Kind::Version, "1.5.0", true),
        (Kind::Version, "1.5.0-rc.1", true),
        (Kind::Version, "1.5.0+build.2", true),
        (Kind::Version, "1.5", false),
        (Kind::Version, "x.y.z", false),
        (Kind::Commit, "0123abcd", true),
        (Kind::Commit, "xyz", false),
    ] {
        assert_eq!(
            normalize::valid(kind, text.as_bytes()),
            ok,
            "{kind:?} {text}"
        );
    }
    let names = CommitNames::default();
    for (before, after, want) in [
        ("id ", " end", "<iso>"),
        ("", " rest", "<iso>"),
        ("start ", "", "<iso>"),
    ] {
        let text = format!("{before}2026-01-02T03:04:05Z{after}");
        let got = normalize_stdout(
            text.as_bytes(),
            &[rule(recipe::Target::Stdout, before, after, Kind::Iso)],
            &names,
        )
        .unwrap();
        assert_eq!(got, format!("{before}{want}{after}").as_bytes());
    }
    let unchanged = b"keep \r\n bytes \x00\xff and 2026-01-02T03:04:05Z\n";
    let err = normalize_stdout(
        unchanged,
        &[rule(recipe::Target::Stdout, "x", "y", Kind::Iso)],
        &names,
    )
    .unwrap_err();
    assert!(err.contains("anchor not found"), "{err}");
    let err = normalize_stdout(
        b"pre value",
        &[rule(recipe::Target::Stdout, "pre ", "", Kind::Iso)],
        &names,
    )
    .unwrap_err();
    assert!(err.contains("not a iso"), "{err}");
    let err = normalize_stdout(
        b"pre value post",
        &[rule(recipe::Target::Stdout, "pre ", "xyz", Kind::Iso)],
        &names,
    )
    .unwrap_err();
    assert!(err.contains("no after"), "{err}");
    let err = normalize_stdout(
        b"sha 0123abcd done",
        &[rule(recipe::Target::Stdout, "sha ", " ", Kind::Commit)],
        &names,
    )
    .unwrap_err();
    assert!(err.contains("no name for commit"), "{err}");
    let unchanged = normalize_stdout(unchanged, &[], &names).unwrap();
    assert_eq!(
        unchanged,
        b"keep \r\n bytes \x00\xff and 2026-01-02T03:04:05Z\n"
    );
    for (kind, text) in [
        (Kind::Iso, "2026-12-09T15:31:16Z"),
        (Kind::Utc, "2026-12-09 15:31:16 UTC"),
        (Kind::Duration, "15m37s"),
        (Kind::Duration, "4s"),
        (Kind::Duration, "1h2m3s"),
        (Kind::Tokens, "12345"),
        (Kind::Pid, "7"),
        (Kind::Claim, "0123456789abcdef0123456789abcdef"),
        (Kind::Uuid, "1b4e28ba-2fa1-11d2-883f-0016d3cca427"),
        (Kind::Temp, "tmp.abc-DEF_9"),
        (Kind::Version, "1.5.0"),
        (Kind::Version, "1.5.0-rc.1"),
        (Kind::Version, "1.5.0+build.2"),
    ] {
        let got = normalize_stdout(
            format!("value {text}\r\n").as_bytes(),
            &[rule(recipe::Target::Stdout, "value ", "\r\n", kind)],
            &names,
        )
        .unwrap();
        assert_eq!(
            got,
            format!("value <{}>\r\n", kind.name()).as_bytes(),
            "{kind:?} {text}"
        );
    }
    let sand = Sandbox::new("norm").unwrap();
    let roots = normalize::roots(&sand);
    let case = sand.root.to_string_lossy().replace('\\', "/");
    let home = sand.home.to_string_lossy().replace('\\', "/");
    let home_win = home.replace('/', "\\");
    let tmp = sand.tmp.to_string_lossy().replace('\\', "/");
    let text = format!("{case}/a {tmp}/c {home}/x ~/x {home_win}\\x ~\\x ~ lone ~x");
    let mut out = CallOut {
        days: Vec::new(),
        status: 0,
        stdout: text.into_bytes(),
        stderr: Vec::new(),
        files: BTreeMap::new(),
    };
    normalize::normalize(&mut out, &[], &CommitNames::default(), &roots, "test").unwrap();
    assert_eq!(
        out.stdout,
        b"<case>/a <tmp>/c <home>/x ~/x <home>\\x ~\\x ~ lone ~x"
    );
    let mut out = CallOut {
        days: Vec::new(),
        status: 0,
        stdout: Vec::new(),
        stderr: format!("err {tmp}/x").into_bytes(),
        files: BTreeMap::from([
            (
                "work/f".to_string(),
                Some(Entry::File(format!("{home}/y").into_bytes())),
            ),
            ("d/t.a-b".to_string(), Some(Entry::File(Vec::new()))),
        ]),
    };
    normalize::normalize(
        &mut out,
        &[rule(recipe::Target::Paths, "d/", "", Kind::Temp)],
        &names,
        &roots,
        "test",
    )
    .unwrap();
    assert_eq!(out.stderr, b"err <tmp>/x");
    assert_eq!(out.files["work/f"], Some(Entry::File(b"<home>/y".to_vec())));
    assert!(out.files.contains_key("d/<temp>"));
    let mut out = CallOut {
        days: Vec::new(),
        status: 0,
        stdout: Vec::new(),
        stderr: Vec::new(),
        files: BTreeMap::from([
            ("a/x".to_string(), Some(Entry::File(Vec::new()))),
            ("a/y".to_string(), Some(Entry::File(Vec::new()))),
        ]),
    };
    let err = normalize::normalize(
        &mut out,
        &[rule(recipe::Target::Paths, "a/", "", Kind::Temp)],
        &names,
        &roots,
        "test",
    )
    .unwrap_err();
    assert!(err.contains("collision"), "{err}");
}

#[cfg(windows)]
#[test]
fn normalizer_matches_canonical_nonverbatim_spelling() {
    let sand = Sandbox::new("norm-win").unwrap();
    let roots = normalize::roots(&sand);
    let canonical = std::fs::canonicalize(&sand.root).unwrap();
    let slash = canonical.to_string_lossy().replace('\\', "/");
    let plain = match slash.strip_prefix("//?/UNC/") {
        Some(rest) => format!("//{rest}"),
        None => slash.strip_prefix("//?/").unwrap_or(&slash).to_string(),
    };
    let text = format!("{plain}/work/f {slash}/work/g {plain}\\work\\h");
    let out = normalize::replace_roots(text.as_bytes(), &roots);
    assert_eq!(out, b"<case>/work/f <case>/work/g <case>\\work\\h");
}

fn git_at(dir: &Path, env: &[(OsString, OsString)], args: &[&str]) -> String {
    let out = Command::new(real_git().unwrap())
        .arg("-C")
        .arg(dir)
        .args(args)
        .env_clear()
        .envs(env.iter().cloned())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn commit(dir: &Path, env: &[(OsString, OsString)], message: &str) -> String {
    git_at(dir, env, &["commit", "-q", "--allow-empty", "-m", message]);
    git_at(dir, env, &["rev-parse", "HEAD"])
}

#[test]
fn commit_names_from_two_repos() {
    let sand = Sandbox::new("commits").unwrap();
    let env = step_env(&sand, &BTreeMap::new(), None).unwrap();
    let a = sand.work.join("a");
    let b = sand.work.join("b");
    fs::create_dir_all(&a).unwrap();
    fs::create_dir_all(&b).unwrap();
    git_at(&a, &env, &["init", "-q", "-b", "main"]);
    git_at(&b, &env, &["init", "-q", "-b", "main"]);
    let a1 = commit(&a, &env, "a one");
    let a2 = commit(&a, &env, "a two");
    let a3 = commit(&a, &env, "a three");
    git_at(&a, &env, &["checkout", "-qb", "side", &a2]);
    let aside = commit(&a, &env, "a side");
    git_at(&a, &env, &["checkout", "-q", "main"]);
    git_at(
        &a,
        &env,
        &["merge", "-q", "--no-edit", "-m", "merge", "side"],
    );
    git_at(&a, &env, &["branch", "-qD", "side"]);
    let a4 = git_at(&a, &env, &["rev-parse", "HEAD"]);
    git_at(&a, &env, &["tag", "aaa", &a4]);
    let b1 = commit(&b, &env, "b one");
    let mut names = CommitNames::default();
    names.pin(&a2, "base").unwrap();
    for (alias, dir) in [("a", &a), ("b", &b)] {
        scan_repo(&env, dir, Some(alias), &mut names, 0).unwrap();
    }
    assert_eq!(names.token(&a1).as_deref(), Ok("base~1"));
    assert_eq!(names.token(&a2).as_deref(), Ok("base"));
    assert_eq!(names.token(&a4).as_deref(), Ok("a/main"));
    assert_eq!(names.token(&a3).as_deref(), Ok("a/main~1"));
    assert_eq!(names.token(&aside).as_deref(), Ok("a/main^2"));
    assert_eq!(names.token(&b1).as_deref(), Ok("b/main"));
    assert_eq!(names.token(&a4[..8]).as_deref(), Ok("a/main"));
    assert_eq!(names.token(&a2[..6]).as_deref(), Ok("base"));
    assert!(names.token("").is_err());
    assert!(names.token("f".repeat(40).as_str()).is_err());
    let x = format!("abcd{}", "0".repeat(36));
    let y = format!("abcd{}", "1".repeat(36));
    names.pin(&x, "x").unwrap();
    names.pin(&y, "y").unwrap();
    assert!(names.token("abcd").is_err());
    assert_eq!(names.token(&x[..8]).as_deref(), Ok("x"));
    assert_eq!(names.token(&y).as_deref(), Ok("y"));
    assert!(names.pin(&b1, "base").is_err());
    assert!(names.pin(&a2, "base").is_ok());
    assert!(names.pin("not-hex", "bad").is_err());
    let rule_commit = rule(recipe::Target::Stdout, "at ", " ", Kind::Commit);
    let first = normalize_stdout(
        format!("at {a4} done").as_bytes(),
        std::slice::from_ref(&rule_commit),
        &names,
    )
    .unwrap();
    assert_eq!(first, b"at <commit:a/main> done");
    let swapped = normalize_stdout(
        format!("at {a3} done").as_bytes(),
        std::slice::from_ref(&rule_commit),
        &names,
    )
    .unwrap();
    assert_eq!(swapped, b"at <commit:a/main~1> done");
    let actual = vec![out_json(&CallOut {
        days: Vec::new(),
        status: 0,
        stdout: swapped,
        stderr: Vec::new(),
        files: BTreeMap::new(),
    })];
    let recorded = vec![out_json(&CallOut {
        days: Vec::new(),
        status: 0,
        stdout: first,
        stderr: Vec::new(),
        files: BTreeMap::new(),
    })];
    assert!(compare(&actual, &recorded, "swap").is_err());
    fs::write(a.join("file"), "blob bytes\n").unwrap();
    let blob = git_at(&a, &env, &["hash-object", "file"]);
    let tree = git_at(&a, &env, &["rev-parse", "HEAD^{tree}"]);
    let text = format!("diff {blob} tree {tree} at {a4} ");
    let got =
        normalize_stdout(text.as_bytes(), std::slice::from_ref(&rule_commit), &names).unwrap();
    assert_eq!(
        got,
        format!("diff {blob} tree {tree} at <commit:a/main> ").as_bytes()
    );
    let err = normalize_stdout(
        format!("at {} done", "9".repeat(40)).as_bytes(),
        std::slice::from_ref(&rule_commit),
        &names,
    )
    .unwrap_err();
    assert!(err.contains("no name for commit"), "{err}");
    let a5 = commit(&a, &env, "a five");
    scan_repo(&env, &a, Some("a"), &mut names, 1).unwrap();
    assert_eq!(names.token(&a4).as_deref(), Ok("a/main"));
    assert_eq!(names.token(&a5).as_deref(), Ok("call1:a/main"));
}

#[test]
fn stub_dispatches_and_refuses() {
    let tool = if cfg!(windows) { "t1.exe" } else { "t1" };
    #[cfg(unix)]
    let arg: &[u8] = b"\xff\xfe";
    #[cfg(not(unix))]
    let arg: &[u8] = "é".as_bytes();
    let temp = sandbox::Temp::new("stub-bin").unwrap();
    let exe = stubs::build(temp.path()).unwrap();
    let sand = Sandbox::new("stub").unwrap();
    let state = sand.state.join("stub");
    let mut map = BTreeMap::new();
    map.insert(
        "t1".to_string(),
        vec![
            recipe::StubReply {
                args: vec![b"a".to_vec(), b"b".to_vec()],
                status: 7,
                stdout: b"out\r\n".to_vec(),
                stderr: vec![0xff, 0x0a],
                write_flag: None,
                git_checkout: None,
                git_push: None,
                capture: None,
            },
            recipe::StubReply {
                args: vec![b"a".to_vec(), b"b".to_vec()],
                status: 9,
                stdout: b"next\n".to_vec(),
                stderr: Vec::new(),
                write_flag: None,
                git_checkout: None,
                git_push: None,
                capture: None,
            },
            recipe::StubReply {
                args: vec![arg.to_vec(), "ü".as_bytes().to_vec()],
                status: 0,
                stdout: "uni ü".as_bytes().to_vec(),
                stderr: Vec::new(),
                write_flag: None,
                git_checkout: None,
                git_push: None,
                capture: None,
            },
        ],
    );
    stubs::write_cfg(&state, &map, &real_git().unwrap(), &|s| s.to_string()).unwrap();
    let t1 = sand.bin.join(tool);
    fs::hard_link(&exe, &t1)
        .or_else(|_| fs::copy(&exe, &t1).map(|_| ()))
        .unwrap();
    let run = |args: &[&[u8]]| -> Output {
        let mut cmd = Command::new(&t1);
        for arg in args {
            #[cfg(unix)]
            {
                use std::os::unix::ffi::OsStrExt;
                cmd.arg(OsStr::from_bytes(arg));
            }
            #[cfg(not(unix))]
            {
                cmd.arg(String::from_utf8_lossy(arg).into_owned());
            }
        }
        cmd.env("BLT_GOLDEN_STUB_DIR", &state)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let out = run(&[b"a", b"b"]);
    assert_eq!(out.status.code(), Some(7));
    assert_eq!(out.stdout, b"out\r\n");
    assert_eq!(out.stderr, vec![0xff, 0x0a]);
    let out = run(&[b"a", b"b"]);
    assert_eq!(out.status.code(), Some(9));
    assert_eq!(out.stdout, b"next\n");
    let out = run(&[arg, "ü".as_bytes()]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, "uni ü".as_bytes());
    let out = run(&[b"a", b"b"]);
    assert_eq!(out.status.code(), Some(3));
    assert!(stubs::violations(&state).unwrap().is_some());
    let other = Sandbox::new("stub2").unwrap();
    let state2 = other.state.join("stub");
    stubs::write_cfg(&state2, &map, &real_git().unwrap(), &|s| s.to_string()).unwrap();
    let t2 = other.bin.join(tool);
    fs::hard_link(&exe, &t2)
        .or_else(|_| fs::copy(&exe, &t2).map(|_| ()))
        .unwrap();
    let out = Command::new(&t2)
        .arg("nothing")
        .env("BLT_GOLDEN_STUB_DIR", &state2)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unexpected"));
    let bad = stubs::violations(&state2).unwrap().unwrap();
    assert!(bad.contains("t1"), "{bad}");
}

#[test]
fn wrap_tool_runs_target_with_args_and_status() {
    let temp = sandbox::Temp::new("wrap-tool").unwrap();
    let exe = stubs::build(temp.path()).unwrap();
    let sand = Sandbox::new("wrap-tool").unwrap();
    let tools = sand.work.join("tools");
    let state = sand.state.join("stub");
    stubs::install_wrapper(&tools, &exe, "blt", &state, Some(real_blt())).unwrap();
    let wrapped = tools.join(if cfg!(windows) { "blt.exe" } else { "blt" });
    let out = Command::new(&wrapped)
        .arg("--version")
        .env("BLT_GOLDEN_STUB_DIR", &state)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("blt {}", env!("CARGO_PKG_VERSION"))
    );
    assert!(stubs::violations(&state).unwrap().is_none());
}

#[test]
fn pin_by_subject_names_dangling_commit_and_rejects_ambiguous() {
    let sand = Sandbox::new("pin-subject").unwrap();
    let env = step_env(&sand, &BTreeMap::new(), None).unwrap();
    let repo = sand.work.join("repo");
    fs::create_dir_all(&repo).unwrap();
    git_at(&repo, &env, &["init", "-q", "-b", "main"]);
    let main_id = commit(&repo, &env, "Main commit");
    git_at(&repo, &env, &["checkout", "-q", "--detach", "HEAD"]);
    let dangling = commit(&repo, &env, "Close Mine");
    git_at(&repo, &env, &["checkout", "-q", "main"]);
    assert_eq!(
        commit_by_subject(&sand, &repo, "Close Mine").unwrap(),
        dangling
    );
    assert!(commit_by_subject(&sand, &repo, "Missing").is_err());

    let mut names = CommitNames::default();
    names.pin(&dangling, "close-mine").unwrap();
    scan_repo(&env, &repo, None, &mut names, 0).unwrap();
    let rule_commit = rule(recipe::Target::Stdout, "Committed: ", " ", Kind::Commit);
    let normalized = normalize_stdout(
        format!("Committed: {} Close Mine", &dangling[..7]).as_bytes(),
        std::slice::from_ref(&rule_commit),
        &names,
    )
    .unwrap();
    assert_eq!(normalized, b"Committed: <commit:close-mine> Close Mine");

    let actual = vec![out_json(&CallOut {
        days: Vec::new(),
        status: 0,
        stdout: normalized,
        stderr: Vec::new(),
        files: BTreeMap::new(),
    })];
    let wrong = vec![out_json(&CallOut {
        days: Vec::new(),
        status: 0,
        stdout: format!(
            "Committed: <commit:{}> Close Mine",
            names.token(&main_id).unwrap()
        )
        .into_bytes(),
        stderr: Vec::new(),
        files: BTreeMap::new(),
    })];
    assert!(compare(&actual, &wrong, "pin-subject-swap").is_err());

    git_at(&repo, &env, &["checkout", "-q", "--detach", "HEAD"]);
    fs::write(repo.join("extra"), "x\n").unwrap();
    git_at(&repo, &env, &["add", "extra"]);
    let _dup = commit(&repo, &env, "Close Mine");
    git_at(&repo, &env, &["checkout", "-q", "main"]);
    assert!(commit_by_subject(&sand, &repo, "Close Mine").is_err());
}

#[test]
fn stub_supports_any_pin_write_flag_checkout_stdin_and_clean_env() {
    let sand = Sandbox::new("stub-receive-features").unwrap();
    let stub = stubs::build(&sand.store).unwrap();
    let env = step_env(&sand, &BTreeMap::new(), None).unwrap();
    let repo = sand.work.join("src");
    fs::create_dir_all(&repo).unwrap();
    git_at(&repo, &env, &["init", "-q", "-b", "main"]);
    fs::write(repo.join("f.txt"), "one\n").unwrap();
    git_at(&repo, &env, &["add", "f.txt"]);
    let head = commit(&repo, &env, "One");

    let wt = sand.work.join("wt");
    fs::create_dir_all(&wt).unwrap();
    git_at(&wt, &env, &["init", "-q", "-b", "empty"]);

    let mut names = CommitNames::default();
    names.pin(&head, "pr_head").unwrap();

    let recipe = recipe::parse(&serde_json::json!({
        "source": "written",
        "env": {"BLT_LOOP_INTERNAL": "1"},
        "stubs": {
            "codex": [{
                "args": ["--output-last-message", "${ANY}", "-"],
                "stdout": "head=${PIN:pr_head}\n",
                "write_flag": "--output-last-message"
            }],
            "gh": [{
                "args": ["pr", "checkout", "7", "--detach"],
                "git_checkout": ["${CASE}/work/src", "${PIN:pr_head}"]
            }]
        },
        "calls": [{
            "args": ["flow"],
            "stdin": "yes\n"
        }]
    }))
    .unwrap();
    assert_eq!(recipe.calls[0].stdin.as_deref(), Some(&b"yes\n"[..]));
    let mode = Mode::Rust(rust_loop().unwrap().to_string());
    set_up_mode(&sand, &mode, None, &stub).unwrap();
    stubs::install(&sand.bin, &stub, &recipe.stubs).unwrap();
    stubs::write_cfg(
        &sand.state.join("stub"),
        &recipe.stubs,
        &real_git().unwrap(),
        &|s| expand_pins(&sand.expand_text(s), &names),
    )
    .unwrap();

    let dest = sand.tmp.join("last-message.txt");
    let codex_bin = sand
        .bin
        .join(if cfg!(windows) { "codex.exe" } else { "codex" });
    let out = Command::new(&codex_bin)
        .args(["--output-last-message"])
        .arg(&dest)
        .arg("-")
        .current_dir(&sand.work)
        .env_clear()
        .env("PATH", &sand.bin)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(fs::read_to_string(&dest).unwrap(), format!("head={head}\n"));

    let gh_bin = sand.bin.join(if cfg!(windows) { "gh.exe" } else { "gh" });
    let out = Command::new(&gh_bin)
        .args(["pr", "checkout", "7", "--detach"])
        .current_dir(&wt)
        .env_clear()
        .envs(env.iter().cloned())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(git_at(&wt, &env, &["rev-parse", "HEAD"]), head);
    assert_eq!(fs::read_to_string(wt.join("f.txt")).unwrap(), "one\n");

    let call_env = step_env(&sand, &recipe.env, None).unwrap();
    let out = exec_call(
        &sand,
        &mode,
        None,
        &["flow".into()],
        &sand.work,
        &call_env,
        Some(b"yes\n"),
    )
    .unwrap();
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn target_paths_normalizes_temp_directory_and_children_together() {
    let sand = Sandbox::new("norm-paths").unwrap();
    let roots = normalize::roots(&sand);
    let mut out = CallOut {
        days: Vec::new(),
        status: 0,
        stdout: Vec::new(),
        stderr: Vec::new(),
        files: BTreeMap::from([
            (
                "xdg/state/blt-loop/receive/blt-loop-pr-7-aBc123".to_string(),
                Some(Entry::Dir),
            ),
            (
                "xdg/state/blt-loop/receive/blt-loop-pr-7-aBc123/pr".to_string(),
                Some(Entry::Dir),
            ),
            (
                "xdg/state/blt-loop/receive/blt-loop-pr-7-aBc123/report-owner".to_string(),
                Some(Entry::File(b"x\n".to_vec())),
            ),
        ]),
    };
    let rule_paths = rule(
        recipe::Target::Paths,
        "xdg/state/blt-loop/receive/blt-loop-pr-7-",
        "/",
        Kind::Temp,
    );
    normalize::normalize(
        &mut out,
        &[rule_paths],
        &CommitNames::default(),
        &roots,
        "test",
    )
    .unwrap();
    assert!(
        out.files
            .contains_key("xdg/state/blt-loop/receive/blt-loop-pr-7-<temp>")
    );
    assert!(
        out.files
            .contains_key("xdg/state/blt-loop/receive/blt-loop-pr-7-<temp>/pr")
    );
    assert!(
        out.files
            .contains_key("xdg/state/blt-loop/receive/blt-loop-pr-7-<temp>/report-owner")
    );
}

#[test]
fn pin_from_stdout_and_parent_expansion() {
    let sand = Sandbox::new("pin-stdout").unwrap();
    let env = step_env(&sand, &BTreeMap::new(), None).unwrap();
    let repo = sand.work.join("repo");
    fs::create_dir_all(&repo).unwrap();
    git_at(&repo, &env, &["init", "-q", "-b", "main"]);
    let p1 = commit(&repo, &env, "First");
    git_at(&repo, &env, &["checkout", "-q", "--detach", "HEAD"]);
    let c2 = commit(&repo, &env, "Dangling");
    git_at(&repo, &env, &["checkout", "-q", "main"]);

    let recipe = recipe::parse(&serde_json::json!({
        "source": "written",
        "calls": [{
            "args": ["flow"],
            "pins": {
                "parent": {"repo": "repo", "rev": "${PIN:cand}^"},
                "cand": {"repo": "repo", "from_stdout": {"before": "Candidate: ", "after": "\n"}}
            }
        }]
    }))
    .unwrap();
    let mut names = CommitNames::default();
    let stdout = format!("Candidate: {c2}\n").into_bytes();
    let mut pending: Vec<(&String, &recipe::Pin)> = recipe.calls[0].pins.iter().collect();
    while !pending.is_empty() {
        let mut next = Vec::new();
        for (name, pin) in pending {
            let dir = sand.work(&pin.repo);
            let id = match &pin.target {
                recipe::PinTarget::Rev(rev) => {
                    let expanded = expand_pins(rev, &names);
                    if expanded.contains("${PIN:") {
                        next.push((name, pin));
                        continue;
                    }
                    commits_id(&sand, &dir, &expanded).unwrap()
                }
                recipe::PinTarget::FromStdout { before, after } => {
                    let raw = capture_value(&stdout, before, after).unwrap();
                    commits_id(&sand, &dir, std::str::from_utf8(raw).unwrap()).unwrap()
                }
                recipe::PinTarget::Subject(_) => unreachable!(),
            };
            names.pin(&id, name).unwrap();
        }
        pending = next;
    }
    assert_eq!(names.token(&c2).as_deref(), Ok("cand"));
    assert_eq!(names.token(&p1).as_deref(), Ok("parent"));
}
