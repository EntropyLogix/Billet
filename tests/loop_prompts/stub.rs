use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio, exit};

struct Entry {
    args: Vec<Vec<u8>>,
    status: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    write_flag: Option<OsString>,
    git_checkout: Option<(OsString, OsString)>,
    git_push: Option<(OsString, OsString, OsString, Vec<u8>)>,
    capture: Option<(OsString, Vec<u8>)>,
}

fn os_from_bytes(bytes: Vec<u8>) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(bytes)
    }
    #[cfg(not(unix))]
    {
        OsString::from(String::from_utf8_lossy(&bytes).into_owned())
    }
}

fn line(buf: &[u8], pos: &mut usize, what: &str) -> Result<Vec<u8>, String> {
    let end = buf[*pos..]
        .iter()
        .position(|b| *b == b'\n')
        .map(|i| *pos + i)
        .ok_or_else(|| format!("config: missing line for {what}"))?;
    let out = buf[*pos..end].to_vec();
    *pos = end + 1;
    Ok(out)
}

fn number(buf: &[u8], pos: &mut usize, what: &str) -> Result<i64, String> {
    let raw = line(buf, pos, what)?;
    String::from_utf8(raw)
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("config: bad number for {what}"))
}

fn field(buf: &[u8], pos: &mut usize, what: &str) -> Result<Vec<u8>, String> {
    let len = number(buf, pos, what)? as usize;
    let end = pos.checked_add(len).ok_or("config: field length")?;
    if buf.len() < end + 1 || buf[end] != b'\n' {
        return Err(format!("config: bad field for {what}"));
    }
    let out = buf[*pos..end].to_vec();
    *pos = end + 1;
    Ok(out)
}

fn parse(buf: &[u8]) -> Result<(OsString, Vec<(String, Vec<Entry>)>), String> {
    if !buf.starts_with(b"BLTSTUB3\n") {
        return Err("config: bad magic".into());
    }
    let mut pos = 9;
    let real_git = os_from_bytes(field(buf, &mut pos, "git")?);
    let count = number(buf, &mut pos, "tools")?;
    let mut tools = Vec::new();
    for _ in 0..count {
        let name = String::from_utf8(field(buf, &mut pos, "tool")?)
            .map_err(|_| "config: tool name is not UTF-8".to_string())?;
        let entries = number(buf, &mut pos, "entries")?;
        let mut list = Vec::new();
        for _ in 0..entries {
            let argc = number(buf, &mut pos, "args")?;
            let mut args = Vec::new();
            for _ in 0..argc {
                args.push(field(buf, &mut pos, "arg")?);
            }
            let status = number(buf, &mut pos, "status")? as i32;
            let stdout = field(buf, &mut pos, "stdout")?;
            let stderr = field(buf, &mut pos, "stderr")?;
            let wf = field(buf, &mut pos, "write_flag")?;
            let write_flag = if wf.is_empty() {
                None
            } else {
                Some(os_from_bytes(wf))
            };
            let git_checkout = match number(buf, &mut pos, "git_checkout")? {
                0 => None,
                2 => {
                    let repo = os_from_bytes(field(buf, &mut pos, "checkout_repo")?);
                    let rev = os_from_bytes(field(buf, &mut pos, "checkout_rev")?);
                    Some((repo, rev))
                }
                _ => return Err("config: bad git_checkout count".into()),
            };
            let git_push = match number(buf, &mut pos, "git_push")? {
                0 => None,
                4 => {
                    let from_repo = os_from_bytes(field(buf, &mut pos, "push_from_repo")?);
                    let to_repo = os_from_bytes(field(buf, &mut pos, "push_to_repo")?);
                    let ref_name = os_from_bytes(field(buf, &mut pos, "push_ref")?);
                    let rev = field(buf, &mut pos, "push_rev")?;
                    Some((from_repo, to_repo, ref_name, rev))
                }
                _ => return Err("config: bad git_push count".into()),
            };
            let capture_path = field(buf, &mut pos, "capture_path")?;
            let capture_input = field(buf, &mut pos, "capture_input")?;
            let capture = if capture_path.is_empty() {
                None
            } else {
                Some((os_from_bytes(capture_path), capture_input))
            };
            list.push(Entry {
                args,
                status,
                stdout,
                stderr,
                write_flag,
                git_checkout,
                git_push,
                capture,
            });
        }
        tools.push((name, list));
    }
    Ok((real_git, tools))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn stub_dir(zero: &OsStr, name: &str) -> PathBuf {
    if let Some(dir) = env::var_os("BLT_GOLDEN_STUB_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    for exe in [
        env::current_exe().ok(),
        Some(PathBuf::from(zero)).filter(|p| p.parent().is_some()),
    ]
    .into_iter()
    .flatten()
    {
        for anc in exe.ancestors() {
            let stub = anc.join("state/stub");
            if stub.join("cfg").is_file() {
                return stub;
            }
        }
    }
    if let Some(paths) = env::var_os("PATH") {
        let file = if cfg!(windows) {
            format!("{name}.exe")
        } else {
            name.to_string()
        };
        for dir in env::split_paths(&paths) {
            if dir.join(&file).is_file() {
                for anc in dir.ancestors() {
                    let stub = anc.join("state/stub");
                    if stub.join("cfg").is_file() {
                        return stub;
                    }
                }
            }
        }
    }
    PathBuf::from(".")
}

fn args_match(pattern: &[Vec<u8>], actual: &[Vec<u8>]) -> bool {
    pattern.len() == actual.len()
        && pattern
            .iter()
            .zip(actual)
            .all(|(pat, act)| pat == b"${ANY}" || pat == act)
}

fn expand_refs(real_git: &OsStr, raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.windows(6).position(|w| w == b"${REF:") {
        out.extend_from_slice(&rest[..start]);
        let after = &rest[start + 6..];
        let Some(end) = after.iter().position(|b| *b == b'}') else {
            out.extend_from_slice(b"${REF:");
            rest = after;
            continue;
        };
        let inner = &after[..end];
        let Some(sep) = inner.iter().position(|b| *b == b'|') else {
            return Err("bad ${REF:...} placeholder".into());
        };
        let repo = os_from_bytes(inner[..sep].to_vec());
        let rev = os_from_bytes(inner[sep + 1..].to_vec());
        let rev_out = Command::new(real_git)
            .arg("-C")
            .arg(&repo)
            .arg("rev-parse")
            .arg(&rev)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("git rev-parse: {e}"))?;
        if !rev_out.status.success() {
            return Err(format!(
                "git rev-parse failed: {}",
                String::from_utf8_lossy(&rev_out.stderr)
            ));
        }
        let sha = String::from_utf8_lossy(&rev_out.stdout)
            .trim()
            .to_string();
        out.extend_from_slice(sha.as_bytes());
        rest = &after[end + 1..];
    }
    out.extend_from_slice(rest);
    Ok(out)
}

fn run_git_push(
    real_git: &OsStr,
    from_repo: &OsStr,
    to_repo: &OsStr,
    ref_name: &OsStr,
    rev: &[u8],
) -> Result<(), i32> {
    let expanded = expand_refs(real_git, rev).map_err(|e| {
        eprintln!("stub: {e}");
        1
    })?;
    let mut spec = expanded;
    spec.push(b':');
    spec.extend_from_slice(ref_name.as_encoded_bytes());
    let spec_os = os_from_bytes(spec);
    let status = Command::new(real_git)
        .arg("-C")
        .arg(from_repo)
        .arg("push")
        .arg("-q")
        .arg("-f")
        .arg(to_repo)
        .arg(&spec_os)
        .stdin(Stdio::null())
        .status()
        .map_err(|_| 1)?;
    if !status.success() {
        return Err(status.code().unwrap_or(1));
    }
    Ok(())
}

fn run_checkout(real_git: &OsStr, repo: &OsStr, rev: &OsStr) -> Result<(), i32> {
    let fetch = Command::new(real_git)
        .args([OsStr::new("fetch"), OsStr::new("-q"), repo, rev])
        .stdin(Stdio::null())
        .status()
        .map_err(|_| 1)?;
    if !fetch.success() {
        return Err(fetch.code().unwrap_or(1));
    }
    let checkout = Command::new(real_git)
        .args(["checkout", "-q", "--detach", "FETCH_HEAD"])
        .stdin(Stdio::null())
        .status()
        .map_err(|_| 1)?;
    if !checkout.success() {
        return Err(checkout.code().unwrap_or(1));
    }
    Ok(())
}

fn main() {
    let mut args = env::args_os().peekable();
    let zero = args.next().unwrap_or_else(|| "stub".into());
    let name = Path::new(&zero)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "stub".into());
    if name == "stub"
        && args.len() == 3
        && args.peek().map(|arg| arg.as_os_str()) == Some(OsStr::new("--copy-executable"))
    {
        let source = args.nth(1).unwrap();
        let target = args.next().unwrap();
        if let Err(err) = fs::copy(source, target) {
            eprintln!("copy executable: {err}");
            exit(1);
        }
        return;
    }
    let raw_args: Vec<OsString> = args.collect();
    if name == "blt"
        && raw_args.len() == 2
        && raw_args[0].as_encoded_bytes() == b"check"
        && raw_args[1].as_encoded_bytes() == b"--json"
        && let Some(real) = env::var_os("BLT_GOLDEN_REAL_BLT")
    {
        match Command::new(real).args(&raw_args).status() {
            Ok(status) => exit(status.code().unwrap_or(1)),
            Err(err) => {
                eprintln!("stub: blt: cannot run real blt: {err}");
                exit(127);
            }
        }
    }
    let dir = stub_dir(&zero, &name);
    if let Ok(target_bytes) = fs::read(dir.join(format!("wrap-{name}"))) {
        let target = os_from_bytes(target_bytes);
        let mut cmd = Command::new(&target);
        cmd.args(&raw_args);
        let file_collision = match raw_args.as_slice() {
            [flag, path] if name == "mkdir" && flag == "-p" && Path::new(path).is_file() => {
                Some(Path::new(path))
            }
            _ => None,
        };
        if file_collision.is_some() {
            cmd.stderr(Stdio::null());
        }
        match cmd.status() {
            Ok(status) => {
                if let Some(path) =
                    file_collision.filter(|_| status.code().is_some_and(|code| code != 0))
                {
                    eprintln!(
                        "mkdir: cannot create directory '{}': File exists",
                        path.display()
                    );
                }
                if let Some(code) = status.code() {
                    exit(code);
                }
                #[cfg(unix)]
                {
                    use std::os::unix::process::ExitStatusExt;
                    if let Some(sig) = status.signal() {
                        exit(128 + sig);
                    }
                }
                exit(1);
            }
            Err(err) => {
                eprintln!(
                    "stub: {name}: cannot run {}: {err}",
                    Path::new(&target).display()
                );
                exit(127);
            }
        }
    }
    let args: Vec<Vec<u8>> = raw_args
        .iter()
        .map(|a| a.as_encoded_bytes().to_vec())
        .collect();
    let fail = |message: &str| -> ! {
        let mut bad = String::from("bad ");
        bad.push_str(&name);
        for arg in &args {
            bad.push(' ');
            bad.push_str(&hex(arg));
        }
        bad.push('\n');
        let _ = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("bad"))
            .and_then(|mut f| f.write_all(bad.as_bytes()));
        eprintln!("stub: {name}: {message}");
        exit(3);
    };
    let raw = match fs::read(dir.join("cfg")) {
        Ok(raw) => raw,
        Err(e) => fail(&format!("cannot read config: {e}")),
    };
    let (real_git, tools) = match parse(&raw) {
        Ok(parsed) => parsed,
        Err(e) => fail(&e),
    };
    let Some((_, entries)) = tools.iter().find(|(tool, _)| tool == &name) else {
        fail("tool is not configured");
    };
    for (index, entry) in entries.iter().enumerate() {
        if !args_match(&entry.args, &args) {
            continue;
        }
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(format!("used-{name}-{index}")))
        {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => fail(&format!("cannot claim reply: {e}")),
        }
        if let Some((repo, rev)) = &entry.git_checkout
            && let Err(code) = run_checkout(&real_git, repo, rev)
        {
            let _ = io::stderr().write_all(&entry.stderr);
            exit(code);
        }
        if let Some((from_repo, to_repo, ref_name, rev)) = &entry.git_push
            && let Err(code) = run_git_push(&real_git, from_repo, to_repo, ref_name, rev)
        {
            let _ = io::stderr().write_all(&entry.stderr);
            exit(code);
        }
        if let Some((path, input)) = &entry.capture {
            let bytes = match input.as_slice() {
                b"stdin" => {
                    let mut bytes = Vec::new();
                    io::stdin()
                        .read_to_end(&mut bytes)
                        .unwrap_or_else(|e| fail(&format!("cannot read stdin: {e}")));
                    bytes
                }
                b"last" => args
                    .last()
                    .cloned()
                    .unwrap_or_else(|| fail("no last argument")),
                flag => args
                    .iter()
                    .position(|arg| arg == flag)
                    .and_then(|i| args.get(i + 1))
                    .cloned()
                    .unwrap_or_else(|| fail("no argument after capture flag")),
            };
            fs::write(path, bytes)
                .unwrap_or_else(|e| fail(&format!("cannot write capture: {e}")));
        }
        let stdout_bytes = match expand_refs(&real_git, &entry.stdout) {
            Ok(bytes) => bytes,
            Err(e) => fail(&e),
        };
        if let Some(flag) = &entry.write_flag {
            let Some(pos) = raw_args.iter().position(|arg| arg == flag) else {
                fail("missing write_flag argument");
            };
            let Some(dest) = raw_args.get(pos + 1) else {
                fail("missing write_flag path");
            };
            if let Err(err) = fs::write(dest, &stdout_bytes) {
                fail(&format!("cannot write {}: {err}", Path::new(dest).display()));
            }
        } else {
            let _ = io::stdout().write_all(&stdout_bytes);
        }
        let _ = io::stderr().write_all(&entry.stderr);
        exit(entry.status);
    }
    fail("unexpected arguments");
}
