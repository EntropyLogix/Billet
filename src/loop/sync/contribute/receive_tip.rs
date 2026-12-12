use super::*;
use std::collections::BTreeSet;

pub(super) enum ReplayResult {
    Miss,
    Fatal,
    Limit,
}

const RECEIVE_OPTS: &[&[u8]] = &[
    b"core.attributesFile=/dev/null",
    b"core.fsmonitor=false",
    b"submodule.recurse=false",
    b"commit.gpgsign=false",
    b"rerere.enabled=false",
    b"merge.verifySignatures=false",
];

const MAX_ATTEMPTS: u32 = 256;
const MAX_NUMBER: u64 = 9007199254740990;
const MAX_ARGUMENT_BYTES: usize = 24_000;

struct ReceiveChain<'a> {
    local: &'a [u8],
    steps: &'a [Vec<u8>],
    base: &'a [u8],
    remote_log: &'a [u8],
    attempts: u32,
}

fn valid_key(key: &[u8]) -> bool {
    if !(key.len() == 6 || key.len() == 10) {
        return false;
    }
    if !key
        .iter()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
    {
        return false;
    }
    if !key[0].is_ascii_digit() {
        return false;
    }
    key.iter().any(|b| (b'a'..=b'f').contains(b))
}

fn argument_chunks<'a, 'b>(names: &'a [&'b [u8]]) -> Vec<&'a [&'b [u8]]> {
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut size = 0;
    for (index, name) in names.iter().enumerate() {
        let next = name.len() + 3;
        if index > start && size + next > MAX_ARGUMENT_BYTES {
            chunks.push(&names[start..index]);
            start = index;
            size = 0;
        }
        size += next;
    }
    chunks.push(&names[start..]);
    chunks
}

fn issue_number(data: &[u8]) -> Option<u64> {
    let number = number_of(data)?;
    let number = std::str::from_utf8(number).ok()?;
    number.parse::<u64>().ok()
}

fn updated_at_line(line: &[u8]) -> bool {
    let Some(rest) = line.strip_prefix(b"updated_at: \"") else {
        return false;
    };
    let Some(inner) = rest.strip_suffix(b"\"") else {
        return false;
    };
    !inner.is_empty()
        && inner
            .iter()
            .all(|b| b.is_ascii_digit() || matches!(b, b'T' | b'Z' | b':' | b'-'))
}

fn stamp_prefix(line: &[u8]) -> Option<usize> {
    let rest = line.strip_prefix(b"- ")?;
    let day = rest
        .iter()
        .position(|b| !(b.is_ascii_digit() || *b == b'-'))?;
    if day == 0 || rest[day] != b' ' {
        return None;
    }
    let rest = &rest[day + 1..];
    let time = rest
        .iter()
        .position(|b| !(b.is_ascii_digit() || *b == b':'))?;
    if time == 0 || rest[time] != b' ' {
        return None;
    }
    rest[time + 1..]
        .strip_prefix(b"UTC ")
        .map(|_| 2 + day + 1 + time + 1 + 4)
}

fn number_bytes(data: &[u8]) -> Vec<u8> {
    let mut lines: Vec<&[u8]> = data.split(|b| *b == b'\n').collect();
    if lines.last() == Some(&b"".as_slice()) {
        lines.pop();
    }
    let mut header = false;
    let mut history = false;
    let mut last = 0usize;
    let mut out: Vec<Vec<u8>> = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        let nr = index + 1;
        if nr == 1 && *line == b"---" {
            header = true;
        }
        if nr > 1 && *line == b"---" {
            header = false;
        }
        let mut line = line.to_vec();
        if header && updated_at_line(&line) {
            line = b"updated_at:".to_vec();
        }
        if line == b"## History" {
            history = true;
            last = 0;
        }
        if line == b"## Notes" {
            history = false;
        }
        if history && stamp_prefix(&line).is_some_and(|pos| line[pos..].starts_with(b"number: ")) {
            last = nr;
        }
        out.push(line);
    }
    if last > 0
        && let Some(pos) = stamp_prefix(&out[last - 1])
    {
        out[last - 1] = cat(&[b"- UTC ", &out[last - 1][pos..]]);
    }
    let mut bytes = out.join(&b'\n');
    bytes.push(b'\n');
    bytes
}

impl Contribution<'_> {
    fn wt(&self, args: &[&[u8]]) -> Command {
        let mut cmd = self.fork.git_wt(args);
        cmd.env("GIT_ATTR_NOSYSTEM", "1");
        cmd
    }

    fn receive_git(&self, args: &[&[u8]]) -> Command {
        let mut cmd = self.fork.git_opts(RECEIVE_OPTS, args);
        cmd.env("GIT_ATTR_NOSYSTEM", "1");
        cmd
    }

    fn out_wt(&self, args: &[&[u8]]) -> Option<Vec<u8>> {
        Sync::out(&mut self.wt(args)).and_then(|(data, ok)| ok.then(|| trimmed(&data).to_vec()))
    }

    fn receive_log(&self, base: &[u8], tip: &[u8]) -> Option<Vec<u8>> {
        Sync::out(&mut self.wt(&[
            b"log",
            b"--reverse",
            b"--no-notes",
            b"--no-show-signature",
            b"-z",
            b"--format=%T%x00%an%x00%ae%x00%aI%x00%B",
            &cat(&[base, b"..", tip]),
        ]))
        .and_then(|(data, ok)| ok.then_some(data))
    }

    pub(super) fn receive_tip(&self, local: &[u8]) -> Result<(), ReplayResult> {
        let fork = self.fork;
        if local.is_empty() {
            return Err(ReplayResult::Miss);
        }
        let fetched = Sync::quiet(&mut fork.git_wt(&[
            b"fetch",
            b"-q",
            b"--no-tags",
            b"--no-recurse-submodules",
            b"--refmap=",
            b"origin",
            &cat(&[b"refs/heads/", &self.branch]),
        ]));
        if !fetched {
            return Err(ReplayResult::Miss);
        }
        let head = Sync::out(&mut fork.git_wt(&[b"rev-parse", b"-q", b"--verify", b"FETCH_HEAD"]))
            .map(|(data, _)| trimmed(&data).to_vec())
            .unwrap_or_default();
        if head != self.remote_old {
            return Err(ReplayResult::Miss);
        }
        let old_base = Sync::out(&mut fork.git_wt(&[b"merge-base", b"--all", &fork.upref, local]))
            .map(|(data, _)| trimmed(&data).to_vec())
            .unwrap_or_default();
        if old_base.is_empty() {
            return Err(ReplayResult::Miss);
        }
        let base =
            Sync::out(&mut fork.git_wt(&[b"merge-base", b"--all", &fork.upref, &self.remote_old]))
                .map(|(data, _)| trimmed(&data).to_vec())
                .unwrap_or_default();
        if base.is_empty() {
            return Err(ReplayResult::Miss);
        }
        if !Sync::quiet(&mut fork.git_wt(&[b"merge-base", b"--is-ancestor", &old_base, &base])) {
            return Err(ReplayResult::Miss);
        }
        for range in [
            cat(&[&old_base, b"..", local]),
            cat(&[&base, b"..", &self.remote_old]),
        ] {
            let merges =
                Sync::out(&mut fork.git_wt(&[b"rev-list", b"--count", b"--merges", &range]))
                    .map(|(data, _)| trimmed(&data).to_vec())
                    .unwrap_or_default();
            if merges != b"0" {
                return Err(ReplayResult::Miss);
            }
        }
        if !fork.builtin_merge() {
            return Err(ReplayResult::Miss);
        }
        let count = self
            .out_wt(&[b"rev-list", b"--count", &cat(&[&old_base, b"..", local])])
            .and_then(|data| std::str::from_utf8(&data).ok()?.parse::<u64>().ok())
            .unwrap_or_default();
        if count == 0 {
            return Err(ReplayResult::Miss);
        }
        let remote = self
            .out_wt(&[
                b"rev-list",
                b"--reverse",
                &cat(&[&base, b"..", &self.remote_old]),
            ])
            .unwrap_or_default();
        let remote: Vec<&[u8]> = remote
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .collect();
        if remote.is_empty() || (remote.len() as u64) < count {
            return Err(ReplayResult::Miss);
        }
        let extra: Vec<Vec<u8>> = remote[count as usize..]
            .iter()
            .map(|line| line.to_vec())
            .collect();
        let Some(remote_log) = self.receive_log(&base, &self.remote_old) else {
            return Err(ReplayResult::Miss);
        };
        let Some(start) = self.out_wt(&[
            b"log",
            b"-1",
            b"--no-notes",
            b"--no-show-signature",
            b"--format=%H %T",
            &old_base,
        ]) else {
            return Err(ReplayResult::Miss);
        };
        let Some(between) = self.out_wt(&[
            b"log",
            b"--no-notes",
            b"--no-show-signature",
            b"--format=%H %T %P",
            b"--reverse",
            b"--topo-order",
            b"--ancestry-path",
            &cat(&[&old_base, b"..", &base]),
        ]) else {
            return Err(ReplayResult::Miss);
        };
        let seen = self
            .out_wt(&[b"reflog", b"show", b"--format=%H", &fork.upref])
            .unwrap_or_default();
        let mut bases = start;
        bases.push(b'\n');
        bases.extend_from_slice(&between);
        let path_bases = self.path_bases(&old_base, &base, local);
        let steps = receive_steps(&base, &bases, &path_bases, &seen);
        let mut chain = ReceiveChain {
            local,
            steps: &steps,
            base: &base,
            remote_log: &remote_log,
            attempts: MAX_ATTEMPTS,
        };
        self.receive_chain(&mut chain, &old_base, local, &extra)
    }

    fn path_bases(&self, old_base: &[u8], base: &[u8], local: &[u8]) -> Vec<u8> {
        let mut paths = Vec::new();
        for range in [
            cat(&[old_base, b"..", local]),
            cat(&[base, b"..", &self.remote_old]),
        ] {
            let (data, ok) = Sync::out(&mut self.wt(&[
                b"log",
                b"--no-notes",
                b"--no-show-signature",
                b"--format=",
                b"--name-only",
                b"-z",
                b"--no-renames",
                &range,
            ]))
            .unwrap_or_default();
            if !ok {
                return Vec::new();
            }
            paths.extend_from_slice(&data);
        }
        let names: Vec<&[u8]> = paths
            .split(|b| *b == 0)
            .filter(|name| !name.is_empty())
            .collect();
        if names.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for chunk in argument_chunks(&names) {
            let mut cmd = self.fork.git(
                &self.fork.work.clone(),
                &[
                    b"--literal-pathspecs",
                    b"log",
                    b"--no-notes",
                    b"--no-show-signature",
                    b"--full-history",
                    b"--find-renames",
                    b"--format=base %H",
                    b"--name-status",
                    &cat(&[old_base, b"..", base]),
                    b"--",
                ],
            );
            cmd.env("GIT_ATTR_NOSYSTEM", "1");
            for name in chunk {
                cmd.arg(os_from_bytes(name));
            }
            let (data, ok) = Sync::out(&mut cmd).unwrap_or_default();
            if !ok {
                return Vec::new();
            }
            out.extend_from_slice(&data);
        }
        out
    }

    fn receive_chain(
        &self,
        state: &mut ReceiveChain<'_>,
        from: &[u8],
        head: &[u8],
        extra: &[Vec<u8>],
    ) -> Result<(), ReplayResult> {
        for next in state.steps {
            if self.fork.sig().is_err() {
                return Err(ReplayResult::Fatal);
            }
            if from == next {
                if head != state.local {
                    continue;
                }
            } else if !Sync::quiet(&mut self.wt(&[b"merge-base", b"--is-ancestor", from, next])) {
                continue;
            }
            if state.attempts == 0 {
                return Err(ReplayResult::Limit);
            }
            state.attempts -= 1;
            let mut rest = extra;
            match self.receive_step(from, next, head, extra.first().map(Vec::as_slice)) {
                Err(ReplayResult::Miss) => continue,
                Err(error) => return Err(error),
                Ok(true) => rest = &extra[1..],
                Ok(false) => {}
            }
            if *next == *state.base && rest.is_empty() {
                let log = self
                    .receive_log(state.base, b"HEAD")
                    .ok_or(ReplayResult::Fatal)?;
                if log == *state.remote_log {
                    return Ok(());
                }
            }
            let Some(tip) = self.out_wt(&[b"rev-parse", b"HEAD"]) else {
                return Err(ReplayResult::Fatal);
            };
            if *next != *state.base {
                match self.receive_chain(state, next, &tip, rest) {
                    Ok(()) => return Ok(()),
                    Err(ReplayResult::Miss) => {}
                    Err(error) => return Err(error),
                }
            }
        }
        Err(ReplayResult::Miss)
    }

    fn receive_step(
        &self,
        from: &[u8],
        next: &[u8],
        head: &[u8],
        cand: Option<&[u8]>,
    ) -> Result<bool, ReplayResult> {
        if !Sync::quiet(&mut self.receive_git(&[b"checkout", b"-q", b"-f", b"--detach", head])) {
            return Err(ReplayResult::Fatal);
        }
        let path = cat(&[
            self.fork.reg_rel.as_bytes(),
            b"/closed/",
            self.item.key.as_bytes(),
            b".md",
        ]);
        let data = fs::read(self.fork.work.join(os_from_bytes(&path))).unwrap_or_default();
        let Some(current) = number_of(&data).map(<[u8]>::to_vec) else {
            return Err(ReplayResult::Miss);
        };
        let Some(target) = self.receive_target(next) else {
            return Err(ReplayResult::Miss);
        };
        if from != next {
            let rebased = Sync::quiet(&mut self.receive_git(&[
                b"rebase",
                b"--merge",
                b"--no-fork-point",
                b"--no-autosquash",
                b"--no-autostash",
                b"--no-update-refs",
                b"--reapply-cherry-picks",
                b"--empty=keep",
                b"--onto",
                next,
                from,
            ]));
            if !rebased {
                if !Sync::quiet(&mut self.receive_git(&[b"rebase", b"--abort"])) {
                    return Err(ReplayResult::Fatal);
                }
                return Err(ReplayResult::Miss);
            }
        } else if current == target {
            return Err(ReplayResult::Miss);
        }
        if current == target {
            return Ok(false);
        }
        let Some(cand) = cand.filter(|cand| !cand.is_empty()) else {
            return Err(ReplayResult::Miss);
        };
        if !self.receive_number(&target, cand) {
            return Err(ReplayResult::Miss);
        }
        if !Sync::quiet(&mut self.receive_git(&[b"cherry-pick", cand])) {
            if !Sync::quiet(&mut self.receive_git(&[b"cherry-pick", b"--abort"])) {
                return Err(ReplayResult::Fatal);
            }
            return Err(ReplayResult::Miss);
        }
        if !Sync::quiet(&mut self.wt(&[b"diff", b"--quiet", cand, b"HEAD", b"--", &path])) {
            return Err(ReplayResult::Miss);
        }
        Ok(true)
    }

    fn receive_target(&self, commit: &[u8]) -> Option<Vec<u8>> {
        let fork = self.fork;
        let open = cat(&[fork.reg_rel.as_bytes(), b"/open"]);
        let closed = cat(&[fork.reg_rel.as_bytes(), b"/closed"]);
        let (dirs, ok) = Sync::out(&mut self.wt(&[
            b"ls-tree",
            b"-d",
            b"--full-tree",
            commit,
            b"--",
            &open,
            &closed,
        ]))?;
        if !ok {
            return None;
        }
        let mut hash = self.wt(&[b"hash-object", b"--stdin"]);
        hash.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = hash.spawn().ok()?;
        let mut bytes = trimmed(&dirs).to_vec();
        bytes.push(b'\n');
        child.stdin.take()?.write_all(&bytes).ok()?;
        let out = child.wait_with_output().ok()?;
        if !out.status.success() {
            return None;
        }
        let dirs_id = trimmed(&out.stdout);
        let cache = fork.tmp().join(format!(
            "receive-target-{}",
            String::from_utf8_lossy(dirs_id)
        ));
        if cache.is_file() {
            let data = fs::read(&cache).ok()?;
            return Some(trimmed(&data).to_vec());
        }
        let (entries, ok) = Sync::out(&mut self.wt(&[
            b"ls-tree",
            b"-r",
            b"--full-tree",
            commit,
            b"--",
            &open,
            &closed,
        ]))?;
        if !ok {
            return None;
        }
        let mut max = 0u64;
        let mut for_key = None;
        let mut seen_keys: BTreeSet<Vec<u8>> = BTreeSet::new();
        let mut seen_numbers: BTreeSet<u64> = BTreeSet::new();
        for line in trimmed(&entries).split(|b| *b == b'\n') {
            if line.is_empty() {
                continue;
            }
            let Some(tab) = line.iter().position(|b| *b == b'\t') else {
                continue;
            };
            let (entry, file) = (&line[..tab], &line[tab + 1..]);
            let base_name = file.rsplit(|b| *b == b'/').next().unwrap_or_default();
            let key = base_name.strip_suffix(b".md").unwrap_or(base_name);
            let first = cat(&[&open, b"/", key, b".md"]);
            let second = cat(&[&closed, b"/", key, b".md"]);
            if file != first.as_slice() && file != second.as_slice() {
                continue;
            }
            if !valid_key(key) {
                continue;
            }
            if !(entry.starts_with(b"100644 blob ") || entry.starts_with(b"100755 blob ")) {
                return None;
            }
            let sha = entry.split(|b| *b == b' ').next_back().unwrap_or_default();
            let (blob, ok) = Sync::out(&mut self.wt(&[b"cat-file", b"blob", sha]))?;
            if !ok {
                return None;
            }
            let number = issue_number(&blob)?;
            if number > MAX_NUMBER {
                return None;
            }
            if !seen_keys.insert(key.to_vec()) || !seen_numbers.insert(number) {
                return None;
            }
            max = max.max(number);
            if key == self.item.key.as_bytes() {
                for_key = Some(number);
            }
        }
        let result = for_key.unwrap_or(max + 1).to_string();
        if fs::write(&cache, format!("{result}\n")).is_err() {
            return None;
        }
        Some(result.into_bytes())
    }

    fn receive_number(&self, number: &[u8], tip: &[u8]) -> bool {
        let fork = self.fork;
        let path = cat(&[
            fork.reg_rel.as_bytes(),
            b"/closed/",
            self.item.key.as_bytes(),
            b".md",
        ]);
        let before = cat(&[tip, b"^"]);
        let (changed, ok) = Sync::out(&mut self.wt(&[
            b"diff-tree",
            b"--no-renames",
            b"--name-only",
            b"--no-commit-id",
            b"-r",
            &before,
            tip,
        ]))
        .unwrap_or_default();
        if !ok || trimmed(&changed) != path.as_slice() {
            return false;
        }
        let mode_of = |rev: &[u8]| -> Option<Vec<u8>> {
            let (out, ok) = Sync::out(&mut self.wt(&[b"ls-tree", rev, b"--", &path]))?;
            if !ok {
                return None;
            }
            trimmed(&out)
                .split(|b| *b == b' ')
                .next()
                .map(<[u8]>::to_vec)
        };
        let modes = (mode_of(&before), mode_of(tip));
        if !matches!(
            (modes.0.as_deref(), modes.1.as_deref()),
            (Some(b"100644"), Some(b"100644")) | (Some(b"100755"), Some(b"100755"))
        ) {
            return false;
        }
        let work_reg = fork.work.join(&fork.reg_rel);
        let Some(info) = fork.show_at(self.item.key.as_bytes(), &fork.work, Some(&work_reg), false)
        else {
            return false;
        };
        let title = info
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let (message, ok) =
            Sync::out(&mut self.wt(&[b"show", b"-s", b"--format=%B", tip])).unwrap_or_default();
        if !ok || trimmed(&message) != cat(&[b"Renumber ", title.as_bytes()]).as_slice() {
            return false;
        }
        let data = fs::read(fork.work.join(os_from_bytes(&path))).unwrap_or_default();
        if number_of(&data) == Some(number) {
            return false;
        }
        let scratch = fork.tmp().join("receive-scratch");
        if scratch.exists() && fs::remove_dir_all(&scratch).is_err() {
            return false;
        }
        let reg_dir = fork.work.join(&fork.reg_rel);
        if let Ok(entries) = fs::read_dir(&reg_dir) {
            let mut entries: Vec<_> = entries.flatten().collect();
            entries.sort_by_key(|entry| entry.file_name());
            for entry in entries {
                let name = entry.file_name();
                if name.as_encoded_bytes().starts_with(b".") {
                    continue;
                }
                let target = scratch.join(&fork.reg_rel).join(&name);
                if entry.path().is_dir() {
                    if fs::create_dir_all(&target).is_err() {
                        return false;
                    }
                } else if entry.path().is_file() && fs::copy(entry.path(), &target).is_err() {
                    return false;
                }
            }
        }
        let scratch_path = scratch.join(os_from_bytes(&path));
        if let Some(parent) = scratch_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::copy(fork.work.join(os_from_bytes(&path)), &scratch_path).is_err() {
            return false;
        }
        let mut update = match command("blt", &scratch) {
            Ok(cmd) => cmd,
            Err(_) => {
                return false;
            }
        };
        update
            .arg("update")
            .arg(&self.item.key)
            .arg("--number")
            .arg(os_from_bytes(number).as_os_str())
            .env("BLT_DIR", scratch.join(&fork.reg_rel).as_os_str());
        if !Sync::quiet(&mut update) {
            return false;
        }
        let (actual, ok) =
            Sync::out(&mut self.wt(&[b"show", &cat(&[tip, b":", &path])])).unwrap_or_default();
        if !ok || actual.last() != Some(&b'\n') {
            return false;
        }
        let Ok(expected) = fs::read(&scratch_path) else {
            return false;
        };
        number_bytes(&expected) == number_bytes(&actual)
    }
}

fn receive_steps(
    base_final: &[u8],
    bases: &[u8],
    path_bases: &[u8],
    seen_list: &[u8],
) -> Vec<Vec<u8>> {
    let mut tree: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
    let mut base_of: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
    let mut order: Vec<Vec<u8>> = Vec::new();
    for line in bases.split(|b| *b == b'\n') {
        let fields: Vec<&[u8]> = line
            .split(|b| b.is_ascii_whitespace())
            .filter(|f| !f.is_empty())
            .collect();
        let [hash, item, ..] = fields.as_slice() else {
            continue;
        };
        tree.insert(hash.to_vec(), item.to_vec());
        let collapsed = fields.len() == 3
            && tree
                .get(fields[2])
                .is_some_and(|parent| parent.as_slice() == *item);
        if collapsed {
            let value = base_of.get(fields[2]).cloned().unwrap_or_default();
            base_of.insert(hash.to_vec(), value);
        } else {
            base_of.insert(hash.to_vec(), hash.to_vec());
            order.push(hash.to_vec());
        }
    }
    let mut path_base: Vec<u8> = Vec::new();
    let mut renamed: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut boundary: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut touched: BTreeSet<Vec<u8>> = BTreeSet::new();
    for line in path_bases.split(|b| *b == b'\n') {
        let fields: Vec<&[u8]> = line
            .split(|b| b.is_ascii_whitespace())
            .filter(|f| !f.is_empty())
            .collect();
        let Some(first) = fields.first() else {
            continue;
        };
        if *first == b"base" {
            path_base = fields
                .get(1)
                .and_then(|hash| base_of.get(*hash).cloned())
                .unwrap_or_default();
            if !path_base.is_empty() {
                touched.insert(path_base.clone());
            }
        } else if !path_base.is_empty() {
            if first.len() > 1 && first[0] == b'R' && first[1..].iter().all(u8::is_ascii_digit) {
                renamed.insert(path_base.clone());
            } else if *first == b"A" || *first == b"D" {
                boundary.insert(path_base.clone());
            }
        }
    }
    let mut hints: Vec<Vec<u8>> = Vec::new();
    for line in seen_list.split(|b| *b == b'\n') {
        let Some(hash) = line
            .split(|b| b.is_ascii_whitespace())
            .find(|f| !f.is_empty())
        else {
            continue;
        };
        if let Some(found) = base_of.get(hash) {
            hints.push(found.clone());
        }
    }
    let mut seen: BTreeSet<Vec<u8>> = [base_final.to_vec()].into_iter().collect();
    let mut steps: Vec<Vec<u8>> = vec![base_final.to_vec()];
    let emit = |set: Option<&BTreeSet<Vec<u8>>>,
                steps: &mut Vec<Vec<u8>>,
                seen: &mut BTreeSet<Vec<u8>>,
                hints: &[Vec<u8>],
                order: &[Vec<u8>]| {
        let mut take = |cand: &[u8]| {
            if cand.is_empty() {
                return;
            }
            if let Some(set) = set
                && !set.contains(cand)
            {
                return;
            }
            if seen.insert(cand.to_vec()) {
                steps.push(cand.to_vec());
            }
        };
        for hint in hints {
            take(hint);
        }
        for cand in order.iter().rev() {
            take(cand);
        }
    };
    emit(Some(&renamed), &mut steps, &mut seen, &hints, &order);
    emit(Some(&boundary), &mut steps, &mut seen, &hints, &order);
    emit(Some(&touched), &mut steps, &mut seen, &hints, &order);
    emit(None, &mut steps, &mut seen, &hints, &order);
    steps
}

#[cfg(test)]
mod tests {
    use super::{MAX_ARGUMENT_BYTES, argument_chunks};

    #[test]
    fn argument_chunks_keep_every_name_in_order_within_the_limit() {
        let name = [b'a'; 1_000];
        let names: Vec<&[u8]> = vec![&name; 100];
        let chunks = argument_chunks(&names);
        assert!(chunks.len() > 1);
        assert!(
            chunks
                .iter()
                .all(|chunk| chunk.len() * (name.len() + 3) <= MAX_ARGUMENT_BYTES)
        );
        assert_eq!(chunks.concat(), names);
    }
}
