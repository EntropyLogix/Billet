use super::{R, Setup, cat, deny_lines, dirname, exists, fsp, is_dir, name_ok, temp_name};
use crate::path_bytes;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

static PAIR_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(super) enum Failed {
    At(Vec<u8>),
    Make(Vec<Vec<u8>>),
    Journal(AtPath),
    Undo(Recovery),
}

type PathBytes = Vec<u8>;
type FileIdentity = (u64, Vec<u8>);
type WritePlan = (PathBytes, PathBytes, Option<PathBytes>);
type Manifest = (
    PathBytes,
    Vec<WritePlan>,
    Vec<(PathBytes, PathBytes)>,
    Vec<PathBytes>,
    Option<PathBytes>,
);
type ExtendedManifest = (
    PathBytes,
    Vec<WritePlan>,
    Vec<(PathBytes, PathBytes)>,
    Vec<PathBytes>,
    Option<PathBytes>,
    Vec<(PathBytes, PathBytes)>,
    Vec<PathBytes>,
);
type NewManifest<T> = (
    PathBytes,
    Vec<WritePlan>,
    Vec<(PathBytes, PathBytes)>,
    Vec<PathBytes>,
    Option<PathBytes>,
    Vec<(PathBytes, PathBytes)>,
    Vec<PathBytes>,
    T,
);
type PairRecord = (String, PathBytes, bool);
type PairManifest = (
    PathBytes,
    Vec<WritePlan>,
    Vec<(PathBytes, PathBytes)>,
    Vec<PathBytes>,
    Option<PathBytes>,
    Vec<(PathBytes, PathBytes)>,
    Vec<PathBytes>,
    (BTreeSet<PathBytes>, String, Vec<(PathBytes, FileIdentity)>),
    PairRecord,
);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pair {
    id: String,
    peer: PathBytes,
    primary: bool,
}

pub(super) struct AtPath {
    pub(super) path: PathBuf,
    pub(super) error: io::Error,
    pub(super) stale: bool,
}

fn at_path(path: &Path) -> impl FnOnce(io::Error) -> AtPath + '_ {
    |error| AtPath {
        path: path.to_owned(),
        error,
        stale: false,
    }
}

fn stale_path(path: &Path) -> AtPath {
    AtPath {
        path: path.to_owned(),
        error: io::Error::other("the locked directory was replaced"),
        stale: true,
    }
}

pub(super) struct Recovery {
    pub(super) journal: PathBuf,
    pub(super) failure: AtPath,
}

fn journal(path: &Path) -> impl FnOnce(io::Error) -> Recovery + '_ {
    |error| Recovery {
        journal: path.to_owned(),
        failure: at_path(path)(error),
    }
}

fn journal_at(path: &Path) -> impl FnOnce(io::Error) -> Failed + '_ {
    |error| Failed::Journal(at_path(path)(error))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NewFiles {
    Staged,
    Sealed,
    Created,
    Marked,
    Linked,
    None,
}

struct Plan {
    notes: PathBytes,
    writes: Vec<WritePlan>,
    moves: Vec<(PathBytes, PathBytes)>,
    dirs: Vec<PathBytes>,
    removals: Vec<(PathBytes, PathBytes)>,
    prune: Vec<PathBytes>,
    loop_file: Option<PathBytes>,
    new_writes: BTreeSet<PathBytes>,
    new_ids: BTreeMap<PathBytes, FileIdentity>,
    made: BTreeSet<PathBytes>,
    new_files: NewFiles,
    pair: Option<Pair>,
}

fn manifest_bytes(plan: &Plan) -> Vec<u8> {
    if let Some(pair) = &plan.pair {
        let phase = match plan.new_files {
            NewFiles::Sealed => "sealed",
            _ => "staged",
        };
        let ids = plan
            .new_ids
            .iter()
            .map(|(target, id)| (target.clone(), id.clone()))
            .collect::<Vec<_>>();
        serde_json::to_vec(&(
            &plan.notes,
            &plan.writes,
            &plan.moves,
            &plan.dirs,
            &plan.loop_file,
            &plan.removals,
            &plan.prune,
            (&plan.new_writes, phase, ids),
            (&pair.id, &pair.peer, pair.primary),
        ))
        .expect("manifest is serializable")
    } else if !plan.new_writes.is_empty() {
        let phase = match plan.new_files {
            NewFiles::Sealed => "sealed",
            _ => "staged",
        };
        let ids = plan
            .new_ids
            .iter()
            .map(|(target, id)| (target.clone(), id.clone()))
            .collect::<Vec<_>>();
        serde_json::to_vec(&(
            &plan.notes,
            &plan.writes,
            &plan.moves,
            &plan.dirs,
            &plan.loop_file,
            &plan.removals,
            &plan.prune,
            (&plan.new_writes, phase, ids),
        ))
        .expect("manifest is serializable")
    } else if plan.removals.is_empty() && plan.prune.is_empty() {
        serde_json::to_vec(&(
            &plan.notes,
            &plan.writes,
            &plan.moves,
            &plan.dirs,
            &plan.loop_file,
        ))
        .expect("manifest is serializable")
    } else {
        serde_json::to_vec(&(
            &plan.notes,
            &plan.writes,
            &plan.moves,
            &plan.dirs,
            &plan.loop_file,
            &plan.removals,
            &plan.prune,
        ))
        .expect("manifest is serializable")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Notes,
    LoopFile,
}

#[cfg(unix)]
fn user_id() -> u32 {
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    unsafe { geteuid() }
}

fn slot_key(bytes: &[u8]) -> Vec<u8> {
    if cfg!(windows) {
        String::from_utf8_lossy(bytes).to_lowercase().into_bytes()
    } else {
        bytes.to_vec()
    }
}

fn slot_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in slot_key(bytes) {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn states(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Notes => &["new", "active", "done"],
        Kind::LoopFile => &["new", "ref"],
    }
}

fn slot_stem(kind: Kind, resource: &[u8]) -> String {
    let what = match kind {
        Kind::Notes => "notes",
        Kind::LoopFile => "loop",
    };
    format!(".blt-nav-{what}-{:016x}.tmp.", slot_hash(resource))
}

fn slot_path(dir: &Path, kind: Kind, resource: &[u8], state: &str) -> PathBuf {
    dir.join(format!("{}{state}", slot_stem(kind, resource)))
}

fn same_dir(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
    } else {
        a == b
    }
}

#[cfg(unix)]
struct DirLock {
    #[allow(dead_code)]
    file: fs::File,
    identity: (u64, u64),
}
#[cfg(windows)]
struct DirLock {
    #[allow(dead_code)]
    mutex: sys::Mutex,
    identity: sys::FileId,
}

impl DirLock {
    fn acquire(dir: &Path, block: bool) -> io::Result<DirLock> {
        #[cfg(unix)]
        {
            let file = fs::File::open(dir)?;
            if block {
                file.lock()?;
            } else {
                file.try_lock().map_err(|e| match e {
                    fs::TryLockError::WouldBlock => io::Error::from(io::ErrorKind::WouldBlock),
                    fs::TryLockError::Error(e) => e,
                })?;
            }
            use std::os::unix::fs::MetadataExt;
            let metadata = file.metadata()?;
            if !metadata.is_dir() {
                return Err(io::Error::from(io::ErrorKind::NotADirectory));
            }
            Ok(DirLock {
                identity: (metadata.dev(), metadata.ino()),
                file,
            })
        }
        #[cfg(windows)]
        {
            let mutex = sys::Mutex::acquire(dir, block)?;
            let identity = sys::directory_id(dir)?;
            Ok(DirLock { mutex, identity })
        }
    }

    fn current_dir(&self, dir: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let Ok(metadata) = fs::metadata(dir) else {
                return false;
            };
            metadata.is_dir() && (metadata.dev(), metadata.ino()) == self.identity
        }
        #[cfg(windows)]
        {
            sys::directory_id(dir).is_ok_and(|identity| identity == self.identity)
        }
    }
}

pub(super) struct LoopPin {
    path: Option<PathBuf>,
}

impl Drop for LoopPin {
    fn drop(&mut self) {
        if let Some(path) = &self.path {
            let _ = remove_file_if(path);
        }
    }
}

pub(super) struct Scope {
    kind: Kind,
    resource: PathBuf,
    dir: PathBuf,
    lock: Rc<DirLock>,
}

struct Txn {
    new: PathBuf,
    active: PathBuf,
    done: PathBuf,
}

fn write_slot(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    let result = file.write_all(bytes).and_then(|()| file.flush());
    drop(file);
    if let Err(error) = result {
        remove_file_if(path)?;
        return Err(error);
    }
    Ok(())
}

fn check_slot(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    let bad = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "the navigator transaction file is not a private regular file",
        )
    };
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(bad());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        if meta.uid() != user_id() || meta.permissions().mode() & 0o077 != 0 {
            return Err(bad());
        }
    }
    Ok(())
}

fn slot_bytes(path: &Path) -> io::Result<Vec<u8>> {
    check_slot(path)?;
    fs::read(path)
}

fn inside(root: &[u8], path: &[u8]) -> bool {
    below(&fsp(root), &fsp(path))
}

fn below(base: &Path, path: &Path) -> bool {
    path != base && path.starts_with(base)
}

fn clean(path: &[u8]) -> bool {
    if cfg!(windows)
        && (path.contains(&b'\\')
            || path
                .iter()
                .enumerate()
                .any(|(i, b)| *b == b':' && !(i == 1 && path[0].is_ascii_alphabetic())))
    {
        return false;
    }
    let path = fsp(path);
    path.is_absolute()
        && path
            .components()
            .all(|c| c != std::path::Component::ParentDir)
}

fn linked_within(base: &Path, path: &Path) -> Option<PathBuf> {
    let rel = path.strip_prefix(base).ok()?;
    let mut at = base.to_path_buf();
    for part in rel.components() {
        at.push(part.as_os_str());
        match fs::symlink_metadata(&at) {
            Ok(meta) if meta.file_type().is_symlink() => return Some(at),
            Ok(_) => {}
            Err(_) => return None,
        }
    }
    None
}

fn linked_below(root: &[u8], path: &[u8]) -> Option<PathBuf> {
    let path = fsp(path);
    path.parent().and_then(|dir| linked_within(&fsp(root), dir))
}

impl Scope {
    pub(super) fn notes(path: &[u8], held: Option<&Scope>) -> Result<Scope, AtPath> {
        Self::open(Kind::Notes, path, held, held.is_none())
    }

    pub(super) fn notes_blocking(path: &[u8], held: Option<&Scope>) -> Result<Scope, AtPath> {
        Self::open(Kind::Notes, path, held, true)
    }

    pub(super) fn place_notes(
        path: &[u8],
        settings: &Scope,
        source: Option<&Scope>,
    ) -> Result<Scope, AtPath> {
        #[cfg(test)]
        scope_test_hook(ScopeEvent::BeforePlace, &settings.dir);
        settings.check_current()?;
        if let Some(source) = source {
            source.check_current()?;
        }
        let resource = fsp(path);
        let dir = Self::select(Kind::Notes, &resource, path).ok_or_else(|| {
            at_path(&resource)(io::Error::new(
                io::ErrorKind::NotFound,
                "no existing directory above the resource",
            ))
        })?;
        let held = if same_dir(&settings.dir, &dir) {
            Some(settings)
        } else {
            source.filter(|scope| same_dir(&scope.dir, &dir))
        };
        match held {
            Some(held) => Self::alias(Kind::Notes, resource, dir, held),
            None => Self::open(Kind::Notes, path, None, false),
        }
    }

    pub(super) fn loop_file(path: &[u8]) -> Result<Scope, AtPath> {
        Self::open(Kind::LoopFile, path, None, true)
    }

    pub(super) fn current_dir(&self) -> bool {
        let res = self.res_bytes();
        Self::select(self.kind, &self.resource, &res)
            .is_some_and(|dir| same_dir(&dir, &self.dir) && self.lock.current_dir(&dir))
    }

    fn check_current(&self) -> Result<(), AtPath> {
        if self.current_dir() {
            Ok(())
        } else {
            Err(stale_path(&self.dir))
        }
    }

    fn alias(kind: Kind, resource: PathBuf, dir: PathBuf, held: &Scope) -> Result<Scope, AtPath> {
        Ok(Scope {
            kind,
            resource,
            dir,
            lock: held.lock.clone(),
        })
    }

    pub(super) fn pin(&self) -> Result<LoopPin, AtPath> {
        if self.kind != Kind::LoopFile
            || self
                .resource
                .parent()
                .is_none_or(|parent| same_dir(&self.dir, parent))
        {
            return Ok(LoopPin { path: None });
        }
        let res = self.res_bytes();
        let path = slot_path(&self.dir, Kind::LoopFile, &res, "new");
        write_slot(&path, b"").map_err(at_path(&path))?;
        Ok(LoopPin { path: Some(path) })
    }

    pub(super) fn pending_reference(path: &[u8]) -> Result<Option<PathBuf>, AtPath> {
        let resource = fsp(path);
        let Some(dir) = Self::select(Kind::LoopFile, &resource, path) else {
            return Ok(None);
        };
        let reference = slot_path(&dir, Kind::LoopFile, path, "ref");
        match fs::symlink_metadata(&reference) {
            Ok(_) => Ok(Some(reference)),
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    || e.kind() == io::ErrorKind::NotADirectory =>
            {
                Ok(None)
            }
            Err(error) => Err(at_path(&reference)(error)),
        }
    }

    fn referenced(kind: Kind, path: &[u8], held: &Scope) -> Result<Scope, AtPath> {
        Self::open(kind, path, Some(held), false)
    }

    fn open(kind: Kind, path: &[u8], held: Option<&Scope>, block: bool) -> Result<Scope, AtPath> {
        let resource = fsp(path);
        loop {
            if let Some(held) = held {
                held.check_current()?;
            }
            let dir = Self::select(kind, &resource, path).ok_or_else(|| {
                at_path(&resource)(io::Error::new(
                    io::ErrorKind::NotFound,
                    "no existing directory above the resource",
                ))
            })?;
            if let Some(held) = held
                && same_dir(&held.dir, &dir)
            {
                return Self::alias(kind, resource, dir, held);
            }
            #[cfg(test)]
            scope_test_hook(ScopeEvent::BeforeAcquire, &dir);
            let acquired = DirLock::acquire(&dir, block);
            #[cfg(test)]
            scope_test_hook(ScopeEvent::AfterAcquire, &dir);
            let lock = match acquired {
                Ok(lock) => lock,
                Err(error)
                    if error.kind() == io::ErrorKind::NotFound
                        || error.kind() == io::ErrorKind::NotADirectory =>
                {
                    continue;
                }
                Err(error) => return Err(at_path(&dir)(error)),
            };
            if Self::select(kind, &resource, path)
                .is_some_and(|again| same_dir(&again, &dir) && lock.current_dir(&again))
            {
                return Ok(Scope {
                    kind,
                    resource,
                    dir,
                    lock: Rc::new(lock),
                });
            }
        }
    }

    fn select(kind: Kind, resource: &Path, path: &[u8]) -> Option<PathBuf> {
        let mut dir = match kind {
            Kind::Notes => resource.to_path_buf(),
            Kind::LoopFile => resource.parent().unwrap_or(resource).to_path_buf(),
        };
        let mut nearest = None;
        loop {
            if fs::metadata(&dir).is_ok_and(|meta| meta.is_dir()) {
                if nearest.is_none() {
                    nearest = Some(dir.clone());
                }
                if states(kind)
                    .iter()
                    .any(|state| fs::symlink_metadata(slot_path(&dir, kind, path, state)).is_ok())
                {
                    return Some(dir);
                }
            }
            match dir.parent() {
                Some(up) => dir = up.to_path_buf(),
                None => return nearest,
            }
        }
    }

    fn res_bytes(&self) -> PathBytes {
        path_bytes(&self.resource).into_owned()
    }

    fn slot_dirs(&self) -> Vec<PathBuf> {
        let mut out = vec![self.dir.clone()];
        if self.kind != Kind::Notes || self.dir != self.resource {
            return out;
        }
        let plain = |dir: &Path| {
            fs::symlink_metadata(dir)
                .is_ok_and(|meta| meta.is_dir() && !meta.file_type().is_symlink())
        };
        if plain(&self.resource.join("topics")) {
            out.push(self.resource.join("topics"));
        }
        let chapters = self.resource.join("chapters");
        if plain(&chapters)
            && let Ok(list) = fs::read_dir(&chapters)
        {
            for entry in list.flatten() {
                let dir = entry.path();
                if name_ok(entry.file_name().as_encoded_bytes()) && plain(&dir) {
                    if plain(&dir.join("topics")) {
                        out.push(dir.join("topics"));
                    }
                    out.push(dir);
                }
            }
        }
        out
    }

    fn prepare_in(&self, plan: &Plan, dir: &Path) -> Result<Txn, AtPath> {
        let res = self.res_bytes();
        let new = slot_path(dir, Kind::Notes, &res, "new");
        write_slot(&new, &manifest_bytes(plan)).map_err(at_path(&new))?;
        Ok(Txn {
            active: slot_path(dir, Kind::Notes, &res, "active"),
            done: slot_path(dir, Kind::Notes, &res, "done"),
            new,
        })
    }

    fn publish_ref(&self, notes: &[u8]) -> Result<PathBuf, AtPath> {
        let res = self.res_bytes();
        let new = slot_path(&self.dir, Kind::LoopFile, &res, "new");
        let reference = slot_path(&self.dir, Kind::LoopFile, &res, "ref");
        let bytes = serde_json::to_vec(&(&res, notes)).expect("reference is serializable");
        write_slot(&new, &bytes).map_err(at_path(&new))?;
        fs::rename(&new, &reference)
            .map_err(|error| match remove_file_if(&new) {
                Ok(()) => at_path(&reference)(error),
                Err(failed) => at_path(&new)(failed),
            })
            .map(|()| reference)
    }

    fn probe(
        dir: &Path,
        kind: Kind,
        resource: &[u8],
        state: &str,
    ) -> Result<Option<PathBuf>, Recovery> {
        let path = slot_path(dir, kind, resource, state);
        match fs::symlink_metadata(&path) {
            Ok(_) => Ok(Some(path)),
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    || e.kind() == io::ErrorKind::NotADirectory =>
            {
                Ok(None)
            }
            Err(error) => Err(Recovery {
                journal: path.clone(),
                failure: at_path(&path)(error),
            }),
        }
    }

    fn drop_new(path: &Path) -> Result<(), Recovery> {
        check_slot(path).map_err(journal(path))?;
        fs::remove_file(path).map_err(journal(path))
    }

    pub(super) fn recover_notes(&self, held: Option<&Scope>) -> Result<(), Recovery> {
        let res = self.res_bytes();
        for dir in self.slot_dirs() {
            for state in states(Kind::Notes) {
                let Some(path) = Self::probe(&dir, Kind::Notes, &res, state)? else {
                    continue;
                };
                match *state {
                    "new" => Self::drop_new(&path)?,
                    _ => {
                        let plan = self.manifest(&path).map_err(journal(&path))?;
                        if let Some(pair) = plan.pair.clone() {
                            self.recover_pair(&path, &plan, *state == "active", &pair)?;
                        } else {
                            self.replay(&path, &plan, *state == "active", held)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn find_pair_journal(&self, pair_id: &str) -> Result<Option<(PathBuf, Plan, bool)>, Recovery> {
        let res = self.res_bytes();
        for dir in self.slot_dirs() {
            for state in ["active", "done"] {
                let Some(path) = Self::probe(&dir, Kind::Notes, &res, state)? else {
                    continue;
                };
                let plan = self.manifest(&path).map_err(journal(&path))?;
                if plan.pair.as_ref().is_some_and(|pair| pair.id == pair_id) {
                    return Ok(Some((path, plan, state == "active")));
                }
            }
        }
        Ok(None)
    }

    fn recover_pair(
        &self,
        path: &Path,
        plan: &Plan,
        active: bool,
        pair: &Pair,
    ) -> Result<(), Recovery> {
        self.check(plan, None).map_err(|error| Recovery {
            journal: path.to_owned(),
            failure: at_path(path)(error),
        })?;
        if !pair.primary && !active {
            return recover_one(path, plan, false);
        }
        let peer_scope = if pair.primary {
            Self::notes(&pair.peer, None)
        } else {
            let mut tries = 0usize;
            loop {
                match Self::open(Kind::Notes, &pair.peer, None, false) {
                    Ok(scope) => break Ok(scope),
                    Err(err) if err.error.kind() == io::ErrorKind::WouldBlock && tries < 100 => {
                        tries += 1;
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    Err(err) => break Err(err),
                }
            }
        }
        .map_err(|failure| Recovery {
            journal: path.to_owned(),
            failure,
        })?;
        let peer_entry = peer_scope.find_pair_journal(&pair.id)?;
        if let Some((peer_path, peer_plan, _)) = &peer_entry {
            peer_scope
                .check(peer_plan, None)
                .map_err(|error| Recovery {
                    journal: peer_path.to_owned(),
                    failure: at_path(peer_path)(error),
                })?;
        }
        if pair.primary {
            if let Some((peer_path, peer_plan, peer_active)) = peer_entry {
                let rollback_peer = active && peer_active;
                if !active || rollback_peer {
                    recover_one(&peer_path, &peer_plan, rollback_peer)?;
                }
            }
            recover_one(path, plan, active)
        } else {
            let committed = peer_entry
                .as_ref()
                .is_some_and(|(_, _, peer_active)| !peer_active);
            if committed {
                recover_one(path, plan, false)?;
                if let Some((peer_path, peer_plan, _)) = peer_entry {
                    recover_one(&peer_path, &peer_plan, false)?;
                }
                Ok(())
            } else {
                recover_one(path, plan, true)?;
                if let Some((peer_path, peer_plan, true)) = peer_entry {
                    recover_one(&peer_path, &peer_plan, true)?;
                }
                Ok(())
            }
        }
    }

    pub(super) fn recover_loop(&self) -> Result<Setup, Recovery> {
        if !self.current_dir() {
            return Ok(Setup::Retry);
        }
        let res = self.res_bytes();
        for state in states(Kind::LoopFile) {
            let Some(path) = Self::probe(&self.dir, Kind::LoopFile, &res, state)? else {
                continue;
            };
            match *state {
                "new" => Self::drop_new(&path)?,
                _ => {
                    let notes = read_reference(&path, &res).map_err(journal(&path))?;
                    let notes = match Self::referenced(Kind::Notes, &notes, self) {
                        Ok(notes) => notes,
                        Err(failure) if failure.stale => return Ok(Setup::Retry),
                        Err(failure) => {
                            return Err(Recovery {
                                journal: path.clone(),
                                failure,
                            });
                        }
                    };
                    return self.recover_referenced(&path, &notes);
                }
            }
        }
        Ok(Setup::Done)
    }

    fn recover_referenced(&self, reference: &Path, notes: &Scope) -> Result<Setup, Recovery> {
        if !self.current_dir() {
            return Ok(Setup::Retry);
        }
        let res = notes.res_bytes();
        let loop_res = self.res_bytes();
        for dir in notes.slot_dirs() {
            for state in states(Kind::Notes) {
                let Some(path) = Self::probe(&dir, Kind::Notes, &res, state)? else {
                    continue;
                };
                match *state {
                    "new" => {
                        if notes.manifest(&path).ok().is_some_and(|plan| {
                            plan.loop_file.as_deref() == Some(loop_res.as_slice())
                        }) {
                            Self::drop_new(&path)?;
                        }
                    }
                    _ => {
                        let plan = notes.manifest(&path).map_err(journal(&path))?;
                        if plan.loop_file.as_deref() == Some(loop_res.as_slice()) {
                            notes
                                .check(&plan, Some(&self.dir))
                                .map_err(|error| Recovery {
                                    journal: path.clone(),
                                    failure: at_path(&path)(error),
                                })?;
                            recover_one(&path, &plan, *state == "active")?;
                        }
                    }
                }
            }
        }
        fs::remove_file(reference).map_err(journal(reference))?;
        Ok(Setup::Done)
    }

    fn manifest(&self, path: &Path) -> io::Result<Plan> {
        let bytes = slot_bytes(path)?;
        let invalid = |e: serde_json::Error| io::Error::new(io::ErrorKind::InvalidData, e);
        let paired = serde_json::from_slice::<PairManifest>(&bytes)
            .ok()
            .and_then(
                |(n, w, m, d, l, r, p, (a, phase, ids), (id, peer, primary))| {
                    let new_ids = ids.into_iter().collect();
                    let new_files = match phase.as_str() {
                        "staged" => NewFiles::Staged,
                        "sealed" => NewFiles::Sealed,
                        _ => return None,
                    };
                    Some((
                        n,
                        w,
                        m,
                        d,
                        l,
                        r,
                        p,
                        a,
                        new_ids,
                        BTreeSet::new(),
                        new_files,
                        Some(Pair { id, peer, primary }),
                    ))
                },
            );
        let staged = paired
            .or_else(|| {
                serde_json::from_slice::<
                    NewManifest<(BTreeSet<PathBytes>, String, Vec<(PathBytes, FileIdentity)>)>,
                >(&bytes)
                .ok()
                .and_then(|(n, w, m, d, l, r, p, (a, phase, ids))| {
                    let new_ids = ids.into_iter().collect();
                    match phase.as_str() {
                        "staged" => Some((
                            n,
                            w,
                            m,
                            d,
                            l,
                            r,
                            p,
                            a,
                            new_ids,
                            BTreeSet::new(),
                            NewFiles::Staged,
                            None,
                        )),
                        "sealed" => Some((
                            n,
                            w,
                            m,
                            d,
                            l,
                            r,
                            p,
                            a,
                            new_ids,
                            BTreeSet::new(),
                            NewFiles::Sealed,
                            None,
                        )),
                        _ => None,
                    }
                })
            })
            .or_else(|| {
                serde_json::from_slice::<NewManifest<(BTreeSet<PathBytes>, String)>>(&bytes)
                    .ok()
                    .and_then(|(n, w, m, d, l, r, p, (a, phase))| match phase.as_str() {
                        "staged" => Some((
                            n,
                            w,
                            m,
                            d,
                            l,
                            r,
                            p,
                            a,
                            BTreeMap::new(),
                            BTreeSet::new(),
                            NewFiles::Staged,
                            None,
                        )),
                        "sealed" => Some((
                            n,
                            w,
                            m,
                            d,
                            l,
                            r,
                            p,
                            a,
                            BTreeMap::new(),
                            BTreeSet::new(),
                            NewFiles::Sealed,
                            None,
                        )),
                        _ => None,
                    })
            });
        let (
            notes,
            writes,
            moves,
            dirs,
            loop_file,
            removals,
            prune,
            new_writes,
            new_ids,
            made,
            new_files,
            pair,
        ) =
            match staged {
                Some(parsed) => parsed,
                None => serde_json::from_slice::<
                    NewManifest<(BTreeSet<PathBytes>, BTreeSet<PathBytes>)>,
                >(&bytes)
                .map(|(n, w, m, d, l, r, p, (a, b))| {
                    (
                        n,
                        w,
                        m,
                        d,
                        l,
                        r,
                        p,
                        a,
                        BTreeMap::new(),
                        b,
                        NewFiles::Created,
                        None,
                    )
                })
                .or_else(|_: serde_json::Error| {
                    let (n, w, m, d, l, r, p, (a,)): NewManifest<(BTreeSet<PathBytes>,)> =
                        serde_json::from_slice(&bytes)?;
                    Ok((
                        n,
                        w,
                        m,
                        d,
                        l,
                        r,
                        p,
                        a,
                        BTreeMap::new(),
                        BTreeSet::new(),
                        NewFiles::Marked,
                        None,
                    ))
                })
                .or_else(|_: serde_json::Error| {
                    let (n, w, m, d, l, r, p, a): NewManifest<BTreeSet<PathBytes>> =
                        serde_json::from_slice(&bytes)?;
                    Ok((
                        n,
                        w,
                        m,
                        d,
                        l,
                        r,
                        p,
                        a,
                        BTreeMap::new(),
                        BTreeSet::new(),
                        NewFiles::Linked,
                        None,
                    ))
                })
                .or_else(|_: serde_json::Error| {
                    let (n, w, m, d, l, r, p): ExtendedManifest = serde_json::from_slice(&bytes)?;
                    Ok((
                        n,
                        w,
                        m,
                        d,
                        l,
                        r,
                        p,
                        BTreeSet::new(),
                        BTreeMap::new(),
                        BTreeSet::new(),
                        NewFiles::None,
                        None,
                    ))
                })
                .or_else(|_: serde_json::Error| {
                    let (n, w, m, d, l): Manifest = serde_json::from_slice(&bytes)?;
                    Ok((
                        n,
                        w,
                        m,
                        d,
                        l,
                        Vec::new(),
                        Vec::new(),
                        BTreeSet::new(),
                        BTreeMap::new(),
                        BTreeSet::new(),
                        NewFiles::None,
                        None,
                    ))
                })
                .map_err(invalid)?,
            };
        let plan = Plan {
            notes,
            writes,
            moves,
            dirs,
            loop_file,
            removals,
            prune,
            new_writes,
            new_ids,
            made,
            new_files,
            pair,
        };
        if let Some(pair) = &plan.pair
            && (pair.id.is_empty() || !clean(&pair.peer))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "names an invalid peer notes resource",
            ));
        }
        if plan.notes != self.res_bytes() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "names different notes",
            ));
        }
        if let Some(res) = &plan.loop_file
            && !clean(res)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "names an invalid settings resource",
            ));
        }
        Ok(plan)
    }

    fn check(&self, plan: &Plan, settings: Option<&Path>) -> io::Result<()> {
        let root = self.res_bytes();
        let bad = |at: &[u8]| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("names a file outside its notes: {}", fsp(at).display()),
            )
        };
        let link = |at: &Path| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("traverses the link {}", at.display()),
            )
        };
        let bound = |target: &[u8]| plan.loop_file.as_deref() == Some(target);
        for (target, staged, backup) in &plan.writes {
            if !(inside(&root, target) || bound(target)) || !clean(target) {
                return Err(bad(target));
            }
            let prefix = cat(&[target, b".tmp."]);
            let suffix = staged.strip_prefix(prefix.as_slice()).unwrap_or_default();
            if !clean(staged) || suffix.len() != 6 || !suffix.iter().all(u8::is_ascii_alphanumeric)
            {
                return Err(bad(staged));
            }
            if let Some(backup) = backup
                && (!clean(backup) || *backup != cat(&[staged, b".old"]))
            {
                return Err(bad(backup));
            }
        }
        for target in &plan.new_writes {
            if !plan
                .writes
                .iter()
                .any(|(path, _, backup)| path == target && backup.is_none())
            {
                return Err(bad(target));
            }
        }
        for target in &plan.made {
            if !plan.new_writes.contains(target) {
                return Err(bad(target));
            }
        }
        for target in plan.new_ids.keys() {
            if !plan.new_writes.contains(target) {
                return Err(bad(target));
            }
        }
        for (from, to) in &plan.moves {
            if !(clean(from) && clean(to) && inside(&root, from) && inside(&root, to)) {
                return Err(bad(from));
            }
        }
        for (target, backup) in &plan.removals {
            if !clean(target) || !inside(&root, target) {
                return Err(bad(target));
            }
            let prefix = cat(&[target, b".tmp."]);
            let suffix = backup.strip_prefix(prefix.as_slice()).unwrap_or_default();
            if !clean(backup)
                || !suffix.ends_with(b".old")
                || suffix.len() != 10
                || !suffix[..6].iter().all(u8::is_ascii_alphanumeric)
            {
                return Err(bad(backup));
            }
            if fs::symlink_metadata(fsp(target)).is_ok_and(|meta| meta.file_type().is_symlink()) {
                return Err(link(&fsp(target)));
            }
        }
        let chapters = cat(&[&root, b"/chapters"]);
        for dir in &plan.prune {
            let path = fsp(dir);
            let owned = below(&fsp(&chapters), &path)
                && (path.parent() == Some(&fsp(&chapters))
                    || (path.file_name().is_some_and(|name| name == "topics")
                        && path
                            .parent()
                            .and_then(|p| p.parent())
                            .is_some_and(|p| p == fsp(&chapters))));
            if !clean(dir) || !owned {
                return Err(bad(dir));
            }
        }
        let notes_paths = plan
            .writes
            .iter()
            .map(|(target, _, _)| target.as_slice())
            .filter(|target| !bound(target))
            .chain(
                plan.moves
                    .iter()
                    .flat_map(|(from, to)| [from.as_slice(), to.as_slice()]),
            )
            .collect::<Vec<_>>();
        for dir in &plan.dirs {
            let path = fsp(dir);
            let notes_dir = below(&self.dir, &path)
                && notes_paths.iter().any(|target| {
                    below(&path, &fsp(target))
                        || (below(&self.resource, &path)
                            && path.file_name().is_some_and(|name| name == "topics")
                            && path.parent() == fsp(target).parent())
                });
            let settings_dir = settings
                .zip(plan.loop_file.as_deref())
                .is_some_and(|(base, file)| below(base, &path) && below(&path, &fsp(file)));
            if !clean(dir) || !(notes_dir || settings_dir) {
                return Err(bad(dir));
            }
            let base = if notes_dir {
                &self.dir
            } else {
                settings.expect("settings dir")
            };
            if let Some(at) = linked_within(base, &path) {
                return Err(link(&at));
            }
        }
        let paths = plan
            .writes
            .iter()
            .map(|(target, _, _)| target.as_slice())
            .chain(
                plan.moves
                    .iter()
                    .flat_map(|(from, to)| [from.as_slice(), to.as_slice()]),
            )
            .chain(
                plan.removals
                    .iter()
                    .flat_map(|(target, backup)| [target.as_slice(), backup.as_slice()]),
            );
        for path in paths {
            if inside(&root, path)
                && let Some(at) = linked_below(&root, path)
            {
                return Err(link(&at));
            }
            if plan.loop_file.as_deref() == Some(path)
                && let Some(dir) = settings
                && let Some(at) = linked_below(&path_bytes(dir), path)
            {
                return Err(link(&at));
            }
        }
        if let Some(at) = linked_within(&self.dir, &self.resource) {
            return Err(link(&at));
        }
        Ok(())
    }

    fn replay(
        &self,
        path: &Path,
        plan: &Plan,
        active: bool,
        held: Option<&Scope>,
    ) -> Result<(), Recovery> {
        if let Some(held) = held
            && plan.loop_file.as_deref().is_some_and(|res| {
                held.kind == Kind::LoopFile && held.res_bytes() == res && !held.current_dir()
            })
        {
            return Ok(());
        }
        let owned;
        let settings = match &plan.loop_file {
            Some(res) => Some(match held {
                Some(held) if held.kind == Kind::LoopFile && held.res_bytes() == *res => held,
                _ => {
                    owned = match Self::referenced(Kind::LoopFile, res, self) {
                        Ok(scope) => scope,
                        Err(failure) if failure.stale => return Ok(()),
                        Err(failure) => {
                            return Err(Recovery {
                                journal: path.to_owned(),
                                failure,
                            });
                        }
                    };
                    &owned
                }
            }),
            None => None,
        };
        self.check(plan, settings.map(|scope| scope.dir.as_path()))
            .map_err(|error| Recovery {
                journal: path.to_owned(),
                failure: at_path(path)(error),
            })?;
        if let Some(settings) = settings {
            let res = settings.res_bytes();
            let reference = slot_path(&settings.dir, Kind::LoopFile, &res, "ref");
            match read_reference(&reference, &res) {
                Ok(notes) if notes == self.res_bytes() => {}
                Ok(_) => {
                    return Err(Recovery {
                        journal: path.to_owned(),
                        failure: at_path(&reference)(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "names different notes",
                        )),
                    });
                }
                Err(error) => {
                    return Err(Recovery {
                        journal: path.to_owned(),
                        failure: at_path(&reference)(error),
                    });
                }
            }
            recover_one(path, plan, active)?;
            remove_file_if(&reference).map_err(journal(&reference))
        } else {
            recover_one(path, plan, active)
        }
    }
}

fn read_reference(path: &Path, resource: &[u8]) -> io::Result<Vec<u8>> {
    let (settings, notes): (Vec<u8>, Vec<u8>) = serde_json::from_slice(&slot_bytes(path)?)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if settings != resource || !clean(&notes) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "names different settings or notes",
        ));
    }
    Ok(notes)
}

#[cfg(windows)]
mod sys {
    use crate::path_bytes;
    use std::ffi::OsStr;
    use std::fs::File;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;

    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_ABANDONED: u32 = 0x80;
    const WAIT_TIMEOUT: u32 = 0x102;
    const INFINITE: u32 = 0xffff_ffff;
    const FILE_ID_INFO_CLASS: i32 = 18;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    const FILE_SHARE_DELETE: u32 = 4;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    type Handle = *mut core::ffi::c_void;

    #[repr(C)]
    #[derive(PartialEq, Eq)]
    pub(super) struct FileId {
        pub(super) volume: u64,
        pub(super) id: [u8; 16],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateMutexW(attrs: Handle, owner: i32, name: *const u16) -> Handle;
        fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
        fn ReleaseMutex(handle: Handle) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
        fn GetFileInformationByHandleEx(
            handle: Handle,
            class: i32,
            info: *mut FileId,
            size: u32,
        ) -> i32;
    }

    pub(super) fn file_id(file: &File) -> io::Result<FileId> {
        let mut id = FileId {
            volume: 0,
            id: [0; 16],
        };
        let ok = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FILE_ID_INFO_CLASS,
                &mut id,
                size_of::<FileId>() as u32,
            )
        };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(id)
        }
    }

    pub(super) fn directory_id(path: &Path) -> io::Result<FileId> {
        let file = File::options()
            .access_mode(0)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)?;
        if !file.metadata()?.is_dir() {
            return Err(io::Error::from(io::ErrorKind::NotADirectory));
        }
        file_id(&file)
    }

    pub(super) struct Mutex(Handle);

    impl Mutex {
        pub(super) fn acquire(dir: &Path, block: bool) -> io::Result<Mutex> {
            let name: Vec<u16> = OsStr::new(&format!(
                "Local\\blt-loop-navigator-{:016x}",
                super::slot_hash(&path_bytes(dir))
            ))
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
            let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            let wait = if block { INFINITE } else { 0 };
            match unsafe { WaitForSingleObject(handle, wait) } {
                WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(Mutex(handle)),
                WAIT_TIMEOUT => {
                    unsafe {
                        CloseHandle(handle);
                    }
                    Err(io::Error::from(io::ErrorKind::WouldBlock))
                }
                _ => {
                    let err = io::Error::last_os_error();
                    unsafe {
                        CloseHandle(handle);
                    }
                    Err(err)
                }
            }
        }
    }

    impl Drop for Mutex {
        fn drop(&mut self) {
            unsafe {
                ReleaseMutex(self.0);
                CloseHandle(self.0);
            }
        }
    }
}

pub(super) struct Batch {
    writes: Vec<(PathBytes, Vec<u8>)>,
    pub(super) moves: Vec<(PathBytes, PathBytes)>,
    dirs: Vec<(PathBytes, Vec<Vec<u8>>)>,
    removals: Vec<PathBytes>,
    prune: Vec<PathBytes>,
    checked_removals: BTreeMap<PathBytes, fs::File>,
    new_writes: BTreeSet<PathBytes>,
}

impl Batch {
    pub(super) fn new() -> Batch {
        Batch {
            writes: Vec::new(),
            moves: Vec::new(),
            dirs: Vec::new(),
            removals: Vec::new(),
            prune: Vec::new(),
            checked_removals: Default::default(),
            new_writes: Default::default(),
        }
    }

    pub(super) fn remove(&mut self, target: PathBytes) {
        self.removals.push(target);
    }

    pub(super) fn remove_checked(&mut self, target: PathBytes, file: fs::File) {
        self.checked_removals.insert(target.clone(), file);
        self.remove(target);
    }

    pub(super) fn prune(&mut self, dir: PathBytes) {
        if !self.prune.contains(&dir) {
            self.prune.push(dir);
        }
    }

    pub(super) fn write(&mut self, target: PathBytes, data: Vec<u8>) {
        self.writes.push((target, data));
    }

    pub(super) fn write_new(&mut self, target: PathBytes, data: Vec<u8>) {
        self.new_writes.insert(target.clone());
        self.write(target, data);
    }

    pub(super) fn mkdir_p(&mut self, path: &[u8], on_error: Vec<Vec<u8>>) -> R<()> {
        let mut missing = Vec::new();
        let mut at = path.to_vec();
        loop {
            match fs::metadata(fsp(&at)) {
                Ok(meta) if meta.is_dir() => break,
                Ok(_) => return Err(deny_lines(&on_error)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    if fs::symlink_metadata(fsp(&at)).is_ok() {
                        return Err(deny_lines(&on_error));
                    }
                    missing.push(at.clone());
                    let up = dirname(&at);
                    if up == at {
                        break;
                    }
                    at = up;
                }
                Err(_) => return Err(deny_lines(&on_error)),
            }
        }
        for dir in missing.iter().rev() {
            if !self.dirs.iter().any(|(planned, _)| planned == dir) {
                self.dirs.push((dir.clone(), on_error.clone()));
            }
        }
        Ok(())
    }

    pub(super) fn commit(&self, notes: &Scope, settings: Option<&Scope>) -> Result<(), Failed> {
        if self.writes.is_empty()
            && self.moves.is_empty()
            && self.dirs.is_empty()
            && self.removals.is_empty()
        {
            return Ok(());
        }
        let mut plan = self.plan(notes.res_bytes(), settings.map(Scope::res_bytes))?;
        let txn = self.prepare(notes, &plan)?;
        let reference = if let Some(settings) = settings {
            match settings.publish_ref(&plan.notes) {
                Ok(path) => Some(path),
                Err(err) => {
                    return Err(match remove_file_if(&txn.new) {
                        Ok(()) => {
                            if err.error.kind() == io::ErrorKind::PermissionDenied {
                                self.parity(&settings.dir).unwrap_or(Failed::Journal(err))
                            } else {
                                Failed::Journal(err)
                            }
                        }
                        Err(error) => Failed::Undo(Recovery {
                            journal: txn.new.clone(),
                            failure: at_path(&txn.new)(error),
                        }),
                    });
                }
            }
        } else {
            None
        };
        if let Err(error) = fs::rename(&txn.new, &txn.active) {
            if let Err(failed) = remove_file_if(&txn.new) {
                return Err(Failed::Undo(Recovery {
                    journal: txn.new.clone(),
                    failure: at_path(&txn.new)(failed),
                }));
            }
            if let Some(path) = &reference
                && let Err(failed) = remove_file_if(path)
            {
                return Err(Failed::Undo(Recovery {
                    journal: path.clone(),
                    failure: at_path(path)(failed),
                }));
            }
            return Err(journal_at(&txn.new)(error));
        }
        let result = self
            .apply(&mut plan, &txn)
            .and_then(|()| fs::rename(&txn.active, &txn.done).map_err(journal_at(&txn.done)));
        if let Err(err) = result {
            recover_one(&txn.active, &plan, true).map_err(Failed::Undo)?;
            self.drop_ref(&reference)?;
            return Err(err);
        }
        if recover_one(&txn.done, &plan, false).is_ok() {
            let _ = self.drop_ref(&reference);
        }
        Ok(())
    }

    fn drop_ref(&self, reference: &Option<PathBuf>) -> Result<(), Failed> {
        if let Some(path) = reference {
            remove_file_if(path).map_err(|error| {
                Failed::Undo(Recovery {
                    journal: path.clone(),
                    failure: at_path(path)(error),
                })
            })?;
        }
        Ok(())
    }

    fn prepare(&self, notes: &Scope, plan: &Plan) -> Result<Txn, Failed> {
        let denied = |err: &AtPath| err.error.kind() == io::ErrorKind::PermissionDenied;
        let map_err = |err: AtPath, dir: &Path| {
            if denied(&err) {
                self.parity(dir).unwrap_or(Failed::Journal(err))
            } else {
                Failed::Journal(err)
            }
        };
        match notes.prepare_in(plan, &notes.dir) {
            Err(err)
                if denied(&err)
                    && notes.dir == notes.resource
                    && self.parity(&notes.dir).is_none() =>
            {
                if let Some(dir) = self.alternates(plan, &notes.resource).into_iter().next() {
                    return notes
                        .prepare_in(plan, &dir)
                        .map_err(|err| map_err(err, &dir));
                }
                Err(Failed::Journal(err))
            }
            result => result.map_err(|err| map_err(err, &notes.dir)),
        }
    }

    fn parity(&self, anchor: &Path) -> Option<Failed> {
        if let Some((_, lines)) = self
            .dirs
            .iter()
            .find(|(dir, _)| fsp(dir).parent() == Some(anchor))
        {
            return Some(Failed::Make(lines.clone()));
        }
        for (target, _) in &self.writes {
            if fsp(target).parent() == Some(anchor) {
                return Some(Failed::At(target.clone()));
            }
        }
        for (from, to) in &self.moves {
            for end in [from, to] {
                if fsp(end).parent() == Some(anchor) {
                    return Some(Failed::At(end.clone()));
                }
            }
        }
        for target in &self.removals {
            if fsp(target).parent() == Some(anchor) {
                return Some(Failed::At(target.clone()));
            }
        }
        None
    }

    fn alternates(&self, plan: &Plan, resource: &Path) -> Vec<PathBuf> {
        let root = path_bytes(resource);
        let mut out: Vec<PathBuf> = Vec::new();
        let mut push = |dir: &[u8]| {
            let dir = fsp(dir);
            let moved = plan
                .moves
                .iter()
                .any(|(from, to)| dir.starts_with(fsp(from)) || dir.starts_with(fsp(to)));
            if !moved && inside(&root, &path_bytes(&dir)) && dir.is_dir() && !out.contains(&dir) {
                out.push(dir);
            }
        };
        for (target, _, _) in &plan.writes {
            push(&dirname(target));
        }
        for (from, to) in &plan.moves {
            push(&dirname(from));
            push(&dirname(to));
        }
        for (target, _) in &plan.removals {
            push(&dirname(target));
        }
        out
    }

    fn plan(&self, notes: PathBytes, loop_file: Option<PathBytes>) -> Result<Plan, Failed> {
        for (from, to) in &self.moves {
            if present(&fsp(to)).map_err(|_| Failed::At(from.clone()))? {
                return Err(Failed::At(from.clone()));
            }
        }
        let before_move = |path: &[u8]| {
            let path = fsp(path);
            for (from, to) in &self.moves {
                if let Ok(rel) = path.strip_prefix(fsp(to))
                    && !rel.as_os_str().is_empty()
                {
                    return fsp(from).join(rel);
                }
            }
            path
        };
        let mut writes = Vec::with_capacity(self.writes.len());
        for (target, _) in &self.writes {
            if is_dir(target) {
                return Err(Failed::At(target.clone()));
            }
            let existed = match fs::symlink_metadata(before_move(target)) {
                Ok(meta) => {
                    if meta.is_dir() {
                        return Err(Failed::At(target.clone()));
                    }
                    if cfg!(windows) && meta.is_file() && meta.permissions().readonly() {
                        return Err(Failed::At(target.clone()));
                    }
                    true
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => false,
                Err(_) => return Err(Failed::At(target.clone())),
            };
            if existed && self.new_writes.contains(target) {
                return Err(Failed::At(target.clone()));
            }
            let mut picked = None;
            for n in 0..100 {
                let staged = temp_name(target, n);
                let backup = cat(&[&staged, b".old"]);
                if !exists(&staged)
                    && !exists(&backup)
                    && fs::symlink_metadata(before_move(&staged)).is_err()
                    && fs::symlink_metadata(before_move(&backup)).is_err()
                {
                    picked = Some((staged, backup));
                    break;
                }
            }
            let Some((staged, backup)) = picked else {
                return Err(Failed::At(target.clone()));
            };
            writes.push((target.clone(), staged, existed.then_some(backup)));
        }
        let mut removals = Vec::with_capacity(self.removals.len());
        for target in &self.removals {
            match fs::symlink_metadata(fsp(target)) {
                Ok(meta) if meta.is_dir() => return Err(Failed::At(target.clone())),
                Ok(meta) if meta.file_type().is_symlink() => {
                    return Err(Failed::At(target.clone()));
                }
                Ok(_) => {}
                Err(e)
                    if e.kind() == io::ErrorKind::NotFound
                        && !self.checked_removals.contains_key(target) =>
                {
                    continue;
                }
                Err(_) => return Err(Failed::At(target.clone())),
            }
            let mut picked = None;
            for n in 0..100 {
                let staged = temp_name(target, n + 1000);
                let backup = cat(&[&staged, b".old"]);
                if !exists(&staged) && !exists(&backup) {
                    picked = Some(backup);
                    break;
                }
            }
            let Some(backup) = picked else {
                return Err(Failed::At(target.clone()));
            };
            removals.push((target.clone(), backup));
        }
        Ok(Plan {
            notes,
            writes,
            moves: self.moves.clone(),
            dirs: self.dirs.iter().map(|(dir, _)| dir.clone()).collect(),
            removals,
            prune: self.prune.clone(),
            loop_file,
            new_writes: self.new_writes.clone(),
            new_ids: BTreeMap::new(),
            made: BTreeSet::new(),
            new_files: if self.new_writes.is_empty() {
                NewFiles::None
            } else {
                NewFiles::Staged
            },
            pair: None,
        })
    }

    pub(super) fn commit_pair(
        first: &Batch,
        first_scope: &Scope,
        second: &Batch,
        second_scope: &Scope,
    ) -> Result<(), Failed> {
        let first_res = first_scope.res_bytes();
        let second_res = second_scope.res_bytes();
        let count = PAIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pair_id = format!(
            "{}-{count}-{:016x}",
            std::process::id(),
            slot_hash(&first_res) ^ slot_hash(&second_res)
        );
        let mut first_plan = first.plan(first_res.clone(), None)?;
        first_plan.pair = Some(Pair {
            id: pair_id.clone(),
            peer: second_res,
            primary: true,
        });
        let mut second_plan = second.plan(second_res_of(second_scope), None)?;
        second_plan.pair = Some(Pair {
            id: pair_id,
            peer: first_res,
            primary: false,
        });
        let first_txn = first.prepare(first_scope, &first_plan)?;
        let second_txn = match second.prepare(second_scope, &second_plan) {
            Ok(txn) => txn,
            Err(err) => {
                let _ = remove_file_if(&first_txn.new);
                return Err(err);
            }
        };
        if let Err(error) = fs::rename(&first_txn.new, &first_txn.active) {
            let _ = remove_file_if(&first_txn.new);
            let _ = remove_file_if(&second_txn.new);
            return Err(journal_at(&first_txn.new)(error));
        }
        if let Err(error) = fs::rename(&second_txn.new, &second_txn.active) {
            let _ = remove_file_if(&second_txn.new);
            let _ = remove_file_if(&first_txn.active);
            return Err(journal_at(&second_txn.new)(error));
        }
        if let Err(err) = first.apply(&mut first_plan, &first_txn) {
            recover_one(&first_txn.active, &first_plan, true).map_err(Failed::Undo)?;
            let _ = remove_file_if(&second_txn.active);
            return Err(err);
        }
        if let Err(err) = second.apply(&mut second_plan, &second_txn) {
            recover_one(&second_txn.active, &second_plan, true).map_err(Failed::Undo)?;
            recover_one(&first_txn.active, &first_plan, true).map_err(Failed::Undo)?;
            return Err(err);
        }
        if let Err(error) = fs::rename(&first_txn.active, &first_txn.done) {
            recover_one(&second_txn.active, &second_plan, true).map_err(Failed::Undo)?;
            recover_one(&first_txn.active, &first_plan, true).map_err(Failed::Undo)?;
            return Err(journal_at(&first_txn.done)(error));
        }
        if fs::rename(&second_txn.active, &second_txn.done).is_ok()
            && recover_one(&second_txn.done, &second_plan, false).is_ok()
        {
            let _ = recover_one(&first_txn.done, &first_plan, false);
        }
        Ok(())
    }

    fn apply(&self, plan: &mut Plan, txn: &Txn) -> Result<(), Failed> {
        for (dir, lines) in &self.dirs {
            match fs::create_dir(fsp(dir)) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && is_dir(dir) => {}
                Err(_) => return Err(Failed::Make(lines.clone())),
            }
        }
        for (from, to) in &self.moves {
            if exists(to) || fs::rename(fsp(from), fsp(to)).is_err() {
                return Err(Failed::At(from.clone()));
            }
        }
        for ((_, data), (target, staged, _)) in self.writes.iter().zip(&plan.writes) {
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let good = options
                .open(fsp(staged))
                .and_then(|mut file| file.write_all(data).and_then(|()| file.flush()))
                .is_ok();
            if !good {
                return Err(Failed::At(target.clone()));
            }
        }
        for (target, backup) in &plan.removals {
            let checked = self.checked_removals.get(target);
            if let Some(file) = checked
                && !same_note(file, &fsp(target))
            {
                return Err(Failed::At(target.clone()));
            }
            match fs::rename(fsp(target), fsp(backup)) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound && checked.is_none() => {}
                Err(_) => return Err(Failed::At(target.clone())),
            }
        }
        if plan.new_files == NewFiles::Staged && !plan.new_writes.is_empty() {
            let mut ids = BTreeMap::new();
            for (target, staged, _) in &plan.writes {
                if plan.new_writes.contains(target) {
                    let id = match path_identity(&fsp(staged)) {
                        Ok(Some(id)) => id,
                        _ => return Err(Failed::At(target.clone())),
                    };
                    ids.insert(target.clone(), id);
                }
            }
            plan.new_ids = ids;
            plan.new_files = NewFiles::Sealed;
            if let Err(error) = replace_journal(txn, plan) {
                return Err(Failed::Journal(at_path(&txn.new)(error)));
            }
        }
        for (target, staged, backup) in &plan.writes {
            if let Some(back) = backup
                && fs::rename(fsp(target), fsp(back)).is_err()
            {
                return Err(Failed::At(target.clone()));
            }
            if plan.new_writes.contains(target) {
                match fs::symlink_metadata(fsp(target)) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    _ => return Err(Failed::At(target.clone())),
                }
            }
            if fs::rename(fsp(staged), fsp(target)).is_err() {
                return Err(Failed::At(target.clone()));
            }
        }
        Ok(())
    }
}

fn replace_journal(txn: &Txn, plan: &Plan) -> io::Result<()> {
    write_slot(&txn.new, &manifest_bytes(plan))?;
    if let Err(error) = fs::rename(&txn.new, &txn.active) {
        let _ = remove_file_if(&txn.new);
        return Err(error);
    }
    Ok(())
}

fn publish_marker(staged: &[u8]) -> PathBuf {
    fsp(&cat(&[staged, b".old"]))
}

fn recover_one(path: &Path, plan: &Plan, active: bool) -> Result<(), Recovery> {
    let result = if active {
        rollback(plan)
    } else {
        cleanup(plan)
    };
    result
        .and_then(|()| fs::remove_file(path).map_err(at_path(path)))
        .map_err(|failure| Recovery {
            journal: path.to_owned(),
            failure,
        })
}

fn rollback(plan: &Plan) -> Result<(), AtPath> {
    for (target, staged, backup) in plan.writes.iter().rev() {
        match backup {
            Some(back) => {
                if present(&fsp(back)).map_err(at_path(&fsp(back)))? {
                    let target = fsp(target);
                    fs::rename(fsp(back), &target).map_err(at_path(&target))?;
                }
            }
            None if plan.new_writes.contains(target) => match plan.new_files {
                NewFiles::Staged => {}
                NewFiles::Sealed => {
                    if !present(&fsp(staged)).map_err(at_path(&fsp(staged)))? {
                        let path = fsp(target);
                        match plan.new_ids.get(target) {
                            Some(id) => {
                                if path_identity(&path).map_err(at_path(&path))?.as_ref()
                                    == Some(id)
                                {
                                    remove_file_if(&path).map_err(at_path(&path))?;
                                }
                            }
                            None => match fs::symlink_metadata(&path) {
                                Ok(meta) if meta.file_type().is_file() => {
                                    remove_file_if(&path).map_err(at_path(&path))?;
                                }
                                Ok(_) => {}
                                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                                Err(e) => return Err(at_path(&path)(e)),
                            },
                        }
                    }
                }
                NewFiles::Created => {
                    if plan.made.contains(target) {
                        let target = fsp(target);
                        remove_file_if(&target).map_err(at_path(&target))?;
                    }
                }
                NewFiles::Marked => undo_publish(target, staged)?,
                NewFiles::Linked => {
                    let target = fsp(target);
                    undo_linked(&target, &fsp(staged)).map_err(at_path(&target))?;
                }
                NewFiles::None => {}
            },
            None => {
                let target = fsp(target);
                remove_file_if(&target).map_err(at_path(&target))?;
            }
        }
    }
    for (target, backup) in plan.removals.iter().rev() {
        if present(&fsp(backup)).map_err(at_path(&fsp(backup)))? {
            if present(&fsp(target)).map_err(at_path(&fsp(target)))? {
                return Err(at_path(&fsp(target))(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "removed path exists again",
                )));
            }
            fs::rename(fsp(backup), fsp(target)).map_err(at_path(&fsp(target)))?;
        }
    }
    for (_, staged, _) in &plan.writes {
        remove_file_if(&fsp(staged)).map_err(at_path(&fsp(staged)))?;
    }
    for (from, to) in plan.moves.iter().rev() {
        if !present(&fsp(from)).map_err(at_path(&fsp(from)))?
            && present(&fsp(to)).map_err(at_path(&fsp(to)))?
        {
            fs::rename(fsp(to), fsp(from)).map_err(at_path(&fsp(from)))?;
        }
    }
    for dir in plan.dirs.iter().rev() {
        remove_dir_if(&fsp(dir)).map_err(at_path(&fsp(dir)))?;
    }
    Ok(())
}

fn undo_linked(target: &Path, staged: &Path) -> io::Result<()> {
    let regular = |path: &Path| match fs::symlink_metadata(path) {
        Ok(meta) => Ok(meta.is_file().then_some(meta)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    };
    let (Some(a), Some(b)) = (regular(target)?, regular(staged)?) else {
        return Ok(());
    };
    #[cfg(unix)]
    let same = {
        use std::os::unix::fs::MetadataExt;
        (a.dev(), a.ino()) == (b.dev(), b.ino())
    };
    #[cfg(windows)]
    let same = {
        let _ = (a, b);
        sys::file_id(&fs::File::open(target)?)? == sys::file_id(&fs::File::open(staged)?)?
    };
    if same {
        remove_file_if(target)?;
    }
    Ok(())
}

fn undo_publish(target: &[u8], staged: &[u8]) -> Result<(), AtPath> {
    let marker = publish_marker(staged);
    let target = fsp(target);
    let staged = fsp(staged);
    if present(&marker).map_err(at_path(&marker))? {
        if !present(&staged).map_err(at_path(&staged))? {
            match fs::rename(&target, &staged) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(at_path(&target)(e)),
            }
        }
        remove_file_if(&marker).map_err(at_path(&marker))?;
    }
    Ok(())
}

fn cleanup(plan: &Plan) -> Result<(), AtPath> {
    for (target, staged, backup) in &plan.writes {
        remove_file_if(&fsp(staged)).map_err(at_path(&fsp(staged)))?;
        if plan.new_files == NewFiles::Marked && plan.new_writes.contains(target) {
            let marker = publish_marker(staged);
            remove_file_if(&marker).map_err(at_path(&marker))?;
        }
        if let Some(back) = backup {
            remove_file_if(&fsp(back)).map_err(at_path(&fsp(back)))?;
        }
    }
    for (_, backup) in &plan.removals {
        remove_file_if(&fsp(backup)).map_err(at_path(&fsp(backup)))?;
    }
    for dir in &plan.prune {
        match fs::remove_dir(fsp(dir)) {
            Ok(()) => {}
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    || e.kind() == io::ErrorKind::DirectoryNotEmpty => {}
            Err(e) => return Err(at_path(&fsp(dir))(e)),
        }
    }
    Ok(())
}

#[cfg(unix)]
fn path_identity(path: &Path) -> io::Result<Option<FileIdentity>> {
    use std::os::unix::fs::MetadataExt;
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(Some((meta.dev(), meta.ino().to_le_bytes().to_vec()))),
        Ok(_) => Ok(None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(windows)]
fn path_identity(path: &Path) -> io::Result<Option<FileIdentity>> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => {
            let file = fs::File::open(path)?;
            let id = sys::file_id(&file)?;
            Ok(Some((id.volume, id.id.to_vec())))
        }
        Ok(_) => Ok(None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn same_note(file: &fs::File, path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        file.metadata()
            .is_ok_and(|read| (read.dev(), read.ino()) == (meta.dev(), meta.ino()))
    }
    #[cfg(windows)]
    {
        sys::file_id(file).is_ok_and(|read| {
            fs::File::open(path)
                .and_then(|other| sys::file_id(&other))
                .is_ok_and(|current| current == read)
        })
    }
}

fn present(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

fn remove_file_if(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn second_res_of(scope: &Scope) -> PathBytes {
    scope.res_bytes()
}

fn remove_dir_if(path: &Path) -> io::Result<()> {
    match fs::remove_dir(path) {
        Ok(()) => Ok(()),
        Err(e)
            if e.kind() == io::ErrorKind::NotFound
                || e.kind() == io::ErrorKind::DirectoryNotEmpty =>
        {
            Ok(())
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ScopeEvent {
    BeforePlace,
    BeforeAcquire,
    AfterAcquire,
}

#[cfg(test)]
type ScopeTestHook = Box<dyn FnMut(ScopeEvent, &Path)>;

#[cfg(test)]
thread_local! {
    static SCOPE_TEST_HOOK: std::cell::RefCell<Option<ScopeTestHook>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(test)]
pub(super) fn set_scope_test_hook(hook: impl FnMut(ScopeEvent, &Path) + 'static) {
    SCOPE_TEST_HOOK.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
}

#[cfg(test)]
fn scope_test_hook(event: ScopeEvent, dir: &Path) {
    SCOPE_TEST_HOOK.with(|slot| {
        if let Some(hook) = slot.borrow_mut().as_mut() {
            hook(event, dir);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issue::TestDir;

    fn empty_plan(notes: &std::path::Path, loop_file: Option<&std::path::Path>) -> Plan {
        Plan {
            notes: path_bytes(notes).into_owned(),
            writes: Vec::new(),
            moves: Vec::new(),
            dirs: Vec::new(),
            removals: Vec::new(),
            prune: Vec::new(),
            loop_file: loop_file.map(|path| path_bytes(path).into_owned()),
            new_writes: BTreeSet::new(),
            new_ids: BTreeMap::new(),
            made: BTreeSet::new(),
            new_files: super::NewFiles::None,
            pair: None,
        }
    }

    fn must_scope(result: Result<Scope, super::AtPath>) -> Scope {
        match result {
            Ok(scope) => scope,
            Err(_) => panic!("scope could not be opened"),
        }
    }

    #[test]
    fn scope_rejects_a_directory_recreated_at_the_same_path() {
        let test_dir = TestDir::new("navigator-scope-replaced");
        let dir = test_dir.0.join("locked");
        fs::create_dir(&dir).unwrap();
        let path = path_bytes(&dir).into_owned();
        let scope = match Scope::notes(&path, None) {
            Ok(scope) => scope,
            Err(_) => panic!("scope could not lock the test directory"),
        };
        assert!(scope.current_dir());

        fs::remove_dir(&dir).unwrap();
        assert!(!scope.current_dir());
        fs::create_dir(&dir).unwrap();
        assert!(!scope.current_dir());

        match Scope::notes(&path, Some(&scope)) {
            Err(error) => assert!(error.stale),
            Ok(_) => panic!("reused a stale scope"),
        }
        drop(scope);
        assert!(Scope::notes(&path, None).ok().unwrap().current_dir());
    }

    #[test]
    fn scope_open_retries_when_the_selected_directory_changes_after_acquisition() {
        let test_dir = TestDir::new("navigator-selected-replaced-during-open");
        let target_dir = test_dir.0.join("notes");
        fs::create_dir(&target_dir).unwrap();
        let dir = target_dir.clone();
        let mut replaced = false;
        set_scope_test_hook(move |event, path| {
            if event == ScopeEvent::AfterAcquire && path == dir && !replaced {
                fs::remove_dir(path).unwrap();
                fs::create_dir(path).unwrap();
                replaced = true;
            }
        });

        let scope = must_scope(Scope::notes(&path_bytes(&target_dir), None));
        assert!(scope.current_dir());
    }

    #[test]
    fn place_notes_rejects_stale_settings_before_aliasing() {
        let test_dir = TestDir::new("navigator-place-stale-settings");
        let settings_dir = test_dir.0.join("settings");
        let source_dir = test_dir.0.join("source");
        fs::create_dir(&settings_dir).unwrap();
        fs::create_dir(&source_dir).unwrap();
        let settings = must_scope(Scope::loop_file(&path_bytes(
            &settings_dir.join("loop.json"),
        )));
        let source = must_scope(Scope::notes(&path_bytes(&source_dir), None));
        fs::remove_dir(&settings_dir).unwrap();
        fs::create_dir(&settings_dir).unwrap();

        let result = Scope::place_notes(&path_bytes(&settings_dir), &settings, Some(&source));
        assert!(matches!(result, Err(error) if error.stale));
    }

    #[test]
    fn place_notes_rejects_stale_source_before_aliasing() {
        let test_dir = TestDir::new("navigator-place-stale-source");
        let settings_dir = test_dir.0.join("settings");
        let source_dir = test_dir.0.join("source");
        fs::create_dir(&settings_dir).unwrap();
        fs::create_dir(&source_dir).unwrap();
        let settings = must_scope(Scope::loop_file(&path_bytes(
            &settings_dir.join("loop.json"),
        )));
        let source = must_scope(Scope::notes(&path_bytes(&source_dir), None));
        fs::remove_dir(&source_dir).unwrap();
        fs::create_dir(&source_dir).unwrap();

        let result = Scope::place_notes(&path_bytes(&source_dir), &settings, Some(&source));
        assert!(matches!(result, Err(error) if error.stale));
    }

    fn replace_with_file_during_open(target: PathBuf, settings: Option<PathBuf>) {
        let mut replaced = false;
        let mut restored = false;
        set_scope_test_hook(move |event, dir| {
            if dir != target || restored {
                return;
            }
            if event == ScopeEvent::BeforeAcquire && !replaced {
                if let Some(settings) = &settings {
                    fs::rename(settings, settings.with_extension("old")).unwrap();
                    fs::create_dir(settings).unwrap();
                }
                fs::remove_dir(dir).unwrap();
                fs::write(dir, b"selected file").unwrap();
                replaced = true;
            }
            if event == ScopeEvent::AfterAcquire && replaced {
                fs::remove_file(dir).unwrap();
                fs::create_dir(dir).unwrap();
                restored = true;
            }
        });
    }

    #[test]
    fn scope_open_retries_after_the_selected_directory_becomes_a_file() {
        let test_dir = TestDir::new("navigator-open-file-retry");
        let dir = test_dir.0.join("notes");
        fs::create_dir(&dir).unwrap();
        replace_with_file_during_open(dir.clone(), None);

        let scope = must_scope(Scope::notes(&path_bytes(&dir), None));
        assert!(scope.current_dir());
    }

    #[test]
    fn dir_lock_rejects_a_file_as_a_directory() {
        let test_dir = TestDir::new("navigator-lock-file");
        let file = test_dir.0.join("notes");
        fs::write(&file, b"file").unwrap();

        let result = DirLock::acquire(&file, true);
        assert!(matches!(result, Err(error) if error.kind() == std::io::ErrorKind::NotADirectory));
    }

    #[test]
    fn recover_loop_retries_when_its_directory_is_replaced() {
        let test_dir = TestDir::new("navigator-recover-loop-stale");
        let dir = test_dir.0.join("locked");
        fs::create_dir(&dir).unwrap();
        let path = path_bytes(&dir.join("loop.json")).into_owned();
        let scope = must_scope(Scope::loop_file(&path));

        fs::remove_dir(&dir).unwrap();
        fs::create_dir(&dir).unwrap();

        assert!(matches!(scope.recover_loop(), Ok(Setup::Retry)));
    }

    #[test]
    fn recover_loop_retries_when_referenced_scope_becomes_stale() {
        let test_dir = TestDir::new("navigator-recover-loop-referenced-stale");
        let settings_dir = test_dir.0.join("settings");
        let notes_dir = test_dir.0.join("notes");
        fs::create_dir(&settings_dir).unwrap();
        fs::create_dir(&notes_dir).unwrap();
        let scope = must_scope(Scope::loop_file(&path_bytes(
            &settings_dir.join("loop.json"),
        )));
        scope.publish_ref(&path_bytes(&notes_dir)).ok().unwrap();

        replace_with_file_during_open(notes_dir, Some(settings_dir));
        assert!(matches!(scope.recover_loop(), Ok(Setup::Retry)));
    }

    #[test]
    fn recover_referenced_retries_when_its_directory_is_replaced() {
        let test_dir = TestDir::new("navigator-recover-referenced-stale");
        let dir = test_dir.0.join("locked");
        fs::create_dir(&dir).unwrap();
        let loop_path = dir.join("loop.json");
        let scope = must_scope(Scope::loop_file(&path_bytes(&loop_path)));
        let notes = must_scope(Scope::notes(&path_bytes(&dir), Some(&scope)));

        fs::remove_dir(&dir).unwrap();
        fs::create_dir(&dir).unwrap();

        let reference = dir.join("reference");
        assert!(matches!(
            scope.recover_referenced(&reference, &notes),
            Ok(Setup::Retry)
        ));
    }

    #[test]
    fn replay_leaves_a_journal_when_the_held_settings_scope_is_replaced() {
        let test_dir = TestDir::new("navigator-replay-held-stale");
        let dir = test_dir.0.join("locked");
        fs::create_dir(&dir).unwrap();
        let loop_path = dir.join("loop.json");
        let settings = must_scope(Scope::loop_file(&path_bytes(&loop_path)));
        let notes = must_scope(Scope::notes(&path_bytes(&dir), Some(&settings)));
        let plan = empty_plan(&dir, Some(&loop_path));

        fs::remove_dir(&dir).unwrap();
        fs::create_dir(&dir).unwrap();

        let journal = dir.join("journal");
        fs::write(&journal, b"journal").unwrap();
        assert!(
            notes
                .replay(&journal, &plan, false, Some(&settings))
                .is_ok()
        );
        assert!(journal.is_file());
    }

    #[test]
    fn replay_leaves_a_journal_when_referenced_settings_scope_is_stale() {
        let test_dir = TestDir::new("navigator-replay-referenced-stale");
        let notes_dir = test_dir.0.join("notes");
        let settings_dir = test_dir.0.join("settings");
        fs::create_dir(&notes_dir).unwrap();
        fs::create_dir(&settings_dir).unwrap();
        let notes = must_scope(Scope::notes(&path_bytes(&notes_dir), None));
        let loop_path = settings_dir.join("loop.json");
        let plan = empty_plan(&notes_dir, Some(&loop_path));

        fs::remove_dir(&notes_dir).unwrap();
        fs::create_dir(&notes_dir).unwrap();

        let journal = notes_dir.join("journal");
        fs::write(&journal, b"journal").unwrap();
        assert!(notes.replay(&journal, &plan, false, None).is_ok());
        assert!(journal.is_file());
    }
}
