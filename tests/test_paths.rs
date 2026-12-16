#![allow(dead_code)]

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[cfg(unix)]
mod imp {
    use super::*;
    use std::fs;
    use std::os::unix::ffi::OsStrExt;
    use std::sync::{Mutex, OnceLock};

    static ROOT: OnceLock<PathBuf> = OnceLock::new();

    struct State {
        next: usize,
        links: Vec<(PathBuf, PathBuf)>,
    }

    static STATE: OnceLock<Mutex<State>> = OnceLock::new();

    unsafe extern "C" {
        fn atexit(callback: extern "C" fn()) -> i32;
    }

    extern "C" fn cleanup() {
        let Some(root) = ROOT.get() else {
            return;
        };
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.flatten() {
                let _ = fs::remove_file(entry.path());
            }
        }
        let _ = fs::remove_dir(root);
    }

    fn has_colon(path: &Path) -> bool {
        path.as_os_str().as_bytes().contains(&b':')
    }

    fn new_root(dir: &Path) -> PathBuf {
        let mut bases: Vec<PathBuf> = dir
            .ancestors()
            .filter(|path| !has_colon(path) && path.is_dir())
            .map(Path::to_path_buf)
            .collect();
        let fallback = PathBuf::from("/tmp");
        if !has_colon(&fallback) {
            bases.push(fallback);
        }
        let pid = std::process::id();
        for base in bases {
            for nonce in 0..32 {
                let root = base.join(format!(".billet-test-path-{pid}-{nonce}"));
                match fs::create_dir(&root) {
                    Ok(()) => return root,
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(_) => break,
                }
            }
        }
        panic!("no colon-free directory for test PATH");
    }

    pub fn path_entry(dir: &Path) -> PathBuf {
        if !has_colon(dir) {
            return dir.to_path_buf();
        }
        let mut state = STATE
            .get_or_init(|| {
                Mutex::new(State {
                    next: 0,
                    links: Vec::new(),
                })
            })
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let key = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
        if let Some((_, alias)) = state.links.iter().find(|(target, _)| *target == key) {
            return alias.clone();
        }
        let root = ROOT
            .get_or_init(|| {
                let root = new_root(dir);
                let registered = unsafe { atexit(cleanup) };
                assert_eq!(registered, 0, "atexit");
                root
            })
            .clone();
        let alias = root.join(format!("d{}", state.next));
        state.next += 1;
        std::os::unix::fs::symlink(&key, &alias).unwrap();
        state.links.push((key, alias.clone()));
        alias
    }
}

#[cfg(not(unix))]
mod imp {
    use super::*;

    pub fn path_entry(dir: &Path) -> PathBuf {
        dir.to_path_buf()
    }
}

pub use imp::path_entry;

pub fn join<I>(entries: I) -> OsString
where
    I: IntoIterator<Item = PathBuf>,
{
    std::env::join_paths(entries.into_iter().map(|path| path_entry(&path))).expect("test PATH")
}

pub fn prepend(dirs: &[&Path]) -> OsString {
    prepend_to(&std::env::var_os("PATH").unwrap_or_default(), dirs)
}

pub fn prepend_to(base: &OsStr, dirs: &[&Path]) -> OsString {
    let mut entries: Vec<PathBuf> = dirs.iter().map(|dir| path_entry(dir)).collect();
    entries.extend(std::env::split_paths(base));
    std::env::join_paths(entries).expect("test PATH")
}
