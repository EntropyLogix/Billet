use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static N: AtomicUsize = AtomicUsize::new(0);

pub struct Temp(PathBuf);

impl Temp {
    pub fn new(tag: &str) -> Result<Temp, String> {
        let base = std::env::temp_dir().join("billet-loop-golden");
        fs::create_dir_all(&base).map_err(|e| format!("temp base: {e}"))?;
        let base = fs::canonicalize(&base).map_err(|e| format!("temp base: {e}"))?;
        #[cfg(windows)]
        let base = {
            let text = base.to_string_lossy();
            if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
                PathBuf::from(format!(r"\\{rest}"))
            } else if let Some(rest) = text.strip_prefix(r"\\?\") {
                PathBuf::from(rest)
            } else {
                base
            }
        };
        loop {
            let n = N.fetch_add(1, Ordering::SeqCst);
            let path = base.join(format!("{tag}-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Temp(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("temp {}: {e}", path.display())),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

#[cfg(unix)]
fn open_up(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = fs::symlink_metadata(dir) else {
        return;
    };
    if !meta.is_dir() {
        return;
    }
    let mode = meta.permissions().mode();
    if mode & 0o700 != 0o700 {
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(mode | 0o700));
    }
    if let Ok(list) = fs::read_dir(dir) {
        for item in list.flatten() {
            open_up(&item.path());
        }
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        #[cfg(unix)]
        open_up(&self.0);
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    match fs::read(path) {
        #[cfg(unix)]
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            use std::os::unix::fs::PermissionsExt;
            let old = fs::metadata(path)?.permissions();
            fs::set_permissions(path, fs::Permissions::from_mode(old.mode() | 0o400))?;
            let bytes = fs::read(path);
            fs::set_permissions(path, old)?;
            bytes
        }
        other => other,
    }
}

pub struct Sandbox {
    pub parent: Temp,
    pub root: PathBuf,
    pub home: PathBuf,
    pub work: PathBuf,
    pub tmp: PathBuf,
    pub bin: PathBuf,
    pub state: PathBuf,
    pub store: PathBuf,
}

impl Sandbox {
    pub fn new(tag: &str) -> Result<Sandbox, String> {
        let parent = Temp::new(tag)?;
        let outer = parent.path();
        let base = outer.join("base");
        let root = base.join("case");
        let home = root.join("home");
        let work = root.join("work");
        let tmp = root.join("tmp");
        let bin = base.join("bin");
        let state = base.join("state");
        let store = base.join("store");
        for dir in [
            &home,
            &work,
            &tmp,
            &root.join("xdg/config"),
            &root.join("xdg/state"),
            &root.join("xdg/cache"),
            &bin,
            &state.join("stub"),
            &store,
        ] {
            fs::create_dir_all(dir).map_err(|e| format!("sandbox {}: {e}", dir.display()))?;
        }
        fs::write(outer.join(".git"), "gitdir: missing\n")
            .map_err(|e| format!("sandbox {}: {e}", outer.join(".git").display()))?;
        fs::create_dir(base.join(".git"))
            .map_err(|e| format!("sandbox {}: {e}", base.join(".git").display()))?;
        #[cfg(windows)]
        for dir in [home.join("AppData/Roaming"), home.join("AppData/Local")] {
            fs::create_dir_all(&dir).map_err(|e| format!("sandbox {}: {e}", dir.display()))?;
        }
        fs::write(state.join("gitconfig"), "").map_err(|e| format!("sandbox: {e}"))?;
        Ok(Sandbox {
            parent,
            root,
            home,
            work,
            tmp,
            bin,
            state,
            store,
        })
    }

    fn under(base: &Path, rest: &str) -> Result<PathBuf, String> {
        if rest.is_empty() {
            return Ok(base.to_path_buf());
        }
        let rest = rest
            .strip_prefix('/')
            .ok_or_else(|| format!("bad path {rest:?}"))?;
        Ok(base.join(rest))
    }

    pub fn place(&self, rel: &str) -> Result<PathBuf, String> {
        if let Some(rest) = rel.strip_prefix("${CASE}") {
            return Self::under(&self.root, rest);
        }
        if let Some(rest) = rel.strip_prefix("${HOME}") {
            return Self::under(&self.home, rest);
        }
        if let Some(rest) = rel.strip_prefix("${STATE:") {
            let Some(end) = rest.find('}') else {
                return Err(format!("bad path {rel:?}"));
            };
            let base = self.state_dir(&self.place(&rest[..end])?)?;
            return Self::under(&base, &rest[end + 1..]);
        }
        Ok(self.root.join(rel))
    }

    pub fn work(&self, rel: &str) -> PathBuf {
        self.work.join(rel)
    }

    pub fn state_dir(&self, root: &Path) -> Result<PathBuf, String> {
        let canonical =
            fs::canonicalize(root).map_err(|e| format!("state root {}: {e}", root.display()))?;
        #[cfg(unix)]
        let bytes = canonical.as_os_str().as_encoded_bytes();
        #[cfg(windows)]
        let bytes = {
            let text = canonical.to_string_lossy().replace('\\', "/");
            let text = match text.strip_prefix("//?/UNC/") {
                Some(rest) => format!("//{rest}"),
                None => text
                    .strip_prefix("//?/")
                    .map(str::to_string)
                    .unwrap_or(text),
            };
            text.into_bytes()
        };
        let mut child = Command::new(crate::real_git()?)
            .args(["hash-object", "--stdin"])
            .current_dir(&canonical)
            .env_clear()
            .envs(self.env(crate::test_paths::path_entry(&self.bin).as_os_str()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("git hash-object: {e}"))?;
        let mut stdin = child.stdin.take().ok_or("git hash-object: no stdin")?;
        stdin
            .write_all(bytes.as_ref())
            .and_then(|()| stdin.flush())
            .map_err(|e| format!("git hash-object stdin: {e}"))?;
        drop(stdin);
        let out = child
            .wait_with_output()
            .map_err(|e| format!("git hash-object: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "git hash-object: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let prefix = std::str::from_utf8(&out.stdout)
            .ok()
            .and_then(|s| s.get(..16))
            .filter(|p| p.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or("git hash-object: invalid id")?;
        Ok(self.root.join("xdg/state/blt-loop").join(prefix))
    }

    pub fn expand(&self, text: &str) -> String {
        text.replace("${CASE}", &self.root.to_string_lossy())
            .replace("${HOME}", &self.home.to_string_lossy())
    }

    pub fn expand_text(&self, text: &str) -> String {
        #[cfg(windows)]
        let show = |path: &Path| path.to_string_lossy().replace('\\', "/");
        #[cfg(not(windows))]
        let show = |path: &Path| path.to_string_lossy().into_owned();
        text.replace("${CASE}", &show(&self.root))
            .replace("${HOME}", &show(&self.home))
            .replace("${VERSION}", env!("CARGO_PKG_VERSION"))
    }

    pub fn env(&self, path: &OsStr) -> Vec<(OsString, OsString)> {
        #[allow(unused_mut)]
        let mut out: Vec<(OsString, OsString)> = vec![
            ("PATH".into(), path.to_os_string()),
            ("HOME".into(), self.home.as_os_str().to_os_string()),
            ("TMPDIR".into(), self.tmp.as_os_str().to_os_string()),
            ("TMP".into(), self.tmp.as_os_str().to_os_string()),
            ("TEMP".into(), self.tmp.as_os_str().to_os_string()),
            (
                "XDG_CONFIG_HOME".into(),
                self.root.join("xdg/config").into_os_string(),
            ),
            (
                "XDG_STATE_HOME".into(),
                self.root.join("xdg/state").into_os_string(),
            ),
            (
                "XDG_CACHE_HOME".into(),
                self.root.join("xdg/cache").into_os_string(),
            ),
            ("TZ".into(), "UTC".into()),
            ("LC_ALL".into(), "C".into()),
            ("LANG".into(), "C".into()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            (
                "GIT_CONFIG_GLOBAL".into(),
                self.state.join("gitconfig").into_os_string(),
            ),
            ("GIT_TERMINAL_PROMPT".into(), "0".into()),
            ("GIT_ALLOW_PROTOCOL".into(), "file".into()),
            #[cfg(not(unix))]
            (
                "GIT_CEILING_DIRECTORIES".into(),
                self.parent.path().as_os_str().to_os_string(),
            ),
            ("GIT_AUTHOR_NAME".into(), "Billet Golden".into()),
            ("GIT_AUTHOR_EMAIL".into(), "golden@localhost".into()),
            ("GIT_COMMITTER_NAME".into(), "Billet Golden".into()),
            ("GIT_COMMITTER_EMAIL".into(), "golden@localhost".into()),
            ("GIT_AUTHOR_DATE".into(), "1700000000 +0000".into()),
            ("GIT_COMMITTER_DATE".into(), "1700000000 +0000".into()),
            (
                "BLT_GOLDEN_STUB_DIR".into(),
                self.state.join("stub").into_os_string(),
            ),
            (
                "BLT_GOLDEN_REAL_BLT".into(),
                Path::new(env!("CARGO_BIN_EXE_blt"))
                    .as_os_str()
                    .to_os_string(),
            ),
        ];
        #[cfg(windows)]
        {
            for key in [
                "COMSPEC",
                "NUMBER_OF_PROCESSORS",
                "PATHEXT",
                "PROCESSOR_ARCHITECTURE",
                "SystemDrive",
                "SystemRoot",
                "USERNAME",
                "windir",
            ] {
                if let Some(value) = std::env::var_os(key) {
                    out.push((key.into(), value));
                }
            }
            out.push((
                "APPDATA".into(),
                self.home.join("AppData/Roaming").into_os_string(),
            ));
            out.push((
                "LOCALAPPDATA".into(),
                self.home.join("AppData/Local").into_os_string(),
            ));
            out.push(("USERPROFILE".into(), self.home.as_os_str().to_os_string()));
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    File(Vec<u8>),
    Link(Vec<u8>),
    Dir,
}

pub type Snap = BTreeMap<String, Entry>;

fn rel_key(root: &Path, path: &Path) -> Result<String, String> {
    let rel = path
        .strip_prefix(root)
        .map_err(|_| "snapshot key".to_string())?;
    let mut parts = Vec::new();
    for part in rel.components() {
        let part = part
            .as_os_str()
            .to_str()
            .ok_or_else(|| format!("non-UTF-8 name in {}", path.display()))?;
        parts.push(part);
    }
    Ok(parts.join("/"))
}

fn read_dir(dir: &Path) -> std::io::Result<Vec<fs::DirEntry>> {
    match fs::read_dir(dir) {
        Ok(list) => list.collect(),
        #[cfg(unix)]
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            use std::os::unix::fs::PermissionsExt;
            let old = fs::metadata(dir)?.permissions();
            fs::set_permissions(dir, fs::Permissions::from_mode(old.mode() | 0o500))?;
            let list = fs::read_dir(dir).and_then(Iterator::collect);
            fs::set_permissions(dir, old)?;
            list
        }
        Err(e) => Err(e),
    }
}

fn git_snapshot_entry(key: &str, is_dir: bool) -> (bool, bool) {
    let git_path = key
        .strip_prefix(".git/")
        .or_else(|| key.split_once("/.git/").map(|(_, path)| path));
    let Some(path) = git_path else {
        return (!is_dir || key.rsplit('/').next() != Some(".git"), is_dir);
    };
    let mut parts = path.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("refs"), None, None)
        | (Some("refs"), Some("heads"), None)
        | (Some("refs"), Some("remotes"), None) => (false, is_dir),
        (Some("refs"), Some("heads"), Some(_)) | (Some("refs"), Some("remotes"), Some(_)) => {
            (!is_dir, is_dir)
        }
        (Some("worktrees"), _, None) => (false, is_dir),
        (Some("worktrees"), Some(_), Some(name))
            if name.starts_with("loop-close-") || name.starts_with("billet-archive.") =>
        {
            (true, is_dir)
        }
        (Some(name), _, _)
            if name.starts_with("loop-close-") || name.starts_with("billet-archive.") =>
        {
            (true, is_dir)
        }
        (
            Some(
                "blt-loop-fork"
                | "blt-loop-fork-replay"
                | "blt-loop-receive"
                | "blt-loop-receive.lock",
            ),
            _,
            _,
        ) => (true, is_dir),
        _ => (false, false),
    }
}

fn walk(root: &Path, dir: &Path, out: &mut Snap, skip_git_internal: bool) -> Result<(), String> {
    let mut list = read_dir(dir).map_err(|e| format!("snapshot {}: {e}", dir.display()))?;
    list.sort_by_key(|e| e.file_name());
    for item in list {
        let path = item.path();
        let key = rel_key(root, &path)?;
        let meta =
            fs::symlink_metadata(&path).map_err(|e| format!("snapshot {}: {e}", path.display()))?;
        let kind = meta.file_type();
        let (keep, descend) = if path.file_name().is_some_and(|name| name == "report.lock") {
            (false, false)
        } else if skip_git_internal {
            git_snapshot_entry(&key, kind.is_dir())
        } else {
            (true, kind.is_dir())
        };
        if kind.is_dir() {
            if keep {
                out.insert(key, Entry::Dir);
            }
            if descend {
                walk(root, &path, out, skip_git_internal)?;
            }
        } else if !keep {
            continue;
        } else if kind.is_symlink() {
            let target =
                fs::read_link(&path).map_err(|e| format!("snapshot {}: {e}", path.display()))?;
            out.insert(
                key,
                Entry::Link(target.as_os_str().as_encoded_bytes().to_vec()),
            );
        } else if kind.is_file() {
            out.insert(
                key,
                Entry::File(
                    read_file(&path).map_err(|e| format!("snapshot {}: {e}", path.display()))?,
                ),
            );
        } else {
            return Err(format!(
                "snapshot {}: unsupported file type",
                path.display()
            ));
        }
    }
    Ok(())
}

fn link_roles_mirrors(snap: &mut Snap) {
    let keys: Vec<String> = snap
        .keys()
        .filter(|key| key.as_str() == "roles" || key.ends_with("/roles"))
        .cloned()
        .collect();
    for key in keys {
        let Some(prefix) = key.strip_suffix("roles") else {
            continue;
        };
        let run = format!("{prefix}run");
        let same = matches!(
            (snap.get(&key), snap.get(&run)),
            (Some(Entry::File(roles)), Some(Entry::File(run))) if roles == run
        );
        if same {
            snap.insert(key, Entry::Link(b"run".to_vec()));
        }
    }
}

pub fn snapshot(root: &Path, skip_git_internal: bool) -> Result<Snap, String> {
    let mut out = Snap::new();
    walk(root, root, &mut out, skip_git_internal)?;
    if cfg!(windows) {
        link_roles_mirrors(&mut out);
    }
    Ok(out)
}

pub fn delta(before: &Snap, after: &Snap) -> BTreeMap<String, Option<Entry>> {
    let mut out = BTreeMap::new();
    for (key, value) in after {
        match before.get(key) {
            Some(old) if old == value => {}
            _ => {
                out.insert(key.clone(), Some(value.clone()));
            }
        }
    }
    for key in before.keys() {
        if !after.contains_key(key) {
            out.insert(key.clone(), None);
        }
    }
    out
}
