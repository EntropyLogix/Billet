mod accept;
mod answer;
mod archive;
mod close;
mod close_lock;
mod config;
mod contract_role;
mod cruise;
mod engine;
mod fingerprint;
mod help;
mod issue;
mod jq_text;
mod json;
mod navigate;
mod paths;
mod peak;
mod proposals;
mod receive;
mod report;
mod review_role;
mod session;
mod session_state;
mod signal;
mod skill;
mod stats;
mod status;
mod sync;
#[cfg(test)]
mod test_git;
mod text;
#[cfg(unix)]
mod unix;
mod usage;
mod version;
mod work;
mod write_dirs;

use std::borrow::Cow;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn path_bytes(path: &Path) -> Cow<'_, [u8]> {
    #[cfg(unix)]
    {
        Cow::Borrowed(path.as_os_str().as_encoded_bytes())
    }
    #[cfg(windows)]
    {
        let text = path.to_string_lossy().replace('\\', "/");
        let text = match text.strip_prefix("//?/UNC/") {
            Some(rest) => format!("//{rest}"),
            None => text
                .strip_prefix("//?/")
                .map(str::to_string)
                .unwrap_or(text),
        };
        Cow::Owned(text.into_bytes())
    }
}

fn os_from_bytes(bytes: &[u8]) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(bytes.to_vec())
    }
    #[cfg(windows)]
    {
        OsString::from(String::from_utf8_lossy(bytes).into_owned())
    }
}

fn is_executable(path: &Path) -> bool {
    let is_file = fs::metadata(path).is_ok_and(|meta| meta.is_file());
    #[cfg(unix)]
    let is_file = is_file && unix::can_execute(path);
    is_file
}

fn on_path(name: &str, cwd: Option<&Path>) -> Option<PathBuf> {
    #[cfg(unix)]
    let paths = env::var_os("PATH").unwrap_or_else(unix::default_path);
    #[cfg(windows)]
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        #[cfg(unix)]
        let candidate = dir.join(name);
        #[cfg(windows)]
        let candidate = dir.join(format!("{name}.exe"));
        let candidate = match cwd {
            Some(cwd) => cwd.join(candidate),
            None => candidate,
        };
        if is_executable(&candidate) {
            return std::path::absolute(&candidate).ok();
        }
    }
    None
}

static START_PATH: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

fn self_path() -> io::Result<PathBuf> {
    env::current_exe().and_then(paths::canonical)
}

pub(crate) fn start_path() -> io::Result<PathBuf> {
    START_PATH
        .get()
        .cloned()
        .ok_or_else(|| io::Error::other("no start path"))
}

fn quote(value: &[u8], literal: bool) -> Vec<u8> {
    if !value.is_empty()
        && value.iter().all(|b| {
            b.is_ascii_alphanumeric() || b"_./+,:@%=-".contains(b) || (!literal && *b == b'~')
        })
    {
        return value.to_vec();
    }
    let mut out = vec![b'\''];
    for &b in value {
        match b {
            b'\'' => out.extend_from_slice(b"'\\''"),
            b'\n' if literal => out.extend_from_slice(b"'\"${blt_loop_line%.}\"'"),
            _ => out.push(b),
        }
    }
    out.push(b'\'');
    out
}

fn refuse(message: &[u8], next: Option<&[u8]>) -> io::Result<u8> {
    let mut err = io::stderr().lock();
    err.write_all(b"blt-loop: ")?;
    err.write_all(message)?;
    err.write_all(b"\n")?;
    if let Some(next) = next {
        err.write_all(b"Next: ")?;
        err.write_all(next)?;
        err.write_all(b"\n")?;
    }
    Ok(2)
}

fn renamed(old: &OsStr, new: &[u8], args: &[OsString], path: &Path) -> io::Result<u8> {
    let blt_dir = env::var_os("BLT_DIR");
    let mut multiline = path_bytes(path).contains(&b'\n')
        || args
            .iter()
            .any(|arg| arg.as_encoded_bytes().contains(&b'\n'));
    if let Some(value) = &blt_dir {
        multiline = multiline || value.as_encoded_bytes().contains(&b'\n');
    }
    let mut next = Vec::new();
    if multiline {
        next.extend_from_slice(b"(blt_loop_line=$(printf \"\\n.\"); ");
    }
    match &blt_dir {
        Some(value) => {
            next.extend_from_slice(b"BLT_DIR=");
            next.extend_from_slice(&quote(value.as_encoded_bytes(), true));
            next.push(b' ');
        }
        None => next.extend_from_slice(b"env -u BLT_DIR "),
    }
    next.extend_from_slice(&quote(&path_bytes(path), true));
    next.push(b' ');
    next.extend_from_slice(&quote(new, true));
    for arg in args {
        next.push(b' ');
        next.extend_from_slice(&quote(arg.as_encoded_bytes(), true));
    }
    if multiline {
        next.push(b')');
    }
    let mut msg = b"the old name \"".to_vec();
    msg.extend_from_slice(old.as_encoded_bytes());
    msg.extend_from_slice(b"\" is no longer used.");
    refuse(&msg, Some(&next))
}

fn run() -> io::Result<u8> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let internal = env::var_os("BLT_LOOP_INTERNAL").as_deref() == Some(OsStr::new("1"));
    if args == [OsStr::new("--version")] {
        writeln!(
            io::stdout().lock(),
            "blt-loop {}",
            env!("CARGO_PKG_VERSION")
        )?;
        return Ok(0);
    }
    if internal && args == [OsStr::new("__source")] {
        #[cfg(windows)]
        let source = env!("CARGO_MANIFEST_DIR").replace('\\', "/");
        #[cfg(not(windows))]
        let source = env!("CARGO_MANIFEST_DIR").to_string();
        writeln!(io::stdout().lock(), "{source}")?;
        return Ok(0);
    }
    if internal
        && args
            .first()
            .is_some_and(|arg| arg.as_encoded_bytes() == b"__skill")
    {
        return skill::run(&args[1..]);
    }
    if args.first().is_some_and(|arg| arg == "hook") {
        return navigate::hook::run(&args[1..]);
    }
    let self_path = match self_path() {
        Ok(path) => path,
        Err(_) => return Ok(2),
    };
    let _ = START_PATH.set(self_path.clone());
    if !internal {
        version::warn(&self_path);
    }
    let Some((command, rest)) = args.split_first() else {
        io::stdout().write_all(text::USAGE.as_bytes())?;
        return Ok(0);
    };
    if matches!(command.as_encoded_bytes(), b"-h" | b"--help" | b"help") {
        io::stdout().write_all(text::USAGE.as_bytes())?;
        return Ok(0);
    }
    let bytes: Vec<&[u8]> = args.iter().map(|arg| arg.as_encoded_bytes()).collect();
    if help::wants_help(&bytes) {
        if let Some(usage) = help::usage_for(&bytes) {
            writeln!(io::stdout().lock(), "{usage}")?;
            return Ok(0);
        }
        if rest
            .first()
            .is_some_and(|arg| matches!(arg.as_encoded_bytes(), b"-h" | b"--help"))
        {
            io::stdout().write_all(text::USAGE.as_bytes())?;
            return Ok(0);
        }
    }
    let Some(spec) = help::top_level(command.as_encoded_bytes()) else {
        return match command.as_encoded_bytes() {
            b"designer" => renamed(command, b"design", rest, &self_path),
            b"architect" => renamed(command, b"arch", rest, &self_path),
            b"navigator" | b"nav" => renamed(command, b"navigate", rest, &self_path),
            _ => unknown(command),
        };
    };
    match spec.handler {
        Some(help::Handler::Flow) if !rest.is_empty() => refuse(spec.usage.as_bytes(), None),
        Some(help::Handler::Flow) => {
            text::flow(&mut io::stdout().lock())?;
            Ok(0)
        }
        Some(help::Handler::Fingerprint) if !rest.is_empty() => refuse(spec.usage.as_bytes(), None),
        Some(help::Handler::Fingerprint) => fingerprint::run(),
        Some(help::Handler::Config) => config::run(rest, &self_path),
        Some(help::Handler::Invoke) => config::invoke(rest, &self_path),
        Some(help::Handler::Status) => status::run(rest, &self_path),
        Some(help::Handler::Stats) => stats::run(rest, &self_path),
        Some(help::Handler::Report) => report::run(rest),
        Some(help::Handler::Navigate) => navigate::run(rest, &self_path),
        Some(help::Handler::Design) => {
            contract_role::run(contract_role::Role::Design, rest, &self_path)
        }
        Some(help::Handler::Arch) => {
            contract_role::run(contract_role::Role::Arch, rest, &self_path)
        }
        Some(help::Handler::Dev) => review_role::dev(rest, &self_path),
        Some(help::Handler::Audit) => review_role::audit(rest, &self_path),
        Some(help::Handler::Close) => close::run(rest, &self_path),
        Some(help::Handler::Accept) => accept::run(rest, &self_path),
        Some(help::Handler::Sync) => sync::run(rest, &self_path),
        Some(help::Handler::Contribute) => sync::run_contribute(rest, &self_path),
        Some(help::Handler::Archive) => archive::run(rest, &self_path),
        Some(help::Handler::Receive) => receive::run(rest, &self_path),
        Some(help::Handler::Work) => work::run(rest, &self_path),
        Some(help::Handler::Session) => session::run(rest, &self_path),
        Some(help::Handler::Answer) => answer::run(rest, &self_path),
        Some(help::Handler::Engine) => engine::run_driver(rest, &self_path),
        None => unknown(command),
    }
}

fn unknown(command: &OsStr) -> io::Result<u8> {
    io::stderr().write_all(text::USAGE.as_bytes())?;
    let mut msg = b"unknown role \"".to_vec();
    msg.extend_from_slice(command.as_encoded_bytes());
    msg.push(b'"');
    refuse(&msg, None)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "blt-loop: {error}");
            ExitCode::from(2)
        }
    }
}
