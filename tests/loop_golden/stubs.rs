use crate::recipe::StubReply;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn build(dir: &Path) -> Result<PathBuf, String> {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    fs::create_dir_all(dir).map_err(|e| format!("stub dir: {e}"))?;
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/loop_golden/stub.rs");
    let exe = dir.join(if cfg!(windows) { "stub.exe" } else { "stub" });
    let fresh = dir.join("stub-new");
    let out = Command::new(rustc)
        .arg("--edition=2024")
        .arg("-o")
        .arg(&fresh)
        .arg(&src)
        .output()
        .map_err(|e| format!("rustc stub: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "rustc stub failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    fs::rename(&fresh, &exe).map_err(|e| format!("stub rename: {e}"))?;
    Ok(exe)
}

pub fn copy_executable(stub: &Path, source: &Path, target: &Path) -> Result<(), String> {
    let out = Command::new(stub)
        .arg("--copy-executable")
        .arg(source)
        .arg(target)
        .output()
        .map_err(|e| format!("copy entry: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "copy entry: {}",
            String::from_utf8_lossy(&out.stderr).trim_end()
        ));
    }
    Ok(())
}

fn link(exe: &Path, at: &Path) -> Result<(), String> {
    if at.exists() {
        fs::remove_file(at).map_err(|e| format!("stub link {}: {e}", at.display()))?;
    }
    fs::hard_link(exe, at)
        .or_else(|_| fs::copy(exe, at).map(|_| ()))
        .map_err(|e| format!("stub link {}: {e}", at.display()))
}

pub fn install_wrapper(
    dir: &Path,
    exe: &Path,
    tool: &str,
    state_dir: &Path,
    target: Option<&Path>,
) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("wrap {tool} dir: {e}"))?;
    let file = if cfg!(windows) {
        format!("{tool}.exe")
    } else {
        tool.to_string()
    };
    link(exe, &dir.join(&file))?;
    let wrap = state_dir.join(format!("wrap-{tool}"));
    if let Some(target) = target {
        fs::write(&wrap, target.as_os_str().as_encoded_bytes())
            .map_err(|e| format!("wrap {tool}: {e}"))?;
    } else if wrap.exists() {
        fs::remove_file(&wrap).map_err(|e| format!("wrap {tool}: {e}"))?;
    }
    Ok(())
}

pub fn install(
    bin: &Path,
    exe: &Path,
    stubs: &BTreeMap<String, Vec<StubReply>>,
) -> Result<(), String> {
    let mut names: Vec<&str> = vec!["gh", "claude", "codex", "agy"];
    for tool in stubs.keys() {
        if !names.contains(&tool.as_str()) {
            names.push(tool);
        }
    }
    for name in names {
        let file = if cfg!(windows) {
            format!("{name}.exe")
        } else {
            name.to_string()
        };
        link(exe, &bin.join(file))?;
    }
    Ok(())
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(bytes.len().to_string().as_bytes());
    out.push(b'\n');
    out.extend_from_slice(bytes);
    out.push(b'\n');
}

fn number(out: &mut Vec<u8>, n: i64) {
    out.extend_from_slice(n.to_string().as_bytes());
    out.push(b'\n');
}

pub fn write_cfg(
    dir: &Path,
    stubs: &BTreeMap<String, Vec<StubReply>>,
    real_git: &Path,
    expand: &dyn Fn(&str) -> String,
) -> Result<(), String> {
    let mut out = b"BLTSTUB3\n".to_vec();
    field(&mut out, real_git.as_os_str().as_encoded_bytes());
    number(&mut out, stubs.len() as i64);
    let expand_bytes = |bytes: &[u8]| match std::str::from_utf8(bytes) {
        Ok(text) => expand(text).into_bytes(),
        Err(_) => bytes.to_vec(),
    };
    for (tool, entries) in stubs {
        field(&mut out, tool.as_bytes());
        number(&mut out, entries.len() as i64);
        for entry in entries {
            number(&mut out, entry.args.len() as i64);
            for arg in &entry.args {
                field(&mut out, &expand_bytes(arg));
            }
            number(&mut out, entry.status);
            field(&mut out, &expand_bytes(&entry.stdout));
            field(&mut out, &expand_bytes(&entry.stderr));
            field(
                &mut out,
                entry.write_flag.as_deref().unwrap_or("").as_bytes(),
            );
            match &entry.git_checkout {
                Some((repo, rev)) => {
                    number(&mut out, 2);
                    field(&mut out, expand(repo).as_bytes());
                    field(&mut out, expand(rev).as_bytes());
                }
                None => number(&mut out, 0),
            }
            match &entry.git_push {
                Some((from_repo, to_repo, ref_name, rev)) => {
                    number(&mut out, 4);
                    field(&mut out, expand(from_repo).as_bytes());
                    field(&mut out, expand(to_repo).as_bytes());
                    field(&mut out, expand(ref_name).as_bytes());
                    field(&mut out, expand(rev).as_bytes());
                }
                None => number(&mut out, 0),
            }
            if let Some((path, input)) = &entry.capture {
                field(&mut out, expand(path).as_bytes());
                field(&mut out, input.as_bytes());
            } else {
                field(&mut out, b"");
                field(&mut out, b"");
            }
        }
    }
    fs::write(dir.join("cfg"), out).map_err(|e| format!("stub cfg: {e}"))
}

pub fn violations(dir: &Path) -> Result<Option<String>, String> {
    match fs::read(dir.join("bad")) {
        Ok(bytes) if bytes.is_empty() => Ok(None),
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("stub bad: {e}")),
    }
}
