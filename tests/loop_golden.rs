#[path = "loop_golden/commits.rs"]
mod commits;
#[path = "loop_golden/normalize.rs"]
mod normalize;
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
    let mut parts: Vec<PathBuf> = vec![sand.bin.clone()];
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
        out.push((key.clone().into(), sand.expand(value).into()));
    }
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

fn checked(cmd: &mut Command, ctx: &str) -> Result<Output, String> {
    cmd.stdin(Stdio::null());
    let out = cmd.output().map_err(|e| format!("{ctx}: spawn: {e}"))?;
    Ok(out)
}

fn run_steps(
    sand: &Sandbox,
    steps: &[Step],
    env: &[(OsString, OsString)],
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
            Step::Mkdir { path } => {
                let dir = sand.place(path)?;
                fs::create_dir_all(&dir).map_err(|e| format!("{at}: {}: {e}", dir.display()))?;
            }
            Step::Git { args, cwd } | Step::Blt { args, cwd } => {
                let (tool, label) = match step {
                    Step::Git { .. } => (real_git()?, "git"),
                    _ => (real_blt().to_path_buf(), "blt"),
                };
                let out = checked(
                    Command::new(tool)
                        .args(args.iter().map(|a| sand.expand(a)).collect::<Vec<_>>())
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
    args: &[String],
    cwd: &Path,
    env: &[(OsString, OsString)],
) -> Result<Output, String> {
    let mut cmd = match mode {
        Mode::Rust(exe) => Command::new(exe),
        Mode::Shell(_) | Mode::Handoff(..) => Command::new(sand.bin.join("blt-loop")),
    };
    cmd.args(args.iter().map(|a| sand.expand(a)).collect::<Vec<_>>())
        .current_dir(cwd)
        .env_clear()
        .envs(env.iter().cloned())
        .stdin(Stdio::null());
    if let Mode::Handoff(_, exe) = mode {
        cmd.env("BLT_LOOP_RUST", exe);
    }
    checked(&mut cmd, "call")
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

fn set_up_mode(sand: &Sandbox, mode: &Mode) -> Result<(), String> {
    let script = match mode {
        Mode::Shell(script) | Mode::Handoff(script, _) => script,
        Mode::Rust(_) => return Ok(()),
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
        let _ = (sand, script);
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

fn run_case(
    sand: &Sandbox,
    recipe: &Recipe,
    mode: &Mode,
    stub: &Path,
    ctx: &str,
) -> Result<Vec<Value>, String> {
    stubs::install(&sand.bin, stub, &recipe.stubs)?;
    stubs::write_cfg(&sand.state.join("stub"), &recipe.stubs)?;
    set_up_mode(sand, mode)?;
    let env = step_env(sand, &recipe.env, None)?;
    let mut names = CommitNames::default();
    run_steps(sand, &recipe.setup, &env, &mut names, ctx)?;
    let roots = normalize::roots(sand);
    let watch_commits = needs_commits(recipe);
    let mut results = Vec::new();
    for (i, call) in recipe.calls.iter().enumerate() {
        let at = format!("{ctx} call {i}");
        let env = step_env(sand, &recipe.env, Some(&call.env))?;
        run_steps(sand, &call.setup, &env, &mut names, &at)?;
        let before = sandbox::snapshot(&sand.root).map_err(|e| format!("{at}: {e}"))?;
        let output = exec_call(sand, mode, &call.args, &sand.place(&call.cwd)?, &env)
            .map_err(|e| format!("{at}: {e}"))?;
        let after = sandbox::snapshot(&sand.root).map_err(|e| format!("{at}: {e}"))?;
        let mut out = CallOut {
            status: output
                .status
                .code()
                .ok_or_else(|| format!("{at}: ended by signal"))?
                .into(),
            stdout: output.stdout,
            stderr: output.stderr,
            files: sandbox::delta(&before, &after),
        };
        for (name, pin) in &call.pins {
            let dir = sand.work(&pin.repo);
            let id =
                commits_id(sand, &dir, &pin.rev).map_err(|e| format!("{at}: pin {name}: {e}"))?;
            names.pin(&id, name).map_err(|e| format!("{at}: {e}"))?;
        }
        if watch_commits {
            scan_commits(sand, recipe, &mut names, i).map_err(|e| format!("{at}: {e}"))?;
        }
        normalize::normalize(&mut out, &call.normalize, &names, &roots, &at)?;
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
    let mut failed = Vec::new();
    for case in &cases {
        let dir = base.join(case);
        let name = case.to_string_lossy().replace('\\', "/");
        let result = (|| {
            let recipe = recipe::load(&dir.join("recipe.json"))?;
            run_recipe(&dir, &recipe, &stub, &name, record)
        })();
        if let Err(e) = result {
            failed.push(format!("{name}: {e}"));
        }
    }
    if !failed.is_empty() {
        panic!("golden cases failed:\n{}", failed.join("\n"));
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
    let first = sandbox::snapshot(&sand.root).unwrap();
    let same = sandbox::snapshot(&sand.root).unwrap();
    assert!(sandbox::delta(&first, &same).is_empty());
    fs::write(sand.work.join("before"), "changed\n").unwrap();
    fs::write(sand.work.join("added"), "new\n").unwrap();
    fs::create_dir_all(sand.work.join("dir/deep")).unwrap();
    let second = sandbox::snapshot(&sand.root).unwrap();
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
    let third = sandbox::snapshot(&sand.root).unwrap();
    let delta = sandbox::delta(&second, &third);
    assert_eq!(delta.get("work/added"), Some(&None));
    assert_eq!(delta.get("work/before"), Some(&None));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("missing-target", sand.work.join("link")).unwrap();
        let snap = sandbox::snapshot(&sand.root).unwrap();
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
        let err = sandbox::snapshot(&sand.root).unwrap_err();
        assert!(err.contains("unsupported file type"), "{err}");
    }
}

fn rule(target: recipe::Target, before: &str, after: &str, kind: Kind) -> recipe::Rule {
    recipe::Rule {
        target,
        before: before.as_bytes().to_vec(),
        after: after.as_bytes().to_vec(),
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
    };
    let sand = Sandbox::new("norm")?;
    let roots = normalize::roots(&sand);
    normalize::normalize(&mut out, rules, names, &roots, "test")?;
    Ok(out.stdout)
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
        status: 0,
        stdout: swapped,
        stderr: Vec::new(),
        files: BTreeMap::new(),
    })];
    let recorded = vec![out_json(&CallOut {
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
            },
            recipe::StubReply {
                args: vec![b"a".to_vec(), b"b".to_vec()],
                status: 9,
                stdout: b"next\n".to_vec(),
                stderr: Vec::new(),
            },
            recipe::StubReply {
                args: vec![arg.to_vec(), "ü".as_bytes().to_vec()],
                status: 0,
                stdout: "uni ü".as_bytes().to_vec(),
                stderr: Vec::new(),
            },
        ],
    );
    stubs::write_cfg(&state, &map).unwrap();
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
    stubs::write_cfg(&state2, &map).unwrap();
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
