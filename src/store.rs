mod review_write;

use crate::domain;
use crate::issue::{self, Issue, Status};
use std::fs;
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Place {
    Open,
    Closed,
}

impl Place {
    pub fn dir(self) -> &'static str {
        match self {
            Place::Open => "open",
            Place::Closed => "closed",
        }
    }

    pub fn of(status: Status) -> Place {
        if status.active() {
            Place::Open
        } else {
            Place::Closed
        }
    }

    pub fn other(self) -> Place {
        match self {
            Place::Open => Place::Closed,
            Place::Closed => Place::Open,
        }
    }
}

pub struct Loaded {
    pub issue: Issue,
    pub place: Place,
    pub path: PathBuf,
    pub text: String,
}

pub fn hash_of(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

const MOVE_MAGIC: &str = "BLT-MOVE-1";
const GITIGNORE: &str = "/.lock\n/.move\n.*.tmp-*\n";
const MEMORY_INIT: &str = "# Project Memory\n";
pub(crate) const GITATTRIBUTES_RULE: &str = "* text=auto eol=lf";
pub(crate) const GITATTRIBUTES_LEGACY_RULE: &str = "* text eol=lf";
const GITATTRIBUTES: &str = "* text=auto eol=lf\n";

fn split_line_ending(line: &[u8]) -> (&[u8], &[u8]) {
    let body = line
        .strip_suffix(b"\r\n")
        .or_else(|| line.strip_suffix(b"\n"))
        .unwrap_or(line);
    (body, &line[body.len()..])
}

pub(crate) fn gitattributes_has(bytes: &[u8], rule: &str) -> bool {
    bytes
        .split_inclusive(|&byte| byte == b'\n')
        .any(|line| split_line_ending(line).0 == rule.as_bytes())
}

fn update_gitattributes(bytes: &[u8]) -> Option<Vec<u8>> {
    if gitattributes_has(bytes, GITATTRIBUTES_LEGACY_RULE) {
        let mut repaired = Vec::with_capacity(bytes.len());
        for line in bytes.split_inclusive(|&byte| byte == b'\n') {
            let (body, ending) = split_line_ending(line);
            if body == GITATTRIBUTES_LEGACY_RULE.as_bytes() {
                repaired.extend_from_slice(GITATTRIBUTES_RULE.as_bytes());
                repaired.extend_from_slice(ending);
            } else {
                repaired.extend_from_slice(line);
            }
        }
        return Some(repaired);
    }
    if gitattributes_has(bytes, GITATTRIBUTES_RULE) {
        return None;
    }
    let mut repaired = bytes.to_vec();
    if !repaired.is_empty() && !repaired.ends_with(b"\n") {
        repaired.push(b'\n');
    }
    repaired.extend_from_slice(GITATTRIBUTES.as_bytes());
    Some(repaired)
}

pub(crate) fn diagnostic_path(path: &Path) -> &Path {
    path.ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == ".blt"))
        .and_then(|billet| billet.parent())
        .and_then(|root| path.strip_prefix(root).ok())
        .unwrap_or(path)
}

pub(crate) fn path_text(path: &Path) -> String {
    #[cfg(windows)]
    {
        path.to_string_lossy().replace('\\', "/")
    }
    #[cfg(not(windows))]
    {
        path.to_string_lossy().into_owned()
    }
}

pub(crate) fn metadata_cause(path: &Path, directory: bool) -> Result<Option<fs::Metadata>, String> {
    match fs::symlink_metadata(path) {
        Ok(m) if (if directory { m.is_dir() } else { m.is_file() }) => Ok(Some(m)),
        Ok(_) => Err(format!(
            "must be a real {} (not a symbolic link)",
            if directory {
                "directory"
            } else {
                "regular file"
            }
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot inspect: {e}")),
    }
}

pub(crate) fn metadata_of(path: &Path, directory: bool) -> Result<Option<fs::Metadata>, String> {
    metadata_cause(path, directory)
        .map_err(|e| format!("{}: {e}", path_text(diagnostic_path(path))))
}

pub(crate) fn has_crlf(path: &Path) -> Result<bool, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read: {e}"))?;
    Ok(bytes.windows(2).any(|pair| pair == b"\r\n"))
}

fn validate_registry(billet: &Path) -> Result<(), String> {
    if metadata_of(&billet.join("memory.md"), false)?.is_none() {
        return Err(format!(
            "partial .blt registry at {}; run `blt init` to repair",
            path_text(diagnostic_path(billet))
        ));
    }
    for place in [Place::Open, Place::Closed] {
        metadata_of(&billet.join(place.dir()), true)?;
    }
    Ok(())
}

fn registry_at(dir: &Path) -> Result<Option<PathBuf>, String> {
    let billet = dir.join(".blt");
    if metadata_of(&billet, true)?.is_none() {
        return Ok(None);
    }
    validate_registry(&billet)?;
    Ok(Some(billet))
}

fn ancestors(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut cur = Some(dir.to_path_buf());
    while let Some(d) = cur {
        out.push(d.clone());
        cur = d.parent().map(|p| p.to_path_buf());
    }
    out
}

#[derive(Debug)]
pub enum Linked {
    Main { worktree: PathBuf, main: PathBuf },
    Bare(PathBuf),
    Unlocated(PathBuf),
    Unlisted { worktree: PathBuf, main: PathBuf },
    GitFailure { dot_git: PathBuf, detail: String },
}

fn normalize(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push(component);
                }
            }
            other => out.push(other),
        }
    }
    out
}

fn git_path(cwd: &Path, text: &str) -> PathBuf {
    let path = Path::new(text);
    let path = if path.is_absolute() {
        normalize(path)
    } else {
        normalize(&cwd.join(path))
    };
    fs::canonicalize(&path).unwrap_or(path)
}

struct GitRun {
    status: std::process::ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn run_git(cwd: &Path, args: &[&str]) -> Result<GitRun, String> {
    let mut command = Command::new("git");
    command.args(args).current_dir(cwd);
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove(key);
        }
    }
    let output = command.output().map_err(|error| {
        format!(
            "cannot run `git {}` in {}: {error}",
            args.join(" "),
            path_text(cwd)
        )
    })?;
    Ok(GitRun {
        status: output.status,
        stdout: output.stdout,
        stderr: output.stderr,
    })
}

fn git_failed(cwd: &Path, args: &[&str], run: &GitRun) -> String {
    let stderr = String::from_utf8_lossy(&run.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&run.stdout).trim().to_string();
    let detail = if stderr.is_empty() { stdout } else { stderr };
    let detail = if detail.is_empty() {
        format!("exit status {}", run.status)
    } else {
        detail
    };
    format!(
        "`git {}` failed in {}: {detail}",
        args.join(" "),
        path_text(cwd)
    )
}

fn git_discovery(cwd: &Path, args: &[&str]) -> Result<String, String> {
    let run = run_git(cwd, args)?;
    if !run.status.success() {
        return Err(git_failed(cwd, args, &run));
    }
    let text = String::from_utf8(run.stdout)
        .map_err(|_| format!("`git {}` returned invalid UTF-8", args.join(" ")))?;
    let text = text.trim();
    if text.is_empty() {
        return Err(format!(
            "`git {}` returned no data in {}",
            args.join(" "),
            path_text(cwd)
        ));
    }
    Ok(text.to_string())
}

fn rev_parse_path(cwd: &Path, arg: &str) -> Result<String, String> {
    let args = ["rev-parse", arg];
    let run = run_git(cwd, &args)?;
    if !run.status.success() {
        return Err(git_failed(cwd, &args, &run));
    }
    let text = String::from_utf8(run.stdout)
        .map_err(|_| format!("`git {}` returned invalid UTF-8", args.join(" ")))?;
    let text = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(&text);
    if text.is_empty() {
        return Err(format!(
            "`git {}` returned no data in {}",
            args.join(" "),
            path_text(cwd)
        ));
    }
    Ok(text.to_string())
}

fn git_worktrees(cwd: &Path) -> Result<(String, char), String> {
    let z_args = ["worktree", "list", "--porcelain", "-z"];
    let run = run_git(cwd, &z_args)?;
    if run.status.success() {
        let text = String::from_utf8(run.stdout)
            .map_err(|_| format!("`git {}` returned invalid UTF-8", z_args.join(" ")))?;
        if text.is_empty() {
            return Err(format!(
                "`git {}` returned no data in {}",
                z_args.join(" "),
                path_text(cwd)
            ));
        }
        return Ok((text, '\0'));
    }
    if run.status.code() == Some(129) {
        let args = ["worktree", "list", "--porcelain"];
        return git_discovery(cwd, &args).map(|text| (text, '\n'));
    }
    Err(git_failed(cwd, &z_args, &run))
}

fn parse_worktrees(cwd: &Path, text: &str, sep: char) -> Result<Vec<(PathBuf, bool)>, String> {
    let mut entries = Vec::new();
    let mut current = None;
    let lines: Vec<&str> = if sep == '\0' {
        text.split('\0').collect()
    } else {
        text.lines().collect()
    };
    for line in lines {
        if let Some(path) = line.strip_prefix("worktree ") {
            if let Some(entry) = current.take() {
                entries.push(entry);
            }
            let path = if sep == '\0' { path } else { path.trim() };
            if path.is_empty() {
                return Err("Git returned an empty worktree path".to_string());
            }
            current = Some((git_path(cwd, path), false));
        } else if line == "bare" {
            let Some((_, bare)) = current.as_mut() else {
                return Err("Git returned a bare worktree without a path".to_string());
            };
            *bare = true;
        }
    }
    if let Some(entry) = current {
        entries.push(entry);
    }
    if entries.is_empty() {
        return Err("Git returned no worktree entries".to_string());
    }
    for (index, (path, _)) in entries.iter().enumerate() {
        if entries[..index].iter().any(|(other, _)| other == path) {
            return Err(format!(
                "Git returned duplicate worktree path {}",
                path_text(path)
            ));
        }
    }
    Ok(entries)
}

pub fn linked_worktree(cwd: &Path) -> Result<Option<Linked>, String> {
    let Some(worktree) = ancestors(cwd)
        .into_iter()
        .find(|dir| dir.join(".git").exists())
    else {
        return Ok(None);
    };
    let dot_git = worktree.join(".git");
    let metadata = fs::symlink_metadata(&dot_git)
        .map_err(|error| format!("cannot inspect {}: {error}", path_text(&dot_git)))?;
    if metadata.is_dir() {
        return Ok(None);
    }
    let failure = |detail: String| -> Result<Option<Linked>, String> {
        Ok(Some(Linked::GitFailure {
            dot_git: dot_git.clone(),
            detail,
        }))
    };
    let resolved = (|| -> Result<(String, String, String), String> {
        Ok((
            rev_parse_path(&worktree, "--show-toplevel")?,
            rev_parse_path(&worktree, "--git-dir")?,
            rev_parse_path(&worktree, "--git-common-dir")?,
        ))
    })();
    let (top, git_dir, common) = match resolved {
        Ok(values) => values,
        Err(detail) => return failure(detail),
    };
    let top = git_path(&worktree, &top);
    let git_dir = git_path(&worktree, &git_dir);
    let common = git_path(&worktree, &common);
    if git_dir == common {
        return Ok(None);
    }
    let worktrees = match git_worktrees(&worktree)
        .and_then(|(text, sep)| parse_worktrees(&worktree, &text, sep))
    {
        Ok(entries) => entries,
        Err(detail) => return failure(detail),
    };
    let (main, bare) = worktrees[0].clone();
    if bare {
        return Ok(Some(Linked::Bare(main)));
    }
    if git_path(&main, ".git") != common {
        return Ok(Some(Linked::Unlocated(main)));
    }
    match git_discovery(&main, &["rev-parse", "--is-bare-repository"]) {
        Ok(text) if text == "true" => return Ok(Some(Linked::Bare(main))),
        Ok(_) => {}
        Err(detail) => return failure(detail),
    }
    if !worktrees.iter().any(|(path, _)| path == &top) {
        return Ok(Some(Linked::Unlisted {
            worktree: top,
            main,
        }));
    }
    Ok(Some(Linked::Main {
        worktree: top,
        main,
    }))
}

fn unusable_worktree(linked: &Linked) -> Option<String> {
    let never = "blt never uses the branch's copy of .blt";
    match linked {
        Linked::Main { .. } => None,
        Linked::Bare(common) => Some(format!(
            "linked worktree belongs to bare repository {}; it has no main checkout; {never}",
            path_text(common)
        )),
        Linked::Unlocated(listed) => Some(format!(
            "cannot locate main checkout: Git lists {} as main worktree, but it is not a checkout; {never}",
            path_text(listed)
        )),
        Linked::Unlisted { worktree, main } => Some(format!(
            "main checkout {} does not list linked worktree {}; run `git worktree repair` in this linked worktree; {never}",
            path_text(main),
            path_text(worktree)
        )),
        Linked::GitFailure { dot_git, detail } => Some(format!(
            "Git cannot resolve {}: {detail}; blt does not use a registry past this .git file",
            path_text(dot_git)
        )),
    }
}

fn discover_linked(cwd: &Path, linked: Linked) -> Result<PathBuf, String> {
    if let Some(reason) = unusable_worktree(&linked) {
        return Err(match linked {
            Linked::Unlocated(_) => format!(
                "{reason}; set {DIR_VARIABLE} to the registry's .blt directory to use it from here"
            ),
            _ => reason,
        });
    }
    let Linked::Main { worktree, main } = linked else {
        unreachable!("only a worktree with a main checkout is usable");
    };
    let relative = cwd.strip_prefix(&worktree).unwrap_or(Path::new(""));
    let mut chain = Vec::new();
    for dir in ancestors(&main.join(relative)) {
        let reached = dir == main;
        chain.push(dir);
        if reached {
            break;
        }
    }
    let outside_main_only_repository = chain
        .iter()
        .rposition(|dir| dir != &main && dir.join(".git").exists())
        .map_or(0, |index| index + 1);
    for dir in &chain[outside_main_only_repository..] {
        let billet = dir.join(".blt");
        if metadata_of(&billet, true)?.is_some() {
            return Ok(billet);
        }
    }
    Err(format!(
        "no .blt registry in main checkout {}; linked worktrees use it, never the branch's copy",
        path_text(&main)
    ))
}

pub fn refuse_init_in_worktree(cwd: &Path) -> Result<(), String> {
    match linked_worktree(cwd)? {
        None => Ok(()),
        Some(Linked::Main { main, .. }) => Err(format!(
            "cannot init in linked worktree; use main checkout {}\nNext: cd {} && blt init",
            path_text(&main),
            shell_quote(&path_text(&main))
        )),
        Some(Linked::Bare(common)) => Err(format!(
            "cannot init in linked worktree of bare repository {}; it has no main checkout\nNext: run `blt init` in a non-bare clone",
            path_text(&common)
        )),
        Some(Linked::GitFailure { dot_git, detail }) => Err(format!(
            "cannot init: Git cannot resolve {}: {detail}\nNext: run `blt init` after Git can resolve {}",
            path_text(&dot_git),
            path_text(&dot_git)
        )),
        Some(linked) => Err(format!(
            "cannot init in linked worktree: {}\nNext: run `blt init` in the main checkout",
            unusable_worktree(&linked).unwrap_or_default()
        )),
    }
}

fn shell_quote(text: &str) -> String {
    if !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | ':' | '\\'))
    {
        text.to_string()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

pub fn redirected_from(cwd: &Path) -> Option<PathBuf> {
    match linked_worktree(cwd) {
        Ok(Some(Linked::Main { main, .. })) => Some(main),
        _ => None,
    }
}

pub const DIR_VARIABLE: &str = "BLT_DIR";

pub fn dir_variable() -> Option<std::ffi::OsString> {
    std::env::var_os(DIR_VARIABLE).filter(|value| !value.is_empty())
}

#[cfg(unix)]
fn resolve_os(path: &Path) -> io::Result<PathBuf> {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out = fs::canonicalize(&out)?;
                out.pop();
            }
            other => out.push(other),
        }
    }
    Ok(out)
}

#[cfg(not(unix))]
fn resolve_os(path: &Path) -> io::Result<PathBuf> {
    Ok(normalize(path))
}

fn named_registry(cwd: &Path, value: &std::ffi::OsStr) -> Result<PathBuf, String> {
    let given = Path::new(value);
    let refuse = |why: String| {
        Err(format!(
            "{DIR_VARIABLE}={} {why}; {DIR_VARIABLE} must name an existing registry .blt directory or be unset",
            path_text(given)
        ))
    };
    let joined = cwd.join(given);
    let billet = match resolve_os(&joined) {
        Ok(path) => path,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return refuse(format!(
                "names {}, which does not exist",
                path_text(&joined)
            ));
        }
        Err(e) => return refuse(format!("names {}: cannot resolve: {e}", path_text(&joined))),
    };
    if billet.file_name().is_none_or(|name| name != ".blt") {
        if fs::symlink_metadata(billet.join(".blt")).is_ok_and(|m| m.is_dir()) {
            return refuse(format!(
                "names the directory that holds the registry, not the registry; set it to {}",
                path_text(&billet.join(".blt"))
            ));
        }
        return refuse("does not name a .blt directory".to_string());
    }
    match metadata_cause(&billet, true) {
        Ok(Some(_)) => {}
        Ok(None) => {
            return refuse(format!(
                "names {}, which does not exist",
                path_text(&billet)
            ));
        }
        Err(cause) => return refuse(format!("names {}: {cause}", path_text(&billet))),
    }
    if let Err(cause) = validate_registry(&billet) {
        return refuse(format!("does not name a valid registry: {cause}"));
    }
    Ok(billet)
}

pub(crate) fn discover_raw(cwd: &Path) -> Result<PathBuf, String> {
    if let Some(value) = dir_variable() {
        return named_registry(cwd, &value);
    }
    if let Some(linked) = linked_worktree(cwd)? {
        return discover_linked(cwd, linked);
    }
    for dir in ancestors(cwd) {
        let billet = dir.join(".blt");
        if metadata_of(&billet, true)?.is_some() {
            return Ok(billet);
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    Err("no .blt registry found; run `blt init` in the project root".to_string())
}

pub fn discover(cwd: &Path) -> Result<PathBuf, String> {
    let billet = discover_raw(cwd)?;
    validate_registry(&billet)?;
    Ok(billet)
}

fn validate_children(billet: &Path) -> Result<(), String> {
    for place in [Place::Open, Place::Closed] {
        metadata_of(&billet.join(place.dir()), true)?;
    }
    metadata_of(&billet.join(".gitignore"), false)?;
    metadata_of(&billet.join(".gitattributes"), false)?;
    metadata_of(&billet.join("memory.md"), false)?;
    metadata_of(&billet.join(crate::config::FILE), false)?;
    Ok(())
}

pub fn init(cwd: &Path, prefix: Option<&str>) -> Result<bool, String> {
    if let Some(prefix) = prefix
        && !crate::issue::valid_prefix(prefix)
    {
        return Err(format!(
            "invalid prefix {prefix:?}; {}",
            crate::config::PREFIX_RULE
        ));
    }
    let billet = cwd.join(".blt");
    if metadata_of(&billet, true)?.is_some() {
        validate_children(&billet)?;
    } else {
        if !cwd.join(".git").exists() {
            for dir in ancestors(cwd).into_iter().skip(1) {
                if registry_at(&dir)?.is_some() {
                    return Err(format!(
                        "will not nest .blt under existing registry at {}",
                        path_text(&dir.join(".blt"))
                    ));
                }
                if dir.join(".git").exists() {
                    break;
                }
            }
        }
        match fs::create_dir(&billet) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                validate_children(&billet)?;
            }
            Err(e) => {
                return Err(format!(
                    "create {}: {e}",
                    path_text(diagnostic_path(&billet))
                ));
            }
        }
    }
    let _file = exclusive_lock(&billet)?;
    validate_children(&billet)?;
    let mut created = false;
    for place in [Place::Open, Place::Closed] {
        let dir = billet.join(place.dir());
        match fs::create_dir(&dir) {
            Ok(()) => created = true,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(format!("create {}: {e}", path_text(diagnostic_path(&dir))));
            }
        }
    }
    if metadata_of(&billet.join(".gitignore"), false)?.is_none() {
        atomic_write(&billet.join(".gitignore"), GITIGNORE.as_bytes())?;
        created = true;
    }
    let gitattributes = billet.join(".gitattributes");
    if metadata_of(&gitattributes, false)?.is_none() {
        atomic_write(&gitattributes, GITATTRIBUTES.as_bytes())?;
        created = true;
    } else {
        let bytes =
            fs::read(&gitattributes).map_err(|e| format!("read .blt/.gitattributes: {e}"))?;
        if let Some(repaired) = update_gitattributes(&bytes) {
            atomic_write(&gitattributes, &repaired)?;
            created = true;
        }
    }
    if metadata_of(&billet.join("memory.md"), false)?.is_none() {
        atomic_write(&billet.join("memory.md"), MEMORY_INIT.as_bytes())?;
        created = true;
    }
    let config_path = billet.join(crate::config::FILE);
    if metadata_of(&config_path, false)?.is_none() {
        let prefix = prefix.unwrap_or(crate::config::DEFAULT_PREFIX);
        atomic_write(&config_path, crate::config::render(prefix).as_bytes())?;
        created = true;
    } else if let Some(prefix) = prefix {
        let current = crate::config::load(&billet)?;
        if current.prefix != prefix {
            return Err(format!(
                "this registry uses prefix {:?}; edit .blt/config.json to change it",
                current.prefix
            ));
        }
    }
    Ok(created)
}

#[cfg(not(windows))]
fn sync_dir(dir: &Path) -> Result<(), String> {
    fs::File::open(dir)
        .and_then(|f| f.sync_all())
        .map_err(|e| format!("sync {}: {e}", path_text(diagnostic_path(dir))))
}

#[cfg(windows)]
fn sync_dir(_: &Path) -> Result<(), String> {
    Ok(())
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or("no parent directory")?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("bad file name")?;
    #[cfg(unix)]
    let permissions = metadata_of(path, false)?.map(|m| m.permissions().mode() & 0o777);
    #[cfg(unix)]
    let private = name == ".move" || name == review_write::JOURNAL;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if permissions.is_some() || private {
        options.mode(0o600);
    }
    for attempt in 0..16u32 {
        let tmp = dir.join(format!(".{name}.tmp-{}-{attempt}", std::process::id()));
        let mut f = match options.open(&tmp) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "create temp for {}: {e}",
                    path_text(diagnostic_path(path))
                ));
            }
        };
        let write_result = f.write_all(bytes);
        #[cfg(unix)]
        let write_result = write_result.and_then(|()| match permissions {
            Some(mode) if !private => f.set_permissions(fs::Permissions::from_mode(mode)),
            _ => Ok(()),
        });
        let write_result = write_result.and_then(|()| f.sync_all());
        if let Err(e) = write_result {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return Err(format!("write {}: {e}", path_text(diagnostic_path(path))));
        }
        if let Err(e) = fs::rename(&tmp, path) {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return Err(format!("rename {}: {e}", path_text(diagnostic_path(path))));
        }
        return sync_dir(dir);
    }
    Err(format!(
        "could not create temp file for {}",
        path_text(diagnostic_path(path))
    ))
}

pub struct Lock {
    pub billet: PathBuf,
    _file: fs::File,
}

fn open_lock(options: &fs::OpenOptions, path: &Path) -> io::Result<fs::File> {
    #[cfg(windows)]
    for _ in 0..50 {
        match options.open(path) {
            Err(e) if e.raw_os_error() == Some(32) => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            other => return other,
        }
    }
    options.open(path)
}

fn exclusive_lock(billet: &Path) -> Result<fs::File, String> {
    let path = billet.join(".lock");
    metadata_of(&path, false)?;
    let file = open_lock(
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false),
        &path,
    )
    .map_err(|e| format!("open lock: {e}"))?;
    file.lock().map_err(|e| format!("acquire lock: {e}"))?;
    Ok(file)
}

pub fn lock(billet: &Path) -> Result<Lock, String> {
    let file = exclusive_lock(billet)?;
    recover(billet)?;
    Ok(Lock {
        billet: billet.to_path_buf(),
        _file: file,
    })
}

fn optional_read_lock(billet: &Path) -> Result<Option<fs::File>, String> {
    let path = billet.join(".lock");
    if metadata_of(&path, false)?.is_none() {
        return Ok(None);
    }
    match open_lock(fs::OpenOptions::new().read(true), &path) {
        Ok(f) => Ok(Some(f)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("open lock: {e}")),
    }
}

fn move_present(billet: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(billet.join(".move")) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!(
            "inspect {}: {e}",
            path_text(diagnostic_path(&billet.join(".move")))
        )),
    }
}

fn pending_write(billet: &Path) -> Result<bool, String> {
    Ok(move_present(billet)? || review_write::pending(billet)?)
}

#[derive(Clone, Copy)]
pub(crate) enum Recovery {
    Allow,
    ReportOnly,
}

pub(crate) fn with_read<T>(
    billet: &Path,
    recovery: Recovery,
    mut read: impl FnMut() -> T,
) -> Result<T, String> {
    loop {
        match optional_read_lock(billet)? {
            Some(file) => {
                file.lock_shared()
                    .map_err(|e| format!("acquire shared lock: {e}"))?;
                if matches!(recovery, Recovery::Allow) && pending_write(billet)? {
                    let move_pending = move_present(billet).unwrap_or(false);
                    file.unlock()
                        .map_err(|e| format!("release shared lock: {e}"))?;
                    file.lock()
                        .map_err(|e| format!("acquire lock for pending write: {e}"))?;
                    recover(billet).map_err(|e| {
                        if move_pending {
                            format!("cannot recover pending .blt/.move: {e}; recovery needs a writable registry; inspect it with `blt check`")
                        } else {
                            format!("cannot recover a pending .blt write: {e}; fix the save error and run a write command where .blt is writable")
                        }
                    })?;
                }
                return Ok(read());
            }
            None => {
                let move_pending = move_present(billet).unwrap_or(false);
                let pending = pending_write(billet);
                let result = match pending {
                    Err(e) => Err(e),
                    Ok(true) if matches!(recovery, Recovery::Allow) => Err(if move_pending {
                        ".blt/.move is pending but has no lock; inspect it with `blt check`, then run a write command where .blt is writable"
                                .to_string()
                    } else {
                        "a pending .blt write has no lock; fix the save error and run a write command where .blt is writable"
                                .to_string()
                    }),
                    _ => Ok(read()),
                };
                if metadata_of(&billet.join(".lock"), false)?.is_some() {
                    continue;
                }
                return result;
            }
        }
    }
}

fn read_opt(path: &Path) -> Result<Option<Vec<u8>>, String> {
    if metadata_cause(path, false)?.is_none() {
        return Ok(None);
    }
    fs::read(path)
        .map(Some)
        .map_err(|e| format!("cannot read: {e}"))
}

fn parse_journal(raw: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
    let text = std::str::from_utf8(raw).map_err(|_| "corrupt move journal".to_string())?;
    let rest = text
        .strip_prefix(MOVE_MAGIC)
        .and_then(|r| r.strip_prefix('\n'))
        .ok_or("corrupt move journal magic")?;
    let (old_len, rest) = rest.split_once('\n').ok_or("corrupt move journal")?;
    let (new_len, rest) = rest.split_once('\n').ok_or("corrupt move journal")?;
    let old_len: usize = old_len.parse().map_err(|_| "corrupt move journal")?;
    let new_len: usize = new_len.parse().map_err(|_| "corrupt move journal")?;
    let bytes = rest.as_bytes();
    if old_len.checked_add(new_len) != Some(bytes.len()) {
        return Err("corrupt move journal lengths".to_string());
    }
    Ok((bytes[..old_len].to_vec(), bytes[old_len..].to_vec()))
}

struct MovePlan {
    old: Vec<u8>,
    new: Vec<u8>,
    id: String,
    src: PathBuf,
    dst: PathBuf,
}

fn pending_move(billet: &Path) -> Result<Option<MovePlan>, String> {
    let mp = billet.join(".move");
    let Some(raw) = read_opt(&mp)? else {
        return Ok(None);
    };
    let (old, new) = parse_journal(&raw)?;
    let old_text = String::from_utf8(old.clone()).map_err(|_| "corrupt move journal")?;
    let new_text = String::from_utf8(new.clone()).map_err(|_| "corrupt move journal")?;
    let old_issue = issue::decode(&old_text).map_err(|e| format!("move journal: {e}"))?;
    let new_issue = issue::decode(&new_text).map_err(|e| format!("move journal: {e}"))?;
    if old_issue.id != new_issue.id {
        return Err(format!(
            "move journal id mismatch {} vs {}",
            old_issue.id, new_issue.id
        ));
    }
    if old_issue.status.active() == new_issue.status.active() {
        return Err("move journal without status crossing".to_string());
    }
    for place in [Place::Open, Place::Closed] {
        metadata_of(&billet.join(place.dir()), true)?;
    }
    let id = old_issue.id;
    let src = billet
        .join(Place::of(old_issue.status).dir())
        .join(format!("{id}.md"));
    let dst = billet
        .join(Place::of(new_issue.status).dir())
        .join(format!("{id}.md"));
    Ok(Some(MovePlan {
        old,
        new,
        id,
        src,
        dst,
    }))
}

enum MoveStep {
    Rename,
    Rewrite,
    Remove,
}

fn move_step(plan: &MovePlan) -> Result<MoveStep, String> {
    let src_b = read_opt(&plan.src)
        .map_err(|e| format!("{}: {e}", path_text(diagnostic_path(&plan.src))))?;
    let dst_b = read_opt(&plan.dst)
        .map_err(|e| format!("{}: {e}", path_text(diagnostic_path(&plan.dst))))?;
    match (src_b.as_deref(), dst_b.as_deref()) {
        (Some(s), None) if s == plan.old.as_slice() => Ok(MoveStep::Rename),
        (None, Some(d)) if d == plan.old.as_slice() => Ok(MoveStep::Rewrite),
        (None, Some(d)) if d == plan.new.as_slice() => Ok(MoveStep::Remove),
        _ => Err(format!("move journal for {} does not match files", plan.id)),
    }
}

fn recover_move(billet: &Path) -> Result<(), String> {
    let Some(plan) = pending_move(billet)? else {
        return Ok(());
    };
    let mp = billet.join(".move");
    let src_dir = plan.src.parent().unwrap().to_path_buf();
    let dst_dir = plan.dst.parent().unwrap().to_path_buf();
    loop {
        match move_step(&plan).map_err(|e| format!("{e}; inspect with `blt check`"))? {
            MoveStep::Rename => {
                fs::rename(&plan.src, &plan.dst)
                    .map_err(|e| format!("recover move {}: {e}", plan.id))?;
                sync_dir(&src_dir)?;
                sync_dir(&dst_dir)?;
            }
            MoveStep::Rewrite => {
                atomic_write(&plan.dst, &plan.new)?;
            }
            MoveStep::Remove => {
                fs::remove_file(&mp).map_err(|e| format!("remove move journal: {e}"))?;
                sync_dir(billet)?;
                return Ok(());
            }
        }
    }
}

fn recover(billet: &Path) -> Result<(), String> {
    recover_move(billet)?;
    review_write::recover(billet).map(|_| ())
}

pub(crate) fn inspect_move(billet: &Path) -> Result<Option<String>, String> {
    match pending_move(billet)? {
        None => Ok(None),
        Some(plan) => {
            move_step(&plan)?;
            Ok(Some(plan.id))
        }
    }
}

pub(crate) fn read_issue_file(path: &Path) -> Result<(Issue, String), String> {
    if metadata_cause(path, false)?.is_none() {
        return Err("file not found".to_string());
    }
    let bytes = fs::read(path).map_err(|e| format!("cannot read issue: {e}"))?;
    if bytes.windows(2).any(|pair| pair == b"\r\n") {
        return Err("CRLF line endings".to_string());
    }
    let text = String::from_utf8(bytes).map_err(|_| "cannot read issue: invalid UTF-8")?;
    let issue = issue::decode(&text)?;
    Ok((issue, text))
}

fn load_file(place: Place, path: PathBuf) -> Result<Loaded, String> {
    let rel = path_text(diagnostic_path(&path)).to_string();
    let (issue, text) = read_issue_file(&path).map_err(|e| format!("{rel}: {e}"))?;
    let want_name = format!("{}.md", issue.id);
    if path.file_name().and_then(|n| n.to_str()) != Some(want_name.as_str()) {
        return Err(format!(
            "{rel}: file name does not match issue key {}",
            issue.id
        ));
    }
    if Place::of(issue.status) != place {
        return Err(format!(
            "{rel}: status {} does not belong in {}/",
            issue.status.as_str(),
            place.dir()
        ));
    }
    Ok(Loaded {
        issue,
        place,
        path,
        text,
    })
}

pub fn load_place(billet: &Path, place: Place) -> Result<Vec<Loaded>, String> {
    let dir = billet.join(place.dir());
    let mut out = Vec::new();
    let rd = match fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(out),
        Err(e) => {
            return Err(format!("read {}: {e}", path_text(diagnostic_path(&dir))));
        }
    };
    for ent in rd {
        let ent = ent.map_err(|e| e.to_string())?;
        let name = ent.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') || !name.ends_with(".md") {
            continue;
        }
        out.push(load_file(place, ent.path())?);
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

pub fn load_all(billet: &Path) -> Result<Vec<Loaded>, String> {
    let mut all = load_place(billet, Place::Open)?;
    all.extend(load_place(billet, Place::Closed)?);
    let mut seen = std::collections::HashSet::new();
    for l in &all {
        if !seen.insert(l.issue.id.as_str()) {
            return Err(format!("duplicate issue key {}", l.issue.id));
        }
    }
    Ok(all)
}

pub fn find(billet: &Path, id: &str) -> Result<Option<Loaded>, String> {
    let mut found: Option<Loaded> = None;
    for place in [Place::Open, Place::Closed] {
        let path = billet.join(place.dir()).join(format!("{id}.md"));
        if metadata_of(&path, false)?.is_none() {
            continue;
        }
        let l = load_file(place, path)?;
        if l.issue.id != id {
            continue;
        }
        if found.is_some() {
            return Err(format!("duplicate issue key {id}"));
        }
        found = Some(l);
    }
    Ok(found)
}

pub fn exists(billet: &Path, id: &str) -> bool {
    [Place::Open, Place::Closed]
        .iter()
        .any(|p| fs::symlink_metadata(billet.join(p.dir()).join(format!("{id}.md"))).is_ok())
}

fn ensure_consistent(loaded: &Loaded) -> Result<(), String> {
    if let Some((problem, _)) = domain::field_problems(&loaded.issue).first() {
        return Err(format!(
            "{}: {problem}; run `blt check`",
            path_text(diagnostic_path(&loaded.path))
        ));
    }
    Ok(())
}

pub fn write_issue(loaded: &Loaded, issue: &Issue) -> Result<(), String> {
    ensure_consistent(loaded)?;
    let text = issue::encode(issue)?;
    atomic_write(&loaded.path, text.as_bytes())
}

pub fn write_new(billet: &Path, issue: &Issue) -> Result<PathBuf, String> {
    let place = Place::of(issue.status);
    let dir = billet.join(place.dir());
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.md", issue.id));
    if metadata_of(&path, false)?.is_some() {
        return Err(format!(
            "issue file {} already exists",
            path_text(diagnostic_path(&path))
        ));
    }
    let text = issue::encode(issue)?;
    atomic_write(&path, text.as_bytes())?;
    Ok(path)
}

#[doc(hidden)]
pub fn review_pending(billet: &Path) -> Result<bool, String> {
    review_write::pending(billet)
}

#[doc(hidden)]
pub fn recover_acceptance(billet: &Path, key: &str) -> Result<Option<String>, String> {
    let _file = exclusive_lock(billet)?;
    review_write::recover_for(billet, Some(key))
}

#[doc(hidden)]
pub fn lock_for_acceptance(billet: &Path) -> Result<Lock, String> {
    let file = exclusive_lock(billet)?;
    Ok(Lock {
        billet: billet.to_path_buf(),
        _file: file,
    })
}

#[doc(hidden)]
pub fn write_acceptance(
    lock: &Lock,
    loaded: &Loaded,
    saved: &Issue,
    round: u64,
    handoff: Option<&[u8]>,
    decision: Option<&[u8]>,
    old_decision: Option<&[u8]>,
) -> Result<(), String> {
    if pending_write(&lock.billet)? {
        return Err("another registry write is pending".to_string());
    }
    review_write::write(
        &lock.billet,
        loaded,
        saved,
        round,
        handoff,
        decision,
        old_decision,
    )
}

pub fn move_issue(billet: &Path, loaded: &Loaded, new_issue: &Issue) -> Result<(), String> {
    ensure_consistent(loaded)?;
    let dst_dir = billet.join(loaded.place.other().dir());
    fs::create_dir_all(&dst_dir).map_err(|e| e.to_string())?;
    let dst = dst_dir.join(format!("{}.md", loaded.issue.id));
    if metadata_of(&dst, false)?.is_some() {
        return Err(format!(
            "destination {} already exists",
            path_text(diagnostic_path(&dst))
        ));
    }
    let new_text = issue::encode(new_issue)?;
    let mut journal = String::from(MOVE_MAGIC);
    journal.push('\n');
    journal.push_str(&loaded.text.len().to_string());
    journal.push('\n');
    journal.push_str(&new_text.len().to_string());
    journal.push('\n');
    journal.push_str(&loaded.text);
    journal.push_str(&new_text);
    atomic_write(&billet.join(".move"), journal.as_bytes())?;
    recover(billet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Scratch(PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
    }

    fn scratch(name: &str) -> Scratch {
        static N: AtomicUsize = AtomicUsize::new(0);
        let base = std::env::temp_dir().join("billet-tests");
        fs::create_dir_all(&base).unwrap();
        let p = base.join(format!(
            "{name}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir(&p).unwrap();
        Scratch(p)
    }

    #[test]
    fn read_rechecks_lock_created_mid_read() {
        let root = scratch("readrecheck");
        let billet = root.join(".blt");
        fs::create_dir(&billet).unwrap();
        fs::create_dir(billet.join("open")).unwrap();
        let calls = AtomicUsize::new(0);
        let observed = with_read(&billet, Recovery::Allow, || {
            let n = fs::read_dir(&billet).unwrap().count();
            if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                drop(exclusive_lock(&billet).unwrap());
            }
            n
        })
        .unwrap();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "read must retry under the new lock"
        );
        assert_eq!(observed, 2, "second attempt sees open/ plus .lock");

        let calls = AtomicUsize::new(0);
        fs::remove_file(billet.join(".lock")).unwrap();
        let observed: Result<usize, String> = with_read(&billet, Recovery::Allow, || {
            if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                drop(exclusive_lock(&billet).unwrap());
                return Err("first attempt failed".to_string());
            }
            Ok(fs::read_dir(&billet).unwrap().count())
        })
        .unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(observed.unwrap(), 2);
    }

    #[test]
    fn read_retries_and_recovers_move_staged_mid_read() {
        let root = scratch("readmove");
        let billet = root.join(".blt");
        fs::create_dir(&billet).unwrap();
        fs::create_dir(billet.join("open")).unwrap();
        fs::create_dir(billet.join("closed")).unwrap();
        let old = "---\nid: \"1aaaaa\"\nnumber: 1\ntitle: \"T\"\nstatus: open\npriority: 2\n\
            depends_on: []\nassignee: null\ndefer_until: null\ncreated_at: null\n\
            updated_at: null\nclosed_at: null\nrelease: null\nclaim_id: null\n---\n\n## History\n\n## Notes\n\n";
        let new = old.replace("status: open", "status: closed");
        fs::write(billet.join("open/1aaaaa.md"), old).unwrap();

        let calls = AtomicUsize::new(0);
        let observed: Result<crate::issue::Status, String> =
            with_read(&billet, Recovery::Allow, || {
                if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                    let guard = exclusive_lock(&billet).unwrap();
                    let mut journal = String::from(MOVE_MAGIC);
                    journal.push('\n');
                    journal.push_str(&old.len().to_string());
                    journal.push('\n');
                    journal.push_str(&new.len().to_string());
                    journal.push('\n');
                    journal.push_str(old);
                    journal.push_str(&new);
                    fs::write(billet.join(".move"), journal).unwrap();
                    fs::rename(
                        billet.join("open/1aaaaa.md"),
                        billet.join("closed/1aaaaa.md"),
                    )
                    .unwrap();
                    drop(guard);
                }
                let loaded = find(&billet, "1aaaaa")?
                    .ok_or_else(|| "issue vanished mid-move".to_string())?;
                if Place::of(loaded.issue.status) != loaded.place {
                    return Err(format!(
                        "mismatched in-between state: status {} in {}/",
                        loaded.issue.status.as_str(),
                        loaded.place.dir()
                    ));
                }
                Ok(loaded.issue.status)
            })
            .unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(observed.unwrap(), crate::issue::Status::Closed);
        assert!(
            !billet.join(".move").exists(),
            "recovery removed the journal"
        );
        assert!(billet.join("closed/1aaaaa.md").is_file());
        assert!(!billet.join("open/1aaaaa.md").exists());
    }

    #[test]
    fn gitattributes_update_and_matching_rules() {
        for (input, want_new, want_old, want_update) in [
            ("* text=auto eol=lf\n", true, false, None),
            ("* text=auto eol=lf\r\n", true, false, None),
            ("* text=auto eol=lf", true, false, None),
            (
                "*.png binary\n* text=auto eol=lf\n*.svg text\n",
                true,
                false,
                None,
            ),
            ("* text eol=lf\n", false, true, Some("* text=auto eol=lf\n")),
            (
                "* text eol=lf\r\n",
                false,
                true,
                Some("* text=auto eol=lf\r\n"),
            ),
            ("* text eol=lf", false, true, Some("* text=auto eol=lf")),
            (
                "# head\n*.png binary\n* text eol=lf\n*.svg text\n",
                false,
                true,
                Some("# head\n*.png binary\n* text=auto eol=lf\n*.svg text\n"),
            ),
            (
                "*.png binary\n* text eol=lf\n# mid\n* text eol=lf\r\n",
                false,
                true,
                Some("*.png binary\n* text=auto eol=lf\n# mid\n* text=auto eol=lf\r\n"),
            ),
            (
                "*.png binary\n* text=auto eol=lf\n* text eol=lf\n*.svg text\n",
                true,
                true,
                Some("*.png binary\n* text=auto eol=lf\n* text=auto eol=lf\n*.svg text\n"),
            ),
            (
                "*.png binary\n* text eol=lf\n* text=auto eol=lf\n*.svg text\n",
                true,
                true,
                Some("*.png binary\n* text=auto eol=lf\n* text=auto eol=lf\n*.svg text\n"),
            ),
            (
                "* text eol=lf \n# * text eol=lf\n*.md text eol=lf\n* text\n",
                false,
                false,
                Some(
                    "* text eol=lf \n# * text eol=lf\n*.md text eol=lf\n* text\n* text=auto eol=lf\n",
                ),
            ),
            ("", false, false, Some("* text=auto eol=lf\n")),
            (
                "*.bin binary",
                false,
                false,
                Some("*.bin binary\n* text=auto eol=lf\n"),
            ),
        ] {
            assert_eq!(
                gitattributes_has(input.as_bytes(), GITATTRIBUTES_RULE),
                want_new,
                "new rule match for {input:?}"
            );
            assert_eq!(
                gitattributes_has(input.as_bytes(), GITATTRIBUTES_LEGACY_RULE),
                want_old,
                "old rule match for {input:?}"
            );
            assert_eq!(
                update_gitattributes(input.as_bytes()).as_deref(),
                want_update.map(str::as_bytes),
                "update for {input:?}"
            );
        }
    }
}
