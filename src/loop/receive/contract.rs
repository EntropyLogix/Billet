use super::{Receive, ReceiveErr, safe_line, sanitize_display, valid_key, valid_sha};
use crate::jq_text::json_string;
use crate::json::{self, J};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

#[derive(Clone)]
pub(crate) struct TreeEntry {
    pub(crate) mode: String,
    pub(crate) kind: String,
    pub(crate) blob: String,
    pub(crate) path: String,
}

fn split_z_utf8(data: &[u8]) -> Option<Vec<String>> {
    let mut parts: Vec<&[u8]> = data.split(|b| *b == 0).collect();
    if parts.last() == Some(&b"".as_slice()) {
        parts.pop();
    }
    let mut out = Vec::with_capacity(parts.len());
    for part in parts {
        let s = std::str::from_utf8(part).ok()?;
        out.push(s.to_string());
    }
    Some(out)
}

pub(crate) fn issue_number_str(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes);
    for line in text.lines().take(8) {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(rest) = line.strip_prefix("number: ")
            && !rest.is_empty()
            && rest.bytes().all(|b| b.is_ascii_digit())
        {
            let trimmed = rest.trim_start_matches('0');
            return Some(if trimmed.is_empty() {
                "0".to_string()
            } else {
                trimmed.to_string()
            });
        }
    }
    None
}

pub(crate) fn issue_number_within_limit(num: &str) -> bool {
    num.len() < 16 || (num.len() == 16 && num <= "9007199254740990")
}

impl Receive {
    pub(crate) fn changed_paths(&self, from: &str, to: &str) -> Result<Vec<String>, ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let out = self.git_run(
            wt,
            &[
                "diff".into(),
                "--name-only".into(),
                "--no-ext-diff".into(),
                "--no-textconv".into(),
                "--no-renames".into(),
                "-z".into(),
                from.into(),
                to.into(),
                "--".into(),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("git diff failed: {}", safe_line(&out.stderr)),
                &format!("fix the cause, then run {retry} again"),
                None,
            ));
        }
        split_z_utf8(&out.stdout).ok_or_else(|| {
            self.stop(
                "git diff returned paths that receive cannot read.",
                &format!("run {retry} again"),
                None,
            )
        })
    }

    pub(crate) fn blt_tree(&self, rev: &str) -> Result<Vec<TreeEntry>, ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let out = self.git_run(
            wt,
            &[
                "ls-tree".into(),
                "-rz".into(),
                "--full-tree".into(),
                "-r".into(),
                rev.into(),
                "--".into(),
                ".blt".into(),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("git ls-tree failed: {}", safe_line(&out.stderr)),
                &format!("fix the cause, then run {retry} again"),
                None,
            ));
        }
        let bad = || {
            self.stop(
                "git ls-tree returned data that receive cannot read.",
                &format!("run {retry} again"),
                None,
            )
        };
        let records = split_z_utf8(&out.stdout).ok_or_else(bad)?;
        let mut entries = Vec::with_capacity(records.len());
        for rec in records {
            let Some((meta, path)) = rec.split_once('\t') else {
                return Err(bad());
            };
            let mut parts = meta.split(' ');
            let (Some(mode), Some(kind), Some(blob), None) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return Err(bad());
            };
            entries.push(TreeEntry {
                mode: mode.to_string(),
                kind: kind.to_string(),
                blob: blob.to_string(),
                path: path.to_string(),
            });
        }
        Ok(entries)
    }

    pub(crate) fn inspect_blt_tree(&self, rev: &str) -> Result<(), ReceiveErr> {
        let entries = self.blt_tree(rev)?;
        let short = &rev[..rev.len().min(7)];
        let mut seen = BTreeSet::new();
        for rec in &entries {
            let show = safe_line(rec.path.as_bytes());
            if rec.kind == "commit" || rec.mode == "160000" {
                return Err(self.stop(
                    &format!("{short} has a gitlink under .blt: {show}"),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            if rec.mode == "120000" || rec.kind != "blob" {
                return Err(self.stop(
                    &format!("{short} has a link or a tree under .blt: {show}"),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            if rec.path != ".blt" && !rec.path.starts_with(".blt/") {
                return Err(self.stop(
                    &format!("git ls-tree returned an unexpected path {show}."),
                    &format!("run {} again", String::from_utf8_lossy(&self.retry)),
                    None,
                ));
            }
            if let Some(rest) = rec.path.strip_prefix(".blt/")
                && !rest.contains('/')
            {
                if rest == ".lock" || rest == ".move" {
                    return Err(self.stop(
                        &format!("{short} tracks blt lock or move state: {show}"),
                        "a person reviews the pull request by hand",
                        None,
                    ));
                }
                if rest.starts_with('.') && rest.contains(".tmp-") {
                    return Err(self.stop(
                        &format!("{short} tracks a temporary registry file: {show}"),
                        "a person reviews the pull request by hand",
                        None,
                    ));
                }
            }
            if !seen.insert(rec.path.to_ascii_lowercase()) {
                return Err(self.stop(
                    &format!("{short} has paths under .blt that differ only in case."),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
        }
        let wt = self.wt.as_ref().unwrap();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let root_out = self.git_run(
            wt,
            &[
                "ls-tree".into(),
                "-z".into(),
                "--name-only".into(),
                rev.into(),
            ],
            None,
        )?;
        if root_out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if root_out.code != 0 {
            return Err(self.stop(
                &format!("git ls-tree failed: {}", safe_line(&root_out.stderr)),
                &format!("fix the cause, then run {retry} again"),
                None,
            ));
        }
        let root_names = split_z_utf8(&root_out.stdout).ok_or_else(|| {
            self.stop(
                "git ls-tree returned data that receive cannot read.",
                &format!("run {retry} again"),
                None,
            )
        })?;
        for name in root_names {
            if name != ".blt" && name.eq_ignore_ascii_case(".blt") {
                return Err(self.stop(
                    &format!("{short} has a case alias of .blt: {name}"),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn check_worktree_bytes(&self, rev: &str) -> Result<(), ReceiveErr> {
        let entries = self.blt_tree(rev)?;
        let wt = self.wt.as_ref().unwrap();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        for rec in entries {
            if rec.kind != "blob" {
                continue;
            }
            let show = safe_line(rec.path.as_bytes());
            let mut cur = wt.clone();
            let parts: Vec<&str> = rec.path.split('/').collect();
            for part in &parts[..parts.len().saturating_sub(1)] {
                cur = cur.join(part);
                let Ok(meta) = fs::symlink_metadata(&cur) else {
                    return Err(self.stop(
                        &format!("the checkout lacks {show}."),
                        &format!("run {retry} again"),
                        None,
                    ));
                };
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(self.stop(
                        &format!("{show} in the checkout is not a plain directory."),
                        "a person reviews the pull request by hand",
                        None,
                    ));
                }
            }
            let target = wt.join(&rec.path);
            let Ok(meta) = fs::symlink_metadata(&target) else {
                return Err(self.stop(
                    &format!("the checkout lacks {show}."),
                    &format!("run {retry} again"),
                    None,
                ));
            };
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(self.stop(
                    &format!("{show} in the checkout is not a plain file."),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            let hash_out = self.git_in_dir(
                wt,
                &[
                    "hash-object".into(),
                    "--no-filters".into(),
                    "--".into(),
                    rec.path.clone().into(),
                ],
            )?;
            let actual = String::from_utf8_lossy(&hash_out.stdout)
                .trim_end_matches('\n')
                .to_string();
            if hash_out.code != 0 || actual != rec.blob {
                if hash_out.code != 0 {
                    return Err(self.stop(
                        &format!("cannot hash {show} in the checkout."),
                        &format!("run {retry} again"),
                        None,
                    ));
                }
                return Err(self.stop(
                    &format!("{show} in the checkout does not match its git blob."),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn issue_at(&mut self, rev: &str, key: &str) -> Result<bool, ReceiveErr> {
        self.issue_path.clear();
        self.issue_mode.clear();
        let entries = self.blt_tree(rev)?;
        let open_p = format!(".blt/open/{key}.md");
        let closed_p = format!(".blt/closed/{key}.md");
        let matched: Vec<TreeEntry> = entries
            .into_iter()
            .filter(|e| e.path == open_p || e.path == closed_p)
            .collect();
        let short = &rev[..rev.len().min(7)];
        match matched.len() {
            0 => return Ok(false),
            1 => {}
            _ => {
                return Err(self.stop(
                    &format!("{short} has more than one issue file for {key}."),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
        }
        let rec = &matched[0];
        if rec.kind != "blob" || (rec.mode != "100644" && rec.mode != "100755") {
            return Err(self.stop(
                &format!("{} is not a regular file in {short}.", rec.path),
                "a person reviews the pull request by hand",
                None,
            ));
        }
        self.issue_path = rec.path.clone();
        self.issue_mode = rec.mode.clone();
        Ok(true)
    }

    pub(crate) fn check_issue_number(&self, num: &str) -> Result<u64, ReceiveErr> {
        if !issue_number_within_limit(num) {
            return Err(self.stop(
                &format!("the issue number {num} is too large for receive."),
                "a person looks at the registry by hand",
                None,
            ));
        }
        num.parse::<u64>().map_err(|_| {
            self.stop(
                &format!("the issue number {num} is too large for receive."),
                "a person looks at the registry by hand",
                None,
            )
        })
    }

    pub(crate) fn blob_bytes(&self, rev: &str, path: &str) -> Result<Vec<u8>, ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let out = self.git_run(wt, &["show".into(), format!("{rev}:{path}").into()], None)?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code != 0 {
            return Err(self.stop(
                &format!("git show failed: {}", safe_line(&out.stderr)),
                &format!("fix the cause, then run {retry} again"),
                None,
            ));
        }
        Ok(out.stdout)
    }

    pub(crate) fn base_numbers(&mut self) -> Result<(), ReceiveErr> {
        self.base_numbers.clear();
        self.base_max = 0;
        let base_rev = self.base.clone();
        let entries = self.blt_tree(&base_rev)?;
        let mut seen_keys = BTreeSet::new();
        let mut seen_nums = BTreeSet::new();
        for rec in entries {
            let Some(rest) = rec
                .path
                .strip_prefix(".blt/open/")
                .or_else(|| rec.path.strip_prefix(".blt/closed/"))
            else {
                continue;
            };
            let Some(key) = rest.strip_suffix(".md") else {
                continue;
            };
            if key.contains('/')
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                continue;
            }
            if !valid_key(key) {
                continue;
            }
            let blob = self.blob_bytes(&base_rev, &rec.path)?;
            let Some(num_str) = issue_number_str(&blob) else {
                return Err(self.stop(
                    &format!("{} in the base has no number header.", rec.path),
                    "a person looks at the registry by hand",
                    None,
                ));
            };
            let num = self.check_issue_number(&num_str)?;
            if !seen_keys.insert(key.to_string()) {
                return Err(self.stop(
                    &format!("the base registry has {key} twice."),
                    "a person looks at the registry by hand",
                    None,
                ));
            }
            if !seen_nums.insert(num) {
                return Err(self.stop(
                    &format!("the base registry has the number {num_str} twice."),
                    "a person looks at the registry by hand",
                    None,
                ));
            }
            self.base_numbers.push((key.to_string(), num));
            if num > self.base_max {
                self.base_max = num;
            }
        }
        Ok(())
    }

    pub(crate) fn local_number_owner(
        &self,
        number: u64,
    ) -> Result<Option<(String, String)>, ReceiveErr> {
        let retry = String::from_utf8_lossy(&self.retry);
        let read_fail = |why: String| {
            self.stop(
                &format!("cannot read the local registry: {why}"),
                &format!("fix the cause, then run {retry} again"),
                None,
            )
        };
        let mut matches = Vec::new();
        for place in ["open", "closed"] {
            let dir = self.main.join(".blt").join(place);
            let rd = match fs::read_dir(&dir) {
                Ok(rd) => rd,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(read_fail(e.to_string())),
            };
            for ent in rd {
                let ent = ent.map_err(|e| read_fail(e.to_string()))?;
                let name = ent.file_name();
                let Some(name) = name.to_str() else {
                    continue;
                };
                if name.starts_with('.') || !name.ends_with(".md") {
                    continue;
                }
                let path = ent.path();
                let meta = fs::symlink_metadata(&path).map_err(|e| read_fail(e.to_string()))?;
                if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                    continue;
                }
                let bytes = fs::read(&path).map_err(|e| read_fail(e.to_string()))?;
                let Some(num_str) = issue_number_str(&bytes) else {
                    continue;
                };
                let num = self.check_issue_number(&num_str)?;
                if num == number {
                    let key = name.strip_suffix(".md").unwrap_or(name).to_string();
                    let rel = safe_line(format!(".blt/{place}/{name}").as_bytes());
                    matches.push((key, rel));
                }
            }
        }
        matches.sort();
        Ok(matches.into_iter().next())
    }

    pub(crate) fn contract_invalid(&self, why: &str) -> ReceiveErr {
        self.stop(
            &format!("the pull request changes .blt in a way receive cannot review: {why}"),
            "a person reviews the pull request by hand",
            None,
        )
    }

    fn store_contract(&mut self, key: String, source: String, ipath: String, iid: String) {
        self.contract_key = key;
        self.contract_source = source;
        self.contract_issue_path = ipath;
        self.contract_issue_id = iid;
        let mut txt = self.contract_title.clone();
        txt.extend_from_slice(b"\n\n");
        txt.extend_from_slice(&self.contract_body);
        self.contract_txt = txt;
    }

    pub(crate) fn read_contract(&mut self, from: &str, to: &str) -> Result<(), ReceiveErr> {
        let paths = self.changed_paths(from, to)?;
        for p in &paths {
            let lower = p.to_ascii_lowercase();
            if lower == ".github/workflows" || lower.starts_with(".github/workflows/") {
                self.workflow_changed = true;
            }
        }
        let mut protected = false;
        let mut other = false;
        let mut blt = false;
        let mut keys = BTreeSet::new();
        let mut docs = BTreeSet::new();
        for p in &paths {
            let parts: Vec<&str> = p.split('/').collect();
            if !parts[0].eq_ignore_ascii_case(".blt") {
                continue;
            }
            blt = true;
            if parts[0] != ".blt" {
                other = true;
            } else if p == ".blt/memory.md" || p == ".blt/config.json" {
                protected = true;
            } else if parts.len() == 3
                && (parts[1] == "open" || parts[1] == "closed")
                && let Some(key) = parts[2].strip_suffix(".md")
                && valid_key(key)
            {
                keys.insert(key.to_string());
            } else if parts.len() >= 3 && parts[1] == "docs" && valid_key(parts[2]) {
                docs.insert(parts[2].to_string());
            } else {
                other = true;
            }
        }
        if protected {
            return Err(self.contract_invalid(".blt/memory.md or .blt/config.json"));
        }
        if other {
            return Err(self.contract_invalid("files outside the issue file and its document tree"));
        }
        if docs.difference(&keys).next().is_some() {
            return Err(self.contract_invalid("documents of another issue"));
        }
        if keys.len() > 1 {
            return Err(self.contract_invalid("more than one issue key"));
        }
        if keys.is_empty() {
            if blt {
                return Err(self.contract_invalid("only documents or no issue file"));
            }
            self.contract_title = self.pr_title.clone();
            self.contract_body = self.pr_body.clone();
            self.store_contract(
                String::new(),
                "Pull request title and text".to_string(),
                String::new(),
                String::new(),
            );
            return Ok(());
        }
        let key = keys.into_iter().next().unwrap();
        self.inspect_blt_tree(to)?;
        if !self.issue_at(to, &key)? {
            return Err(self.contract_invalid("the issue file does not survive at the head"));
        }
        let ipath = self.issue_path.clone();
        self.check_worktree_bytes(to)?;
        let wt = self.wt.as_ref().unwrap();
        let blt_out = self.blt_in(wt, &wt.join(".blt"), &["show", &key, "--json"])?;
        if blt_out.code == 124 {
            return Err(self.timed_out("blt"));
        }
        if blt_out.code != 0 {
            return Err(self.stop(
                &format!(
                    "blt show {key} failed in the checkout: {}",
                    safe_line(&blt_out.stderr)
                ),
                "a person reviews the pull request by hand",
                None,
            ));
        }
        let bad_show = || {
            self.stop(
                &format!("blt show {key} returned unexpected data."),
                "a person reviews the pull request by hand",
                None,
            )
        };
        let Some(vals) = json::stream(&blt_out.stdout) else {
            return Err(bad_show());
        };
        if vals.len() != 1 {
            return Err(bad_show());
        }
        let v = &vals[0];
        let (Some(title), Some(body), Some(id)) = (
            v.get("title").and_then(J::str),
            v.get("body").and_then(J::str),
            v.get("id").and_then(J::str),
        ) else {
            return Err(bad_show());
        };
        if !v.get("key").is_some_and(|k| k.is(&key)) {
            return Err(bad_show());
        }
        self.contract_title = title.as_bytes().to_vec();
        self.contract_body = body.as_bytes().to_vec();
        self.store_contract(key, ipath.clone(), ipath, id.to_string());
        Ok(())
    }

    pub(crate) fn compute_contract_hash(&self) -> Result<String, ReceiveErr> {
        let title_s = String::from_utf8_lossy(&self.contract_title);
        let body_s = String::from_utf8_lossy(&self.contract_body);
        let mut json_line = String::from("[");
        json_string(&self.contract_key, &mut json_line);
        json_line.push(',');
        json_string(&title_s, &mut json_line);
        json_line.push(',');
        json_string(&body_s, &mut json_line);
        json_line.push_str("]\n");
        let out = self.git_run(
            &self.main,
            &["hash-object".into(), "--stdin".into()],
            Some(json_line.as_bytes()),
        )?;
        let hash = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.code != 0 || !valid_sha(&hash) {
            return Err(ReceiveErr::Stop(2));
        }
        Ok(hash)
    }

    pub(crate) fn same_contract(&self) -> Result<(), ReceiveErr> {
        if self.contract_one_key == self.contract_key
            && self.contract_title1 == self.contract_title
            && self.contract_body1 == self.contract_body
        {
            return Ok(());
        }
        Err(self.stop(
            "the repair changed the contract.",
            "a person reviews the pull request by hand",
            None,
        ))
    }

    pub(crate) fn confirm_contract(&mut self) -> Result<(), ReceiveErr> {
        if self.contract_key.is_empty() {
            return Ok(());
        }
        let key = self.contract_key.clone();
        let base_rev = self.base.clone();
        if self.issue_at(&base_rev, &key)? {
            let ipath = self.issue_path.clone();
            let base_dir = self.tmp.join("base");
            let reg = base_dir.join(".blt");
            if fs::create_dir_all(reg.join("open")).is_err()
                || fs::create_dir_all(reg.join("closed")).is_err()
                || fs::write(reg.join("memory.md"), b"").is_err()
                || fs::write(reg.join("config.json"), b"{\"prefix\":\"B\"}\n").is_err()
            {
                return Err(ReceiveErr::Stop(2));
            }
            let blob = self.blob_bytes(&base_rev, &ipath)?;
            if fs::write(base_dir.join(&ipath), blob).is_err() {
                return Err(ReceiveErr::Stop(2));
            }
            let out = self.blt_in(&base_dir, Path::new(".blt"), &["show", &key, "--json"])?;
            if out.code == 124 {
                return Err(self.timed_out("blt"));
            }
            if out.code != 0 {
                return Err(self.stop(
                    &format!(
                        "blt show {key} failed in the base: {}",
                        safe_line(&out.stderr)
                    ),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            let bad = || {
                self.stop(
                    &format!("blt show {key} returned unexpected base data."),
                    "a person reviews the pull request by hand",
                    None,
                )
            };
            let Some(vals) = json::stream(&out.stdout) else {
                return Err(bad());
            };
            if vals.len() != 1 || !vals[0].get("key").is_some_and(|k| k.is(&key)) {
                return Err(bad());
            }
            let Some(status) = vals[0].get("status").and_then(J::str) else {
                return Err(bad());
            };
            if status.is_empty() {
                return Err(bad());
            }
            if status != "proposed" {
                return Ok(());
            }
        }
        let clean_txt = sanitize_display(&String::from_utf8_lossy(&self.contract_txt));
        let mut out = io::stdout().lock();
        let _ = writeln!(out, "Issue title and description:");
        for line in clean_txt.split('\n') {
            let _ = writeln!(out, "  {line}");
        }
        let _ = writeln!(out, "Take this issue as the contract? Type yes.");
        let _ = out.flush();
        drop(out);
        let retry = String::from_utf8_lossy(&self.retry);
        let mut stdin = io::stdin().lock();
        let mut buf = [0u8; 1];
        for expected in *b"yes\n" {
            match stdin.read(&mut buf) {
                Ok(1) if buf[0] == expected => {}
                _ => {
                    return Err(self.stop(
                        "the issue was not taken as the contract (the answer was not yes).",
                        &format!("run {retry} in a terminal and answer yes to take the issue as the contract"),
                        None,
                    ));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn check_registry(&self, rev: &str) -> Result<(), ReceiveErr> {
        self.inspect_blt_tree(rev)?;
        self.check_worktree_bytes(rev)?;
        let wt = self.wt.as_ref().unwrap();
        let out = self.blt_in(wt, &wt.join(".blt"), &["check"])?;
        if out.code == 124 {
            return Err(self.timed_out("blt"));
        }
        if out.code == 0 {
            return Ok(());
        }
        let clean_lines = |raw: &[u8]| -> Vec<String> {
            let s = sanitize_display(&String::from_utf8_lossy(raw));
            let mut lines: Vec<String> = s.split('\n').map(str::to_string).collect();
            while lines.last().is_some_and(String::is_empty) {
                lines.pop();
            }
            lines
        };
        let mut findings = clean_lines(&out.stdout);
        if findings
            .first()
            .is_some_and(|line| line.starts_with("Registry: "))
        {
            findings.remove(0);
        }
        let warnings = clean_lines(&out.stderr);
        let mut all = findings;
        all.extend(warnings);
        let formatted: Vec<String> = all.into_iter().map(|l| format!("  {l}")).collect();
        let body = formatted.join("\n");
        if !body.is_empty() {
            let mut err = io::stderr().lock();
            let _ = writeln!(err, "blt-loop: blt check fails on the final candidate:");
            let _ = writeln!(err, "{body}");
            if let Some(line) = self.stopped_line() {
                let _ = writeln!(err, "{line}");
            }
            let _ = writeln!(err, "Verdict: not merged");
            let _ = writeln!(err, "Next: a person reviews the pull request by hand");
            return Err(ReceiveErr::Stop(2));
        }
        Err(self.stop(
            "blt check fails on the final candidate.",
            "a person reviews the pull request by hand",
            None,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::super::exec::{make_temp_dir, run_timed_cmd};
    use super::super::{Mode, Receive};
    use std::fs;
    use std::process::Command;
    use std::time::Duration;

    #[test]
    fn compute_contract_hash_is_deterministic_and_sensitive_to_changes() {
        let dir = make_temp_dir("blt-contract-test-").unwrap();
        let mut init = Command::new("git");
        init.args(["init", "-q"]).current_dir(&dir);
        let init_out = run_timed_cmd(init, Duration::from_secs(10), None, &dir, true).unwrap();
        assert_eq!(init_out.code, 0);
        crate::test_git::disable_git_maintenance(&dir, || Command::new("git")).unwrap();

        let mut rx = Receive::new(
            b"blt-loop".to_vec(),
            b"blt-loop".to_vec(),
            b"blt-loop receive 7 --audit-only".to_vec(),
            "7".to_string(),
            Mode::AuditOnly,
            super::super::filter_path(),
            dir.clone(),
        );
        rx.main = dir.clone();
        rx.contract_key = "1aaaaa".to_string();
        rx.contract_title = b"Line \"quote\"\nnext".to_vec();
        rx.contract_body = b"Body\t\x7f\xe2\x9c\x93".to_vec();
        let h1 = rx.compute_contract_hash().unwrap();
        let h2 = rx.compute_contract_hash().unwrap();
        assert_eq!(h1, h2);

        rx.contract_body = b"Body\t\x7f\xe2\x9c\x93!".to_vec();
        let h3 = rx.compute_contract_hash().unwrap();
        assert_ne!(h1, h3);

        rx.contract_key.clear();
        let h4 = rx.compute_contract_hash().unwrap();
        assert_ne!(h1, h4);

        let _ = fs::remove_dir_all(&dir);
    }
}
