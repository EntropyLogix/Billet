mod receive_tip;

use super::*;
use crate::close;
use serde_json::Value;
use std::collections::BTreeSet;

use receive_tip::ReplayResult;

const USAGE: &[u8] = b"usage: blt-loop contribute ID [--force]";

struct Contribution<'a> {
    fork: &'a Sync,
    item: &'a issue::Issue,
    branch: Vec<u8>,
    remote_old: Vec<u8>,
    number: Vec<u8>,
}

fn normal_url(url: &[u8]) -> &[u8] {
    let url = url.strip_suffix(b"/").unwrap_or(url);
    url.strip_suffix(b".git").unwrap_or(url)
}

fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || data.len() < needle.len() {
        return None;
    }
    data.windows(needle.len()).position(|w| w == needle)
}

fn scp_like(url: &[u8]) -> bool {
    match url.iter().position(|b| *b == b'@') {
        Some(at) => url[at + 1..].contains(&b':'),
        None => false,
    }
}

fn repo_ref(url: &[u8]) -> Vec<u8> {
    let url = normal_url(url);
    if let Some(pos) = find(url, b"://") {
        let rest = &url[pos + 3..];
        let host = rest.split(|b| *b == b'/').next().unwrap_or_default();
        let host = host.rsplit(|b| *b == b'@').next().unwrap_or_default();
        let path = match rest.iter().position(|b| *b == b'/') {
            Some(at) => &rest[at + 1..],
            None => rest,
        };
        if host == b"github.com" {
            return path.to_vec();
        }
        return cat(&[host, b"/", path]);
    }
    if scp_like(url) {
        let rest = &url[url.iter().position(|b| *b == b'@').unwrap_or(0) + 1..];
        let host = rest.split(|b| *b == b':').next().unwrap_or_default();
        let path = rest.get(host.len() + 1..).unwrap_or_default();
        if host == b"github.com" {
            return path.to_vec();
        }
        return cat(&[host, b"/", path]);
    }
    url.to_vec()
}

fn owner_of(url: &[u8]) -> Vec<u8> {
    let url = normal_url(url);
    if let Some(pos) = find(url, b"://") {
        let rest = &url[pos + 3..];
        let path = match rest.iter().position(|b| *b == b'/') {
            Some(at) => &rest[at + 1..],
            None => rest,
        };
        return path
            .split(|b| *b == b'/')
            .next()
            .unwrap_or_default()
            .to_vec();
    }
    if scp_like(url) {
        let path = &url[url.iter().position(|b| *b == b':').unwrap_or(0) + 1..];
        return path
            .split(|b| *b == b'/')
            .next()
            .unwrap_or_default()
            .to_vec();
    }
    Vec::new()
}

fn secret(path: &[u8]) -> bool {
    let base = path.rsplit(|b| *b == b'/').next().unwrap_or(path);
    if base == b".env" || base.starts_with(b".env.") {
        return true;
    }
    for suffix in [b".pem".as_slice(), b".key", b".p12", b".pfx"] {
        if base.ends_with(suffix) {
            return true;
        }
    }
    matches!(
        base,
        b"id_rsa" | b"id_dsa" | b"id_ecdsa" | b"id_ed25519" | b"credentials.json"
    )
}

fn gate_command(line: &[u8]) -> Option<Vec<u8>> {
    gate_command_tail(line, |b| matches!(b, b' ' | b'\t' | b'\r' | 0x0b | 0x0c))
}

fn body_gate_command(line: &[u8]) -> Option<Vec<u8>> {
    gate_command_tail(line, |b| matches!(b, b' ' | b'\t'))
}

fn gate_command_tail(line: &[u8], tail: impl Fn(u8) -> bool) -> Option<Vec<u8>> {
    let rest = line.strip_prefix(b"- [ ] `")?;
    let end = rest.iter().position(|b| *b == b'`')?;
    if !rest[end + 1..].iter().all(|b| tail(*b)) {
        return None;
    }
    Some(rest[..end].to_vec())
}

fn trim_blank(text: &[u8]) -> Vec<u8> {
    let lines: Vec<&[u8]> = text.split(|b| *b == b'\n').collect();
    let blank = |line: &[u8]| {
        line.iter()
            .all(|b| matches!(b, b' ' | b'\t' | b'\r' | 0x0b | 0x0c))
    };
    let mut first = 0;
    while first < lines.len() && blank(lines[first]) {
        first += 1;
    }
    let mut last = lines.len();
    while last > first && blank(lines[last - 1]) {
        last -= 1;
    }
    lines[first..last].join(&b'\n')
}

fn code_commit_notes(notes: &str) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for line in notes.split('\n') {
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        let Some(mark) = rest.find(" UTC ") else {
            continue;
        };
        let stamp = &rest[..mark];
        let mut fields = stamp.split(' ');
        let (Some(day), Some(time), None) = (fields.next(), fields.next(), fields.next()) else {
            continue;
        };
        if day.is_empty() || time.is_empty() {
            continue;
        }
        let Some(list) = rest[mark + 5..].strip_prefix("closer: code commits: ") else {
            continue;
        };
        out.push(list.as_bytes().to_vec());
    }
    out
}

fn split_pair(line: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let white = |b: u8| matches!(b, b' ' | b'\t');
    let start = line.iter().position(|b| !white(*b))?;
    let line = &line[start..];
    let end = line.iter().position(|b| white(*b)).unwrap_or(line.len());
    let hash = line[..end].to_vec();
    let rest = &line[end..];
    let Some(start2) = rest.iter().position(|b| !white(*b)) else {
        return Some((hash, Vec::new()));
    };
    let rest = &rest[start2..];
    let end2 = rest
        .iter()
        .rposition(|b| !white(*b))
        .map(|p| p + 1)
        .unwrap_or(rest.len());
    Some((hash, rest[..end2].to_vec()))
}

fn last_lines(data: &[u8], n: usize) -> Vec<u8> {
    let data = data.strip_suffix(b"\n").unwrap_or(data);
    let lines: Vec<&[u8]> = data.split(|b| *b == b'\n').collect();
    let start = lines.len().saturating_sub(n);
    let mut out = lines[start..].join(&b'\n');
    while out.last() == Some(&b'\n') {
        out.pop();
    }
    out
}

#[cfg(any(windows, test))]
fn git_for_windows_sh(git: &Path, check_exec: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let mut roots = Vec::new();
    let mut push_root = |path: PathBuf| {
        let plain = crate::paths::plain(&path).into_owned();
        if !roots.contains(&plain) {
            roots.push(plain);
        }
    };
    let mut add_from_exe = |exe: &Path| {
        let Some(dir) = exe.parent() else {
            return;
        };
        let Some(up1) = dir.parent() else {
            return;
        };
        push_root(up1.to_path_buf());
        if dir
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("bin"))
            && let Some(up2) = up1.parent()
        {
            push_root(up2.to_path_buf());
        }
    };
    add_from_exe(git);
    if let Ok(resolved) = crate::paths::canonical(git) {
        add_from_exe(&resolved);
    }
    for root in &roots {
        for candidate in [
            root.join("usr").join("bin").join("sh.exe"),
            root.join("bin").join("sh.exe"),
        ] {
            if check_exec(&candidate) {
                return Some(crate::paths::plain(&candidate).into_owned());
            }
        }
    }
    None
}

impl Sync {
    pub(super) fn check_contribute_remotes(&mut self, upstream: &[u8]) -> Result<Vec<u8>, u8> {
        let origin =
            Self::out_null(&mut self.git(&self.main.clone(), &[b"remote", b"get-url", b"origin"]));
        let Some((origin, true)) = origin else {
            return Err(self.run_again(
                b"there is no remote origin for your fork.",
                b"git remote add origin URL (your fork)",
            ));
        };
        let origin = trimmed(&origin).to_vec();
        if normal_url(&origin) == normal_url(upstream) {
            return Err(self.run_again(
                b"origin is the upstream repository, not your fork.",
                b"point origin to your fork (git remote set-url origin URL)",
            ));
        }
        if crate::on_path("gh", Some(&self.root)).is_none() {
            return Err(self.stop(
                b"gh is required but not installed",
                &cat(&[
                    b"install gh and run gh auth login, then run ",
                    &self.again(),
                    b" again",
                ]),
            ));
        }
        self.require_gh(b"auth status", &[b"auth", b"status"])?;
        self.require_gh(
            b"pr list",
            &[
                b"pr",
                b"list",
                b"--repo",
                b"owner/repo",
                b"--head",
                b"branch",
                b"--state",
                b"open",
                b"--json",
                b"url",
                b"--jq",
                b".",
            ],
        )?;
        self.require_gh(
            b"pr edit",
            &[
                b"pr",
                b"edit",
                b"--title",
                b"title",
                b"--body-file",
                b"file",
            ],
        )?;
        self.require_gh(
            b"pr create",
            &[
                b"pr",
                b"create",
                b"--repo",
                b"owner/repo",
                b"--base",
                b"main",
                b"--head",
                b"branch",
                b"--title",
                b"title",
                b"--body-file",
                b"file",
            ],
        )?;
        let mut auth = match self.tool("gh") {
            Some(cmd) => cmd,
            None => return Err(2),
        };
        auth.arg("auth").arg("status");
        if !Self::quiet(&mut auth) {
            return Err(self.stop(
                b"gh is not logged in (gh auth status failed).",
                &cat(&[b"gh auth login, then run ", &self.again(), b" again"]),
            ));
        }
        Ok(origin)
    }

    fn gh_supports(&self, feature: &[u8], args: &[&[u8]]) -> bool {
        let Some(mut cmd) = self.tool("gh") else {
            return false;
        };
        for arg in args {
            cmd.arg(os_from_bytes(arg));
        }
        cmd.arg("--help")
            .env("GH_PAGER", "cat")
            .env("GH_FORCE_TTY", "")
            .env("NO_COLOR", "1")
            .env("LC_ALL", "C")
            .stdin(Stdio::null());
        let Some((data, ok)) = Self::merged(cmd) else {
            return false;
        };
        if !ok {
            return false;
        }
        let usage = cat(&[b"  gh ", feature, b" "]);
        data.split(|b| *b == b'\n').any(|line| {
            line.strip_prefix(usage.as_slice())
                .and_then(|rest| rest.first())
                .is_some_and(|b| matches!(b, b'<' | b'[' | b'{'))
        })
    }

    fn gh_version(&self) -> Vec<u8> {
        let Some(mut cmd) = self.tool("gh") else {
            return b"gh (version not found)".to_vec();
        };
        cmd.arg("--version").env("LC_ALL", "C").stdin(Stdio::null());
        let first = Self::out_null(&mut cmd)
            .map(|(data, _)| {
                data.split(|b| *b == b'\n')
                    .next()
                    .unwrap_or_default()
                    .to_vec()
            })
            .unwrap_or_default();
        if first.is_empty() {
            b"gh (version not found)".to_vec()
        } else {
            first
        }
    }

    fn require_gh(&self, feature: &[u8], args: &[&[u8]]) -> Result<(), u8> {
        if self.gh_supports(feature, args) {
            return Ok(());
        }
        let message = cat(&[
            &self.gh_version(),
            b" does not support the gh ",
            feature,
            b" options that contribute needs.",
        ]);
        Err(self.stop(
            &message,
            &cat(&[b"update gh, then run ", &self.again(), b" again"]),
        ))
    }

    pub(super) fn contribute(&mut self, item: issue::Issue, force: bool) -> Result<(), u8> {
        self.start_steps(vec![
            crate::text::steps::Step::new("prepare", "check the fork and sync with upstream", None),
            crate::text::steps::Step::new("build the branch", "", None),
            crate::text::steps::Step::new("check the files", "", None),
            crate::text::steps::Step::new(
                "run the gates",
                "commands in .github/pull_request_template.md",
                Some("a few minutes".to_string()),
            ),
            crate::text::steps::Step::new("push the branch to the fork", "", None),
            crate::text::steps::Step::new("open or update the pull request", "", None),
        ]);
        let lock = ForkLock::acquire(self)?;
        self.acquire_hold()?;
        let (up_url, origin_url) = self.checks()?;
        self.sync_run(&lock, false)?;
        let item = issue::load_at(
            &os_from_bytes(item.key.as_bytes()),
            self.root.clone(),
            self.registry.clone(),
        )?;
        self.contribution = Some(item.id.clone().into_bytes());
        lock.mark(self);
        if self.up.closed.contains_key(item.key.as_bytes()) {
            let number = self
                .up
                .closed
                .get(item.key.as_bytes())
                .and_then(Option::as_deref)
                .unwrap_or_default();
            say(&cat(&[
                item.id.as_bytes(),
                b" is already upstream as ",
                self.prefix.as_bytes(),
                number,
                b".",
            ]));
            say(b"");
            say(b"Next: none");
            return Ok(());
        }
        if item.status != "closed" {
            let message = cat(&[
                item.id.as_bytes(),
                b" is ",
                item.status.as_bytes(),
                b": only a closed issue goes upstream.",
            ]);
            return Err(self.stop(&message, &status::next_step(&item, &self.loop_name)));
        }
        lock.clear();
        self.begin_step(1);
        let mut add = self.git(
            &self.main.clone(),
            &[
                b"worktree",
                b"add",
                b"-q",
                b"--detach",
                &path_bytes(&self.work),
                &self.upref,
            ],
        );
        let made = Self::quiet(&mut add);
        self.sig()?;
        if !made {
            return Err(self.refuse(
                &cat(&[
                    b"cannot make a temporary worktree in ",
                    &path_bytes(&self.tmp()),
                    b".",
                ]),
                &[],
            ));
        }
        self.read_upstream();
        self.sig()?;
        let code = self.code_commits(&item)?;
        self.dependencies(&item)?;
        self.sig()?;
        let con = self.branch(&item, &code)?;
        self.sig()?;
        self.begin_step(2);
        con.files(force)?;
        self.sig()?;
        self.begin_step(3);
        con.gates()?;
        self.sig()?;
        self.begin_step(4);
        con.push()?;
        self.sig()?;
        self.begin_step(5);
        con.pull_request(&up_url, origin_url.as_deref().unwrap_or_default())?;
        say(b"");
        say(&cat(&[
            b"Next: after the merge, ",
            &self.loop_cmd(),
            b" sync",
        ]));
        Ok(())
    }

    fn show_at(
        &self,
        id: &[u8],
        dir: &Path,
        blt_dir: Option<&Path>,
        silent: bool,
    ) -> Option<Value> {
        let mut cmd = command("blt", dir).ok()?;
        cmd.arg("show").arg(os_from_bytes(id)).arg("--json");
        match blt_dir {
            Some(dir) => {
                cmd.env("BLT_DIR", dir.as_os_str());
            }
            None => {
                if let Some(dir) = &self.registry {
                    cmd.env("BLT_DIR", os_from_bytes(dir));
                }
            }
        }
        let (out, ok) = if silent {
            Self::out_null(&mut cmd)?
        } else {
            Self::out(&mut cmd)?
        };
        if !ok {
            return None;
        }
        serde_json::from_slice(&out).ok()
    }

    fn code_commits(&self, item: &issue::Issue) -> Result<Vec<Vec<u8>>, u8> {
        let notes = code_commit_notes(&item.notes);
        let by_hand = |message: &[u8]| {
            self.stop(
                message,
                &cat(&[
                    b"a person sends ",
                    item.id.as_bytes(),
                    b" by hand (see CONTRIBUTING.md, Send a change)",
                ]),
            )
        };
        if notes.iter().all(|note| note.is_empty()) {
            return Err(by_hand(&cat(&[
                item.id.as_bytes(),
                b" has no recorded code commit (it was closed before blt-loop recorded it).",
            ])));
        }
        let range_out = Self::out(&mut self.git(
            &self.main.clone(),
            &[
                b"rev-list",
                b"--reverse",
                b"--no-merges",
                &cat(&[&self.upref, b"..refs/heads/", &self.mb]),
            ],
        ))
        .unwrap_or_default()
        .0;
        let range: Vec<Vec<u8>> = trimmed(&range_out)
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| line.to_vec())
            .collect();
        let on_main: BTreeSet<Vec<u8>> = range.iter().cloned().collect();
        let mut pairs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        for note in &notes {
            if note.as_slice() == b"none" {
                continue;
            }
            for part in note.split(|b| *b == b',') {
                let mut part = part;
                while part.first() == Some(&b' ') {
                    part = &part[1..];
                }
                if let Some(pair) = split_pair(part)
                    && !pair.0.is_empty()
                {
                    pairs.push(pair);
                }
            }
        }
        let mut code = Vec::new();
        for (hash, change) in pairs {
            self.sig()?;
            if on_main.contains(&hash) {
                code.push(hash);
                continue;
            }
            if let Some(mapped) = self.replay_commit(&hash, &on_main) {
                code.push(mapped);
                continue;
            }
            let mut found = Vec::new();
            for commit in &range {
                let parent = cat(&[commit, b"^"]);
                if close::change_of(&self.main, &parent, commit).as_deref() == Some(&change[..]) {
                    found.push(commit.clone());
                }
            }
            if found.is_empty() && self.code_covered(&hash, &change) {
                continue;
            }
            if found.len() != 1 {
                return Err(by_hand(&cat(&[
                    b"the code commit ",
                    &hash,
                    b" of ",
                    item.id.as_bytes(),
                    b" is not on ",
                    &self.mb,
                    b": no single commit in ",
                    &self.upname,
                    b"..",
                    &self.mb,
                    b" has its change.",
                ])));
            }
            code.push(found.into_iter().next().unwrap_or_default());
        }
        Ok(code)
    }

    fn replay_commit(&self, start: &[u8], on_main: &BTreeSet<Vec<u8>>) -> Option<Vec<u8>> {
        let target = self.common.join("blt-loop-fork-replay");
        let meta = fs::metadata(&target).ok()?;
        if meta.len() == 0 {
            return None;
        }
        let data = fs::read(&target).ok()?;
        let mut reachable: BTreeSet<Vec<u8>> = [start.to_vec()].into_iter().collect();
        let mut matched: BTreeSet<Vec<u8>> = BTreeSet::new();
        for line in data.split(|b| *b == b'\n') {
            let fields: Vec<&[u8]> = line
                .split(|b| b.is_ascii_whitespace())
                .filter(|f| !f.is_empty())
                .collect();
            let [old, new] = fields.as_slice() else {
                continue;
            };
            if reachable.contains(*old) {
                reachable.insert(new.to_vec());
                if on_main.contains(*new) {
                    matched.insert(new.to_vec());
                }
            }
        }
        if matched.len() == 1 {
            matched.into_iter().next()
        } else {
            None
        }
    }

    fn code_covered(&self, commit: &[u8], change: &[u8]) -> bool {
        let verify = cat(&[commit, b"^{commit}"]);
        let (out, ok) = Self::out(&mut self.git_wt(&[b"rev-parse", b"-q", b"--verify", &verify]))
            .unwrap_or_default();
        if !ok || trimmed(&out) != commit {
            return false;
        }
        let parent_rev = cat(&[commit, b"^"]);
        let (parent, ok) =
            Self::out(&mut self.git_wt(&[b"rev-parse", b"-q", b"--verify", &parent_rev]))
                .unwrap_or_default();
        let parent = trimmed(&parent).to_vec();
        if !ok || parent.is_empty() {
            return false;
        }
        if close::change_of(&self.main, &parent, commit).as_deref() != Some(change) {
            return false;
        }
        let Some(source) = self.filtered(commit, PickFilter::Registry) else {
            return false;
        };
        let (tree, ok) = Self::out(&mut self.git_wt(&[b"rev-parse", &cat(&[&source, b"^{tree}"])]))
            .unwrap_or_default();
        if !ok {
            return false;
        }
        let (base_tree, ok) =
            Self::out(&mut self.git_wt(&[b"rev-parse", &cat(&[&parent, b"^{tree}"])]))
                .unwrap_or_default();
        if !ok || trimmed(&tree) == trimmed(&base_tree) {
            return false;
        }
        if !self.builtin_merge() {
            return false;
        }
        let mut pick = self.git_opts(
            &[
                b"core.attributesFile=/dev/null",
                b"core.fsmonitor=false",
                b"submodule.recurse=false",
                b"rerere.enabled=false",
            ],
            &[b"cherry-pick", b"-n", &source],
        );
        pick.env("GIT_ATTR_NOSYSTEM", "1");
        if !Self::quiet(&mut pick) {
            return false;
        }
        let (picked, ok) = Self::out(&mut self.git_wt(&[b"write-tree"])).unwrap_or_default();
        let (up_tree, ok_up) =
            Self::out(&mut self.git_wt(&[b"rev-parse", &cat(&[&self.upref, b"^{tree}"])]))
                .unwrap_or_default();
        let covered = ok && ok_up && trimmed(&picked) == trimmed(&up_tree);
        if !covered {
            return false;
        }
        Self::quiet(&mut self.git_wt(&[b"reset", b"-q", b"--hard", &self.upref]))
    }

    fn builtin_merge(&self) -> bool {
        let mut cmd = self.git_wt(&[
            b"config",
            b"--name-only",
            b"--get-regexp",
            b"^merge\\..+\\.driver$",
        ]);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        cmd.status().map(|s| s.code() == Some(1)).unwrap_or(false)
    }

    fn dependencies(&self, item: &issue::Issue) -> Result<(), u8> {
        let mut bad: Vec<Vec<u8>> = Vec::new();
        for dep in &item.depends_on {
            let Some(info) = self.show_at(dep.as_bytes(), &self.root, None, true) else {
                continue;
            };
            let key = info.get("key").and_then(Value::as_str).unwrap_or_default();
            if self.up.closed.contains_key(key.as_bytes()) {
                continue;
            }
            let id = info.get("id").and_then(Value::as_str).unwrap_or_default();
            bad.push(id.as_bytes().to_vec());
        }
        if bad.is_empty() {
            return Ok(());
        }
        let verb: &[u8] = if bad.len() == 1 {
            b"which is not upstream"
        } else {
            b"which are not upstream"
        };
        let mut joined = Vec::new();
        for (index, id) in bad.iter().enumerate() {
            if index > 0 {
                joined.extend_from_slice(b", ");
            }
            joined.extend_from_slice(id);
        }
        let message = cat(&[
            item.id.as_bytes(),
            b" depends on ",
            &joined,
            b", ",
            verb,
            b".",
        ]);
        let next = cat(&[
            &self.loop_cmd(),
            b" contribute ",
            &bad[0],
            b" first; after its merge, ",
            &self.loop_cmd(),
            b" sync, then ",
            &self.loop_cmd(),
            b" contribute ",
            item.id.as_bytes(),
        ]);
        Err(self.stop(&message, &next))
    }

    fn short(&self, rev: &[u8]) -> Vec<u8> {
        Self::out(&mut self.git(&self.main.clone(), &[b"rev-parse", b"--short=7", rev]))
            .map(|(data, _)| trimmed(&data).to_vec())
            .unwrap_or_default()
    }

    fn branch<'a>(
        &'a self,
        item: &'a issue::Issue,
        code: &[Vec<u8>],
    ) -> Result<Contribution<'a>, u8> {
        let key = item.key.as_bytes();
        let id = item.id.as_bytes();
        let mut con = Contribution {
            fork: self,
            item,
            branch: cat(&[b"contribute/", key]),
            remote_old: Vec::new(),
            number: Vec::new(),
        };
        let refname = cat(&[b"refs/heads/", &con.branch]);
        let (remote, ok) =
            Self::merged(self.git(&self.main.clone(), &[b"ls-remote", b"origin", &refname]))
                .unwrap_or_default();
        self.sig()?;
        if !ok {
            return Err(self.refuse(
                b"git ls-remote origin failed:",
                &[
                    trimmed(&remote).to_vec(),
                    cat(&[
                        b"Next: fix the cause (access to origin), then run ",
                        &self.again(),
                        b" again",
                    ]),
                ],
            ));
        }
        con.remote_old = trimmed(&remote)
            .split(|b| *b == b'\n')
            .next()
            .unwrap_or_default()
            .split(|b| *b == b'\t')
            .next()
            .unwrap_or_default()
            .to_vec();
        let local = Self::out(&mut self.git(
            &self.main.clone(),
            &[b"rev-parse", b"-q", b"--verify", &refname],
        ))
        .map(|(data, _)| trimmed(&data).to_vec())
        .unwrap_or_default();
        if !con.remote_old.is_empty() && con.remote_old != local {
            let received = con.receive_tip(&local);
            self.sig()?;
            match received {
                Ok(()) => {}
                Err(ReplayResult::Limit) => {
                    return Err(self.stop(
                        &cat(&[
                            b"the search limit was reached while checking the tip of ",
                            &con.branch,
                            b". Nothing was pushed.",
                        ]),
                        &cat(&[b"check the tip by hand before sending ", id, b" again"]),
                    ));
                }
                Err(_) => {
                    return Err(self.stop(
                        &cat(&[
                            b"origin has a commit on ",
                            &con.branch,
                            b" that blt-loop did not push: ",
                            &con.remote_old[..7.min(con.remote_old.len())],
                            b".",
                        ]),
                        &cat(&[
                            b"take it into main, or delete the branch on origin, then run ",
                            &self.again(),
                            b" again",
                        ]),
                    ));
                }
            }
            if !Self::quiet(&mut self.git_wt(&[b"reset", b"-q", b"--hard", &self.upref])) {
                return Err(self.refuse(
                    &cat(&[
                        b"cannot restore the temporary worktree in ",
                        &path_bytes(&self.tmp()),
                        b".",
                    ]),
                    &[],
                ));
            }
        }
        let verb: &[u8] = if !con.remote_old.is_empty() || !local.is_empty() {
            b"rebuilt from"
        } else {
            b"from"
        };
        say(&cat(&[
            b"Branch: ",
            &con.branch,
            b" ",
            verb,
            b" ",
            &self.upname,
            b" ",
            &self.short(&self.upref),
        ]));
        for commit in code {
            self.sig()?;
            let subject = Self::out(
                &mut self.git(&self.main.clone(), &[b"log", b"-1", b"--format=%s", commit]),
            )
            .map(|(data, _)| trimmed(&data).to_vec())
            .unwrap_or_default();
            match self.pick(commit, PickFilter::Registry) {
                Err(conflicts) => {
                    let mut joined = Vec::new();
                    for (index, part) in conflicts.iter().enumerate() {
                        if index > 0 {
                            joined.extend_from_slice(b", ");
                        }
                        joined.extend_from_slice(part);
                    }
                    let message = cat(&[
                        b"commit ",
                        &self.short(commit),
                        b" (",
                        &subject,
                        b") of ",
                        id,
                        b" does not apply to ",
                        &self.upname,
                        b": conflict in ",
                        &joined,
                        b". Main is unchanged.",
                    ]);
                    let next = cat(&[
                        b"Next: find the local change that ",
                        id,
                        b" builds on; if it is another issue, run ",
                        &self.loop_cmd(),
                        b" contribute with that issue first",
                    ]);
                    return Err(self.refuse(&message, &[next]));
                }
                Ok(true) => {
                    let tip = Self::out(&mut self.git_wt(&[b"rev-parse", b"--short=7", b"HEAD"]))
                        .map(|(data, _)| trimmed(&data).to_vec())
                        .unwrap_or_default();
                    say(&cat(&[b"Picked: ", &tip, b" ", &subject]));
                }
                Ok(false) => {}
            }
        }
        let main_ref = cat(&[b"refs/heads/", &self.mb]);
        for state in [&b"open"[..], &b"closed"[..]] {
            let path = cat(&[self.reg_rel.as_bytes(), b"/", state, b"/", key, b".md"]);
            let spec = cat(&[&main_ref, b":", &path]);
            if Self::quiet(&mut self.git(&self.main.clone(), &[b"cat-file", b"-e", &spec])) {
                let _ = Self::quiet(&mut self.git_wt(&[b"checkout", &main_ref, b"--", &path]));
            } else {
                let _ = Self::quiet(&mut self.git_wt(&[
                    b"rm",
                    b"-q",
                    b"-f",
                    b"--ignore-unmatch",
                    b"--",
                    &path,
                ]));
            }
        }
        let docs = cat(&[self.reg_rel.as_bytes(), b"/docs/", key]);
        let _ = Self::quiet(&mut self.git_wt(&[
            b"rm",
            b"-r",
            b"-q",
            b"-f",
            b"--ignore-unmatch",
            b"--",
            &docs,
        ]));
        let docs_spec = cat(&[&main_ref, b":", &docs]);
        if Self::quiet(&mut self.git(&self.main.clone(), &[b"cat-file", b"-e", &docs_spec])) {
            let _ = Self::quiet(&mut self.git_wt(&[b"checkout", &main_ref, b"--", &docs]));
        }
        if !Self::inherit(&mut self.git_wt(&[b"diff", b"--cached", b"--quiet"])) {
            let title = cat(&[b"Close ", item.title.as_bytes()]);
            if !Self::quiet(&mut self.git_wt(&[b"commit", b"-q", b"--no-verify", b"-m", &title])) {
                return Err(self.stop(
                    b"the commit of the issue files failed.",
                    &cat(&[b"fix the cause, then run ", &self.again(), b" again"]),
                ));
            }
            let tip = Self::out(&mut self.git_wt(&[b"rev-parse", b"--short=7", b"HEAD"]))
                .map(|(data, _)| trimmed(&data).to_vec())
                .unwrap_or_default();
            say(&cat(&[b"Committed: ", &tip, b" ", &title]));
        }
        let file = cat(&[self.reg_rel.as_bytes(), b"/closed/", key, b".md"]);
        let data = fs::read(self.work.join(os_from_bytes(&file))).unwrap_or_default();
        con.number = number_of(&data).map(<[u8]>::to_vec).unwrap_or_default();
        let want = self.up.max + 1;
        if self.up.open.contains_key(key)
            || self.up.closed.contains_key(key)
            || con.number == want.to_string().as_bytes()
        {
            say(b"numbers: no change");
        } else {
            let want_text = want.to_string();
            let mut cmd = match command("blt", &self.work) {
                Ok(cmd) => cmd,
                Err(_) => return Err(2),
            };
            cmd.arg("update")
                .arg(os_from_bytes(key))
                .arg("--number")
                .arg(&want_text)
                .env("BLT_DIR", self.work.join(&self.reg_rel).as_os_str());
            if !Self::quiet(&mut cmd) {
                return Err(self.stop(
                    &cat(&[
                        b"blt update ",
                        key,
                        b" --number ",
                        want_text.as_bytes(),
                        b" failed on the branch.",
                    ]),
                    &cat(&[b"fix the cause, then run ", &self.again(), b" again"]),
                ));
            }
            say(&cat(&[
                self.prefix.as_bytes(),
                &con.number,
                b" (",
                key,
                b") -> ",
                self.prefix.as_bytes(),
                want_text.as_bytes(),
            ]));
            con.number = want_text.into_bytes();
            let _ = Self::quiet(&mut self.git_wt(&[b"add", b"--", &file]));
            let title = cat(&[b"Renumber ", item.title.as_bytes()]);
            if !Self::quiet(&mut self.git_wt(&[
                b"commit",
                b"-q",
                b"--no-verify",
                b"-m",
                &title,
                b"--",
                &file,
            ])) {
                return Err(self.stop(
                    b"the commit of the new number failed.",
                    &cat(&[b"fix the cause, then run ", &self.again(), b" again"]),
                ));
            }
            let tip = Self::out(&mut self.git_wt(&[b"rev-parse", b"--short=7", b"HEAD"]))
                .map(|(data, _)| trimmed(&data).to_vec())
                .unwrap_or_default();
            say(&cat(&[b"Committed: ", &tip, b" ", &title]));
        }
        Ok(con)
    }
}

impl Contribution<'_> {
    fn files(&self, force: bool) -> Result<(), u8> {
        let fork = self.fork;
        let (list, _) = Sync::out(&mut fork.git_opts(
            &[b"core.quotePath=false"],
            &[
                b"diff",
                b"--name-status",
                b"--no-renames",
                &fork.upref,
                b"HEAD",
            ],
        ))
        .unwrap_or_default();
        let lines: Vec<&[u8]> = trimmed(&list)
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .collect();
        say(&cat(&[
            b"Files: ",
            lines.len().to_string().as_bytes(),
            b" changed against ",
            &fork.upname,
        ]));
        let mut secrets: Vec<Vec<u8>> = Vec::new();
        for line in lines {
            let mut fields = line.split(|b| *b == b'\t');
            let status = fields.next().unwrap_or_default();
            let one = fields.next().unwrap_or_default();
            let two = fields.next().unwrap_or_default();
            if status.is_empty() {
                continue;
            }
            let letter = status[0];
            let name = if two.is_empty() { one } else { two };
            let shown = if two.is_empty() {
                one.to_vec()
            } else {
                cat(&[one, b" -> ", two])
            };
            let mark: &[u8] = if letter != b'D' && secret(name) {
                secrets.push(name.to_vec());
                b" (looks like a secret)"
            } else {
                b""
            };
            say(&cat(&[b"  ", &[letter], b" ", &shown, mark]));
        }
        if !secrets.is_empty() && !force {
            let mut joined = Vec::new();
            for (index, name) in secrets.iter().enumerate() {
                if index > 0 {
                    joined.extend_from_slice(b", ");
                }
                joined.extend_from_slice(name);
            }
            return Err(fork.stop(
                &cat(&[b"the branch has files that look like secrets: ", &joined]),
                &cat(&[
                    &fork.loop_cmd(),
                    b" contribute ",
                    self.item.id.as_bytes(),
                    b" --force (only if these files hold no secrets)",
                ]),
            ));
        }
        Ok(())
    }

    fn gate_shell(&self) -> Option<Command> {
        #[cfg(windows)]
        let sh = crate::on_path("sh", Some(&self.fork.work)).or_else(|| {
            let git = crate::on_path("git", Some(&self.fork.work))?;
            git_for_windows_sh(&git, crate::is_executable)
        })?;
        #[cfg(not(windows))]
        let sh = crate::on_path("sh", Some(&self.fork.work))?;
        let mut cmd = Command::new(crate::paths::plain(&sh).as_ref());
        cmd.current_dir(crate::paths::plain(&self.fork.work).as_ref());
        Some(cmd)
    }

    fn gates(&self) -> Result<(), u8> {
        let fork = self.fork;
        let template = fork.work.join(".github/pull_request_template.md");
        let mut gates: Vec<Vec<u8>> = Vec::new();
        if let Ok(text) = fs::read(&template) {
            for line in text.split(|b| *b == b'\n') {
                if let Some(gate) = gate_command(line) {
                    gates.push(gate);
                }
            }
        }
        let passed_path = fork.tmp().join("passed");
        if !fork.work.is_dir() || fs::write(&passed_path, b"").is_err() {
            return Err(fork.refuse(
                &cat(&[
                    b"the temporary worktree ",
                    &path_bytes(&fork.work),
                    b" is gone.",
                ]),
                &[cat(&[b"Next: run ", &fork.again(), b" again"])],
            ));
        }
        if gates.iter().all(|gate| gate.is_empty()) {
            say(b"Gates: none (no commands in .github/pull_request_template.md)");
            return Ok(());
        }
        say(b"Gates: running");
        let gate_out = fork.tmp().join("gate.out");
        for gate in &gates {
            if gate.is_empty() {
                continue;
            }
            fork.sig()?;
            let (out, ok) = match self.gate_shell() {
                Some(mut cmd) => {
                    cmd.arg("-c")
                        .arg(os_from_bytes(gate).as_os_str())
                        .env_remove("BLT_DIR")
                        .stdin(Stdio::null());
                    if let Ok(out_file) = fs::File::create(&gate_out)
                        && let Ok(err_file) = out_file.try_clone()
                    {
                        cmd.stdout(Stdio::from(out_file))
                            .stderr(Stdio::from(err_file));
                        let ok = cmd.status().is_ok_and(|s| s.success());
                        let out = if ok {
                            Vec::new()
                        } else {
                            fs::read(&gate_out).unwrap_or_default()
                        };
                        (out, ok)
                    } else {
                        (Vec::new(), false)
                    }
                }
                None => {
                    #[cfg(windows)]
                    {
                        return Err(fork.run_again(
                            &cat(&[b"sh is required for the gate: ", gate]),
                            b"install Git for Windows or run in Git Bash",
                        ));
                    }
                    #[cfg(not(windows))]
                    {
                        (Vec::new(), false)
                    }
                }
            };
            fork.sig()?;
            if !ok {
                return Err(fork.refuse(
                    &cat(&[b"the gates fail on ", &self.branch, b":"]),
                    &[
                        gate.clone(),
                        last_lines(&out, 20),
                        cat(&[
                            b"Next: fix the cause on ",
                            &fork.mb,
                            b" as a new issue, then run ",
                            &fork.again(),
                            b" again",
                        ]),
                    ],
                ));
            }
            if let Ok(mut file) = fs::OpenOptions::new().append(true).open(&passed_path) {
                let mut line = gate.clone();
                line.push(b'\n');
                let _ = file.write_all(&line);
            }
        }
        say(b"Gates: passed");
        Ok(())
    }

    fn push(&self) -> Result<(), u8> {
        let fork = self.fork;
        let refname = cat(&[b"refs/heads/", &self.branch]);
        let tip = Sync::out(&mut fork.git_wt(&[b"rev-parse", b"HEAD"]))
            .map(|(data, _)| trimmed(&data).to_vec())
            .unwrap_or_default();
        let local_old = Sync::out(&mut fork.git(
            &fork.main.clone(),
            &[b"rev-parse", b"-q", b"--verify", &refname],
        ))
        .map(|(data, _)| trimmed(&data).to_vec())
        .unwrap_or_default();
        let made =
            Sync::quiet(&mut fork.git(&fork.main.clone(), &[b"branch", b"-f", &self.branch, &tip]));
        fork.sig()?;
        if !made {
            return Err(fork.stop(
                &cat(&[b"cannot make the branch ", &self.branch, b"."]),
                &cat(&[b"fix the cause, then run ", &fork.again(), b" again"]),
            ));
        }
        let lease = cat(&[b"--force-with-lease=", &refname, b":", &self.remote_old]);
        let spec = cat(&[&refname, b":", &refname]);
        let (out, ok) = Sync::merged(fork.git(
            &fork.main.clone(),
            &[b"push", b"-q", &lease, b"origin", &spec],
        ))
        .unwrap_or_default();
        if !ok {
            if local_old.is_empty() {
                let _ = Sync::quiet(
                    &mut fork.git(&fork.main.clone(), &[b"branch", b"-D", &self.branch]),
                );
            } else {
                let _ = Sync::quiet(&mut fork.git(
                    &fork.main.clone(),
                    &[b"branch", b"-f", &self.branch, &local_old],
                ));
            }
        }
        fork.sig()?;
        if !ok {
            return Err(fork.refuse(
                b"git push to origin failed:",
                &[
                    trimmed(&out).to_vec(),
                    cat(&[
                        b"Next: fix the cause (access to origin, gh auth login), then run ",
                        &fork.again(),
                        b" again",
                    ]),
                ],
            ));
        }
        let note: &[u8] = if !self.remote_old.is_empty() && self.remote_old != tip {
            b" (replaced)"
        } else {
            b""
        };
        say(&cat(&[b"Pushed: ", &self.branch, b" to origin", note]));
        Ok(())
    }

    fn pull_request(&self, up_url: &[u8], origin_url: &[u8]) -> Result<(), u8> {
        let fork = self.fork;
        let repo = repo_ref(up_url);
        let owner = owner_of(origin_url);
        let head = if owner.is_empty() {
            self.branch.clone()
        } else {
            cat(&[&owner, b":", &self.branch])
        };
        self.body()?;
        let next = cat(&[
            b"Next: fix the cause (access to origin, gh auth login), then run ",
            &fork.again(),
            b" again",
        ]);
        let body_path = os_from_bytes(&path_bytes(&fork.tmp().join("body.md")));
        let url = match fork.tool("gh") {
            Some(mut cmd) => {
                cmd.arg("pr")
                    .arg("list")
                    .arg("--repo")
                    .arg(os_from_bytes(&repo))
                    .arg("--head")
                    .arg(os_from_bytes(&self.branch))
                    .arg("--state")
                    .arg("open")
                    .arg("--json")
                    .arg("url")
                    .arg("--jq")
                    .arg(".[0].url // empty");
                Sync::out_null(&mut cmd)
                    .and_then(|(data, ok)| ok.then(|| trimmed(&data).to_vec()))
                    .unwrap_or_default()
            }
            None => Vec::new(),
        };
        if !url.is_empty() {
            let Some(mut cmd) = fork.tool("gh") else {
                return Err(2);
            };
            cmd.arg("pr")
                .arg("edit")
                .arg(os_from_bytes(&url))
                .arg("--title")
                .arg(&self.item.title)
                .arg("--body-file")
                .arg(&body_path);
            let (out, ok) = Sync::merged(cmd).unwrap_or_default();
            fork.sig()?;
            if !ok {
                return Err(fork.refuse(b"gh pr edit failed:", &[trimmed(&out).to_vec(), next]));
            }
            say(&cat(&[b"Pull request: ", &url, b" (updated)"]));
        } else {
            let Some(mut cmd) = fork.tool("gh") else {
                return Err(2);
            };
            cmd.arg("pr")
                .arg("create")
                .arg("--repo")
                .arg(os_from_bytes(&repo))
                .arg("--base")
                .arg(os_from_bytes(&fork.mb))
                .arg("--head")
                .arg(os_from_bytes(&head))
                .arg("--title")
                .arg(&self.item.title)
                .arg("--body-file")
                .arg(&body_path);
            let (out, ok) = Sync::merged(cmd).unwrap_or_default();
            fork.sig()?;
            if !ok {
                return Err(fork.refuse(b"gh pr create failed:", &[trimmed(&out).to_vec(), next]));
            }
            let last = trimmed(&out)
                .rsplit(|b| *b == b'\n')
                .next()
                .unwrap_or_default()
                .to_vec();
            say(&cat(&[b"Pull request: ", &last, b" (opened)"]));
        }
        Ok(())
    }

    fn what(&self) -> Vec<u8> {
        let docs = self.fork.root.join(&self.item.docs);
        let review = docs.join("review");
        let mut round = OsString::new();
        if let Ok(entries) = fs::read_dir(&review) {
            let mut names: Vec<OsString> = entries
                .flatten()
                .map(|e| e.file_name())
                .filter(|name| name.as_encoded_bytes().starts_with(b"round-"))
                .collect();
            names.sort();
            if let Some(last) = names.pop() {
                round = last;
            }
        }
        if !round.is_empty() {
            let handoff = review.join(&round).join("handoff.md");
            if handoff.is_file() {
                return trim_blank(&issue::section(&handoff, "Summary"));
            }
        }
        let summary = docs.join("summary.md");
        if summary.is_file() {
            return trim_blank(&issue::section(&summary, "Work"));
        }
        Vec::new()
    }

    fn why(&self) -> Vec<u8> {
        let Some(info) = self
            .fork
            .show_at(self.item.key.as_bytes(), &self.fork.root, None, false)
        else {
            return Vec::new();
        };
        let body = info.get("body").and_then(Value::as_str).unwrap_or_default();
        let mut out: Vec<u8> = Vec::new();
        for line in body.split('\n') {
            if line.starts_with('#') {
                break;
            }
            out.extend_from_slice(line.as_bytes());
            out.push(b'\n');
        }
        trim_blank(&out)
    }

    fn body(&self) -> Result<(), u8> {
        let template = self.fork.work.join(".github/pull_request_template.md");
        let what = self.what();
        let why = self.why();
        let issue_arg = cat(&[
            self.fork.prefix.as_bytes(),
            &self.number,
            b" (",
            self.item.key.as_bytes(),
            b")",
        ]);
        let body = match fs::read(&template) {
            Ok(text) => self.body_template(&text, &issue_arg, &what, &why),
            Err(_) => cat(&[
                b"Issue: ",
                self.fork.prefix.as_bytes(),
                &self.number,
                b" (",
                self.item.key.as_bytes(),
                b")",
                b"\n\n## What changes\n\n",
                &what,
                b"\n\n## Why\n\n",
                &why,
                b"\n",
            ]),
        };
        let _ = fs::write(self.fork.tmp().join("body.md"), body);
        Ok(())
    }

    fn body_template(&self, text: &[u8], issue_arg: &[u8], what: &[u8], why: &[u8]) -> Vec<u8> {
        let passed = fs::read(self.fork.tmp().join("passed")).unwrap_or_default();
        let passed: BTreeSet<Vec<u8>> = passed
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| line.to_vec())
            .collect();
        let mut out = Vec::new();
        let mut issue_done = false;
        let mut skip = false;
        let lines: Vec<&[u8]> = text.split(|b| *b == b'\n').collect();
        let end = if lines.last() == Some(&b"".as_slice()) {
            lines.len() - 1
        } else {
            lines.len()
        };
        for line in &lines[..end] {
            if line.starts_with(b"Issue:") && !issue_done {
                out.extend_from_slice(b"Issue: ");
                out.extend_from_slice(issue_arg);
                out.push(b'\n');
                issue_done = true;
                continue;
            }
            if section_line(line, b"## What changes") {
                out.extend_from_slice(line);
                out.push(b'\n');
                out.push(b'\n');
                out.extend_from_slice(what);
                out.push(b'\n');
                out.push(b'\n');
                skip = true;
                continue;
            }
            if section_line(line, b"## Why") {
                out.extend_from_slice(line);
                out.push(b'\n');
                out.push(b'\n');
                out.extend_from_slice(why);
                out.push(b'\n');
                out.push(b'\n');
                skip = true;
                continue;
            }
            if line.starts_with(b"## ") {
                skip = false;
            }
            if skip {
                continue;
            }
            let mut line = line.to_vec();
            match body_gate_command(&line) {
                Some(cmd) if passed.contains(&cmd) => mark_checked(&mut line),
                _ => {
                    if line.starts_with(b"- [ ] With `blt`:") {
                        mark_checked(&mut line);
                    }
                }
            }
            out.extend_from_slice(&line);
            out.push(b'\n');
        }
        out
    }
}

fn section_line(line: &[u8], heading: &[u8]) -> bool {
    line.strip_prefix(heading).is_some_and(|rest| {
        rest.iter()
            .all(|b| matches!(b, b' ' | b'\t' | b'\r' | 0x0b | 0x0c))
    })
}

fn mark_checked(line: &mut [u8]) {
    if let Some(pos) = find(line, b"[ ]") {
        line[pos + 1] = b'x';
    }
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let Ok(cwd) = env::current_dir() else {
        return Ok(2);
    };
    let Ok(here) = crate::paths::canonical(&cwd) else {
        return Ok(2);
    };
    if let Err(code) = issue::need(&here) {
        return Ok(code);
    }
    let mut force = false;
    let mut id_arg: Option<OsString> = None;
    for arg in args {
        match arg.as_encoded_bytes() {
            b"--force" => force = true,
            bytes if bytes.starts_with(b"-") => {
                return crate::refuse(USAGE, Some(b"blt-loop contribute ID"));
            }
            _ if id_arg.is_some() => {
                return crate::refuse(USAGE, Some(b"blt-loop contribute ID"));
            }
            _ => {
                if !arg.is_empty() {
                    id_arg = Some(arg.clone());
                }
            }
        }
    }
    let Some(id_arg) = id_arg else {
        return crate::refuse(USAGE, Some(b"blt-loop contribute ID"));
    };
    let (root, registry) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let item = match issue::load_at(&id_arg, root.clone(), registry.clone()) {
        Ok(item) => item,
        Err(code) => return Ok(code),
    };
    let mut sync = match open(&here, self_path, root, registry) {
        Ok(sync) => sync,
        Err(code) => return Ok(code),
    };
    sync.contribution = Some(item.id.clone().into_bytes());
    match sync.contribute(item, force) {
        Ok(()) => Ok(0),
        Err(code) => Ok(code),
    }
}

#[cfg(test)]
mod tests {
    use super::{gate_command, git_for_windows_sh, last_lines};
    use std::path::Path;

    #[test]
    fn git_for_windows_sh_finds_usr_bin_before_bin_and_refuses_without_either() {
        let root = Path::new("/git-win");
        let cmd_git = root.join("cmd/git.exe");
        let usr_sh = root.join("usr/bin/sh.exe");
        let bin_sh = root.join("bin/sh.exe");
        assert_eq!(
            git_for_windows_sh(&cmd_git, |p| p == usr_sh || p == bin_sh),
            Some(usr_sh.clone())
        );
        assert_eq!(
            git_for_windows_sh(&cmd_git, |p| p == bin_sh),
            Some(bin_sh.clone())
        );
        let mingw_git = root.join("mingw64/bin/git.exe");
        assert_eq!(
            git_for_windows_sh(&mingw_git, |p| p == usr_sh),
            Some(usr_sh.clone())
        );
        let bin_git = root.join("bin/git.exe");
        assert_eq!(git_for_windows_sh(&bin_git, |p| p == usr_sh), Some(usr_sh));
        let standalone = root.join("tools/git.exe");
        assert_eq!(git_for_windows_sh(&standalone, |_| false), None);
    }

    #[test]
    fn gate_command_accepts_crlf_and_last_lines_bounds_output() {
        assert_eq!(
            gate_command(b"- [ ] `echo ok`\r"),
            Some(b"echo ok".to_vec())
        );
        let many: Vec<u8> = (1..=25)
            .map(|n| format!("line-{n}\n"))
            .collect::<String>()
            .into_bytes();
        let tail = last_lines(&many, 20);
        assert!(tail.starts_with(b"line-6\n"));
        assert!(tail.ends_with(b"\nline-25"));
    }
}
