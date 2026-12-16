use crate::{is_executable, on_path, os_from_bytes, path_bytes, quote};
use std::cmp::Ordering;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Version<'a> {
    core: [&'a str; 3],
    prerelease: Option<&'a str>,
}

fn valid_ids(text: &str) -> bool {
    !text.is_empty()
        && text
            .split('.')
            .all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

fn parse(text: &str) -> Option<Version<'_>> {
    let (text, build) = match text.split_once('+') {
        Some((text, build)) => (text, Some(build)),
        None => (text, None),
    };
    if let Some(build) = build
        && !valid_ids(build)
    {
        return None;
    }
    let (core, prerelease) = match text.split_once('-') {
        Some((core, prerelease)) => (core, Some(prerelease)),
        None => (text, None),
    };
    if let Some(prerelease) = prerelease
        && !valid_ids(prerelease)
    {
        return None;
    }
    let mut parts = core.split('.');
    let (Some(major), Some(minor), Some(patch), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    let core = [major, minor, patch];
    if core
        .iter()
        .any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    Some(Version { core, prerelease })
}

fn number_order(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn numeric(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}

fn compare_prerelease(new: &str, old: &str) -> Ordering {
    let new: Vec<&str> = new.split('.').collect();
    let old: Vec<&str> = old.split('.').collect();
    for (new, old) in new.iter().zip(old.iter()) {
        let order = match (numeric(new), numeric(old)) {
            (true, true) => number_order(new, old),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => new.cmp(old),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    new.len().cmp(&old.len())
}

fn compare(new: &Version, old: &Version) -> Ordering {
    for i in 0..3 {
        let order = number_order(new.core[i], old.core[i]);
        if order != Ordering::Equal {
            return order;
        }
    }
    match (old.prerelease, new.prerelease) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(old), Some(new)) => compare_prerelease(new, old),
    }
}

fn newer(old: &str, new: &str) -> bool {
    let (Some(new), Some(old)) = (parse(new), parse(old)) else {
        return false;
    };
    compare(&new, &old) == Ordering::Greater
}

fn strip_lf(mut data: Vec<u8>) -> Vec<u8> {
    while data.last() == Some(&b'\n') {
        data.pop();
    }
    data
}

fn installer(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?.parent()?;
    let source = dir.join("SOURCE");
    if source.is_file() {
        return fs::read(&source)
            .ok()
            .map(|bytes| PathBuf::from(os_from_bytes(&strip_lf(bytes))));
    }
    Some(dir.join("install.sh"))
}

fn reinstall(path: &Path) -> Vec<u8> {
    let bytes = path_bytes(path);
    let home = env::var_os("HOME").unwrap_or_default();
    let mut out = Vec::new();
    let mut shown = false;
    if !home.is_empty() {
        let mut prefix = path_bytes(Path::new(&home)).into_owned();
        prefix.push(b'/');
        if let Some(tail) = bytes.strip_prefix(prefix.as_slice()) {
            out.extend_from_slice(b"~/");
            out.extend_from_slice(&quote(tail, false));
            shown = true;
        }
    }
    if !shown {
        out.extend_from_slice(&quote(&bytes, false));
    }
    if !is_executable(path) {
        let mut with_sh = b"sh ".to_vec();
        with_sh.extend_from_slice(&out);
        out = with_sh;
    }
    out
}

pub fn warn(exe: &Path) {
    let Some(blt) = on_path("blt", None) else {
        return;
    };
    let out = Command::new(&blt)
        .arg("--version")
        .stderr(Stdio::null())
        .output();
    let Ok(out) = out else {
        return;
    };
    if !out.status.success() {
        return;
    }
    let Ok(text) = std::str::from_utf8(&out.stdout) else {
        return;
    };
    let text = text.trim_end_matches('\n');
    #[cfg(windows)]
    let text = text.trim_end_matches('\r');
    let Some(blt_version) = text.strip_prefix("blt ") else {
        return;
    };
    let skill = env!("CARGO_PKG_VERSION");
    if newer(blt_version, skill) {
        let mut message = b"blt-loop: the blt on PATH at ".to_vec();
        message.extend_from_slice(&path_bytes(&blt));
        message.extend_from_slice(b" is ");
        message.extend_from_slice(blt_version.as_bytes());
        message.extend_from_slice(b", older than the skill ");
        message.extend_from_slice(skill.as_bytes());
        message.extend_from_slice(b"\nNext: install blt ");
        message.extend_from_slice(skill.as_bytes());
        message.extend_from_slice(b" or newer: https://github.com/EntropyLogix/Billet#install\n");
        let _ = io::stderr().lock().write_all(&message);
        return;
    }
    if !newer(skill, blt_version) {
        return;
    }
    let installer = installer(exe).filter(|path| path.is_file());
    let command = match installer {
        Some(path) => reinstall(&path),
        None => b"https://github.com/EntropyLogix/Billet#install".to_vec(),
    };
    let mut message = b"blt-loop: the skill is ".to_vec();
    message.extend_from_slice(skill.as_bytes());
    message.extend_from_slice(b", blt is ");
    message.extend_from_slice(blt_version.as_bytes());
    message.extend_from_slice(b"; install the skill again: ");
    message.extend_from_slice(&command);
    message.push(b'\n');
    let _ = io::stderr().lock().write_all(&message);
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn version_order_matches_release_script() {
        assert!(newer("1.5.0-rc.2", "1.5.0-rc.10"));
        assert!(newer("1.5.0-1", "1.5.0-a"));
        assert!(newer("1.5.0-rc", "1.5.0-rc.1"));
        assert!(newer("1.5.0-rc", "1.5.0"));
        assert!(!newer("1.5.0", "1.5.0+2"));
        assert!(!newer("1.5.0", "999.0.0-rc..1"));
        assert!(newer("1.5.0", "999999999999999999999999999.0.0"));
    }
}
