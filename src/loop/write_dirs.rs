use crate::config::read_loop_file;
use crate::path_bytes;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) struct WriteDirs {
    pub dirs: Vec<PathBuf>,
    pub problems: Vec<String>,
    pub git: Vec<String>,
}

fn home_dir() -> Option<PathBuf> {
    let home = env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .or_else(|| env::var_os("USERPROFILE").filter(|value| !value.is_empty()))?;
    Path::new(&home).canonicalize().ok()
}

fn expand(entry: &str, root: &Path) -> PathBuf {
    if entry == "~" || entry.starts_with("~/") {
        if let Some(home) = env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .or_else(|| env::var_os("USERPROFILE").filter(|value| !value.is_empty()))
        {
            return Path::new(&home).join(entry.trim_start_matches('~').trim_start_matches('/'));
        }
        return PathBuf::from(entry);
    }
    let path = Path::new(entry);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

fn refused_reason(real: &Path, root: &Path, home: Option<&Path>) -> Option<&'static str> {
    if real.parent().is_none() {
        return Some("it is the top directory");
    }
    if let Some(home) = home {
        if real == home {
            return Some("it is the home directory");
        }
        if home.starts_with(real) {
            return Some("it is a parent of the home directory");
        }
        if let Ok(inside) = real.strip_prefix(home)
            && inside
                .components()
                .next()
                .is_some_and(|first| first.as_os_str().as_encoded_bytes().starts_with(b"."))
        {
            return Some("it is a hidden directory of the home directory, or inside one");
        }
    }
    if root != real && root.starts_with(real) {
        return Some("it is a parent of the project root");
    }
    None
}

fn git_line(dir: &Path, args: &[&str]) -> Option<PathBuf> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next()?.trim_end();
    if line.is_empty() {
        return None;
    }
    dir.join(line).canonicalize().ok()
}

fn git_warning(dir: &Path, allowed: &[PathBuf]) -> Option<String> {
    let common = git_line(dir, &["rev-parse", "--git-common-dir"])?;
    let own = git_line(dir, &["rev-parse", "--git-dir"])?;
    if common == own || allowed.iter().any(|base| common.starts_with(base)) {
        return None;
    }
    Some(format!(
        "Git warning: {} is a linked worktree and its Git directory {} is not in a directory the role gets; add the Git directory to \"write\" in the global loop file",
        String::from_utf8_lossy(&path_bytes(dir)),
        String::from_utf8_lossy(&path_bytes(&common)),
    ))
}

pub(crate) fn resolve(root: &Path, worktree: Option<&Path>) -> WriteDirs {
    let mut out = WriteDirs {
        dirs: Vec::new(),
        problems: Vec::new(),
        git: Vec::new(),
    };
    let file = read_loop_file(root, "");
    let key = String::from_utf8_lossy(&path_bytes(root)).into_owned();
    let Some(list) = file
        .value
        .as_ref()
        .and_then(|value| value.get("write"))
        .and_then(|write| write.get(&key))
        .and_then(|list| list.arr())
    else {
        return out;
    };
    let real_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let home = home_dir();
    for item in list {
        let Some(entry) = item.str() else { continue };
        let shown = crate::json::J::Str(entry.to_string()).tojson();
        let path = expand(entry, root);
        let real = match path.canonicalize() {
            Ok(real) => real,
            Err(_) => {
                out.problems
                    .push(format!("{shown}: the directory does not exist"));
                continue;
            }
        };
        if !real.is_dir() {
            out.problems.push(format!("{shown}: not a directory"));
            continue;
        }
        if path_bytes(&real)
            .iter()
            .any(|byte| *byte == b'\t' || *byte == b'\n')
        {
            out.problems
                .push(format!("{shown}: refused, the path has a tab or a newline"));
            continue;
        }
        if let Some(reason) = refused_reason(&real, &real_root, home.as_deref()) {
            out.problems.push(format!("{shown}: refused, {reason}"));
            continue;
        }
        if real != real_root && !out.dirs.contains(&real) {
            out.dirs.push(real);
        }
    }
    let mut allowed = vec![real_root];
    if let Some(worktree) = worktree.and_then(|path| path.canonicalize().ok()) {
        allowed.push(worktree);
    }
    allowed.extend(out.dirs.iter().cloned());
    for dir in &out.dirs {
        if let Some(line) = git_warning(dir, &allowed) {
            out.git.push(line);
        }
    }
    out
}

impl WriteDirs {
    pub(crate) fn list(&self) -> Vec<Vec<u8>> {
        self.dirs
            .iter()
            .map(|dir| path_bytes(dir).into_owned())
            .collect()
    }

    pub(crate) fn encoded(&self) -> Vec<u8> {
        self.list().join(&b'\t')
    }

    pub(crate) fn shown(&self) -> String {
        self.dirs
            .iter()
            .map(|dir| String::from_utf8_lossy(&path_bytes(dir)).into_owned())
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub(crate) fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        out.push(if self.dirs.is_empty() {
            "Write dirs: none (not set)".to_string()
        } else {
            format!("Write dirs: {} (dev and closer)", self.shown())
        });
        out.extend(
            self.problems
                .iter()
                .map(|line| format!("Write dirs: {line}")),
        );
        out.extend(self.git.iter().cloned());
        out
    }

    pub(crate) fn header(&self, writes: bool) -> Vec<u8> {
        let mut out = Vec::new();
        for dir in &self.dirs {
            out.extend_from_slice(b"Extra: ");
            out.extend_from_slice(&path_bytes(dir));
            out.extend_from_slice(if writes { b" (write)\n" } else { b" (read)\n" });
        }
        out
    }
}

pub(crate) fn decode(field: &[u8]) -> Vec<Vec<u8>> {
    field
        .split(|byte| *byte == b'\t')
        .filter(|part| !part.is_empty())
        .map(<[u8]>::to_vec)
        .collect()
}

pub(crate) fn refuse(root: &Path) -> Option<u8> {
    let found = resolve(root, None);
    if found.problems.is_empty() {
        return None;
    }
    let message = format!(
        "the global loop file gives this project a write directory that is refused: {}",
        found.problems.join("; ")
    );
    let next = b"fix \"write\" for this project in the global loop file (blt-loop config --show)";
    Some(crate::refuse(message.as_bytes(), Some(next)).unwrap_or(2))
}
