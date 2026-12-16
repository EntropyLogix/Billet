use super::contract::issue_number_str;
use super::take::read_trimmed_stdin_line;
use super::{Mode, Receive, ReceiveErr, safe_line, valid_sha};
use crate::json::{self, J};
use crate::{os_from_bytes, path_bytes};
use std::fs;
use std::io::{self, Write};

fn is_renumber_event(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("- ") else {
        return false;
    };
    if rest.contains('\n') {
        return false;
    }
    let Some((_, tail)) = rest.split_once(" UTC number: ") else {
        return false;
    };
    if tail.is_empty() {
        return false;
    }
    let Some((lhs, rhs)) = tail.split_once(" -> ") else {
        return false;
    };
    let ok_id = |part: &str| {
        let p_len = part
            .bytes()
            .take_while(|b| b.is_ascii_uppercase() || *b == b'-')
            .count();
        p_len > 0 && p_len < part.len() && part[p_len..].bytes().all(|b| b.is_ascii_digit())
    };
    ok_id(lhs) && ok_id(rhs)
}

pub(crate) fn undo_renumber_blob(
    before: &[u8],
    after: &[u8],
    blob: &[u8],
    pre: &J,
    post: &J,
    cur: &J,
) -> Option<Vec<u8>> {
    let old = pre.get("history")?.str()?;
    let new = post.get("history")?.str()?;
    let prefix = if old.is_empty() {
        String::new()
    } else {
        format!("{old}\n")
    };
    if !new.starts_with(&prefix) {
        return None;
    }
    let event = &new[prefix.len()..];
    if !is_renumber_event(event) {
        return None;
    }
    let split_fields = |raw: &[u8]| -> Option<(Vec<String>, String)> {
        let s = std::str::from_utf8(raw).ok()?;
        if !s.starts_with("---\n") {
            return None;
        }
        let i = s.find("\n---\n")?;
        let header: Vec<String> = s[..i].split('\n').map(str::to_string).collect();
        let body = s[i..].to_string();
        Some((header, body))
    };
    let unique_line = |lines: &[String], k: &str| -> Option<String> {
        let mut found: Vec<&str> = lines
            .iter()
            .filter(|l| l.starts_with(k))
            .map(String::as_str)
            .collect();
        (found.len() == 1).then(|| found.remove(0).to_string())
    };
    let undo_key =
        |lines: Vec<String>, old_h: &[String], new_h: &[String], k: &str| -> Option<Vec<String>> {
            let from = unique_line(new_h, k)?;
            let to = unique_line(old_h, k)?;
            Some(
                lines
                    .into_iter()
                    .map(|l| if l == from { to.clone() } else { l })
                    .collect(),
            )
        };
    let (old_header, _) = split_fields(before)?;
    let (new_header, _) = split_fields(after)?;
    let (in_header, in_body) = split_fields(blob)?;
    let fixed_header = undo_key(in_header, &old_header, &new_header, "number: ")?;
    let fixed_header = undo_key(fixed_header, &old_header, &new_header, "updated_at: ")?;
    let cur_hist = cur.get("history")?.str()?;
    let lines: Vec<&str> = cur_hist.split('\n').collect();
    let matches = lines.iter().filter(|l| **l == event).count();
    let history_block = |h: &str| -> String {
        if h.is_empty() {
            "\n## History\n\n## Notes\n".to_string()
        } else {
            format!("\n## History\n\n{h}\n\n## Notes\n")
        }
    };
    let fixed_body = if matches == 0 {
        in_body
    } else if matches != 1 {
        return None;
    } else {
        let pat = history_block(cur_hist);
        let parts: Vec<&str> = in_body.split(&pat).collect();
        if parts.len() != 2 {
            return None;
        }
        let without_event: Vec<&str> = lines.into_iter().filter(|l| *l != event).collect();
        let replacement = history_block(&without_event.join("\n"));
        format!("{}{replacement}{}", parts[0], parts[1])
    };
    Some(format!("{}{fixed_body}", fixed_header.join("\n")).into_bytes())
}

impl Receive {
    pub(crate) fn author_comment(&mut self) -> ReceiveErr {
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        let comment = if !self.contract_key.is_empty() {
            format!(
                "Please run `blt-loop contribute {}` in your fork and send the change again. Issue key: `{}`.",
                self.contract_issue_id, self.contract_key
            )
        } else {
            "Please rebase this branch onto the base branch and push it again.".to_string()
        };
        {
            let mut out = io::stdout().lock();
            let _ = writeln!(out, "Comment: {comment}");
            let _ = writeln!(out, "Post this comment? Type yes.");
            let _ = out.flush();
        }
        if read_trimmed_stdin_line() != "yes" {
            return self.stop(
                "the comment was not posted (the answer was not yes).",
                &format!("run {retry} in a terminal and answer yes to post the comment"),
                Some("changes needed"),
            );
        }
        let head = self.head.clone();
        if let Err(err) = self.recheck(&head) {
            return err;
        }
        if let Err(err) = self.fork_remote_ok(&head) {
            return err;
        }
        if let Err(err) = self.post_pr_comment(&comment) {
            return err;
        }
        self.stop(
            "the pull request needs a change from its author.",
            &format!("the author sends the change again, then run {retry} again"),
            Some("changes needed"),
        )
    }

    pub(crate) fn no_edit(&mut self, msg: &str) -> ReceiveErr {
        println!("Cannot prepare the candidate: {msg}.");
        if self.mode == Mode::AuditOnly {
            return self.stop(
                "the pull request needs a change from its author.",
                &format!(
                    "the author sends the change again, then run {} again",
                    String::from_utf8_lossy(&self.retry)
                ),
                Some("changes needed"),
            );
        }
        self.author_comment()
    }

    pub(crate) fn candidate_diff(
        &self,
        from: &str,
        to: &str,
    ) -> Result<super::exec::TimedOut, ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        self.git_run(
            wt,
            &[
                "diff".into(),
                "--no-ext-diff".into(),
                "--no-textconv".into(),
                "--no-color".into(),
                "--no-renames".into(),
                "--binary".into(),
                "--full-index".into(),
                "--src-prefix=a/".into(),
                "--dst-prefix=b/".into(),
                from.into(),
                to.into(),
                "--".into(),
            ],
            None,
        )
    }

    pub(crate) fn patch_id(&self, diff: &[u8]) -> Result<Option<String>, ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        let out = self.git_run(wt, &["patch-id".into(), "--verbatim".into()], Some(diff))?;
        if out.code != 0 {
            return Ok(None);
        }
        let s = String::from_utf8_lossy(&out.stdout);
        let lines: Vec<&str> = s.trim_end_matches('\n').split('\n').collect();
        if lines.len() != 1 || lines[0].is_empty() {
            return Ok(None);
        }
        let Some(patch) = lines[0].split_whitespace().next() else {
            return Ok(None);
        };
        Ok(valid_sha(patch).then(|| patch.to_string()))
    }

    fn rebase_onto(&self, onto: &str, upstream: &str) -> Result<bool, ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        let out = self.git_run(
            wt,
            &[
                "rebase".into(),
                "--merge".into(),
                "--no-fork-point".into(),
                "--no-autosquash".into(),
                "--no-autostash".into(),
                "--no-update-refs".into(),
                "--reapply-cherry-picks".into(),
                "--empty=keep".into(),
                "--onto".into(),
                onto.into(),
                upstream.into(),
            ],
            None,
        )?;
        if out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if out.code == 0 {
            return Ok(true);
        }
        let _ = self.git_status(wt, &["rebase".into(), "--abort".into()]);
        Ok(false)
    }

    fn renumber_signature(&mut self, sha: &str) -> Result<Option<String>, ReceiveErr> {
        let wt = self.wt.as_ref().unwrap();
        let p_out = self.git_run(
            wt,
            &[
                "show".into(),
                "-s".into(),
                "--no-show-signature".into(),
                "--no-notes".into(),
                "--format=%H %P".into(),
                sha.into(),
            ],
            None,
        )?;
        if p_out.code != 0 {
            return Ok(None);
        }
        let parents_line = String::from_utf8_lossy(&p_out.stdout);
        let parts: Vec<&str> = parents_line.split_whitespace().collect();
        if parts.len() != 2 {
            return Ok(None);
        }
        let paths = self.changed_paths(parts[1], parts[0])?;
        let open_p = format!(".blt/open/{}.md", self.contract_key);
        let closed_p = format!(".blt/closed/{}.md", self.contract_key);
        if paths.len() != 1 || (paths[0] != open_p && paths[0] != closed_p) {
            return Ok(None);
        }
        let diff_out = self.candidate_diff(parts[1], parts[0])?;
        if diff_out.code != 0 {
            return Ok(None);
        }
        let Some(patch) = self.patch_id(&diff_out.stdout)? else {
            return Ok(None);
        };
        let auth_out = self.git_run(
            wt,
            &[
                "show".into(),
                "-s".into(),
                "--no-show-signature".into(),
                "--no-notes".into(),
                "--format=%an%n%ae%n%aI%n%B".into(),
                sha.into(),
            ],
            None,
        )?;
        if auth_out.code != 0 {
            return Ok(None);
        }
        let mut payload = patch.into_bytes();
        payload.push(b'\n');
        payload.extend_from_slice(&auth_out.stdout);
        if payload.last() != Some(&b'\n') {
            payload.push(b'\n');
        }
        let hash_out = self.git_run(
            wt,
            &["hash-object".into(), "--stdin".into()],
            Some(&payload),
        )?;
        let sig = String::from_utf8_lossy(&hash_out.stdout).trim().to_string();
        Ok((hash_out.code == 0 && valid_sha(&sig)).then_some(sig))
    }

    fn record_renumber(&mut self, sha: &str) -> Result<(), ReceiveErr> {
        if self.local_write(&format!("renumber-{sha}"), b"").is_err() {
            super::warn("the renumber record could not be written");
        }
        if let Some(sig) = self.renumber_signature(sha)?
            && self
                .local_write(&format!("renumber-patch-{sig}"), b"")
                .is_err()
        {
            super::warn("the renumber patch record could not be written");
        }
        Ok(())
    }

    fn renumber_view(&self, rel: &str, content: &[u8]) -> Result<Option<J>, ReceiveErr> {
        let dir = self.tmp.join("renumber-view");
        let reg = dir.join(".blt");
        if fs::create_dir_all(reg.join("open")).is_err()
            || fs::create_dir_all(reg.join("closed")).is_err()
            || fs::write(reg.join("config.json"), b"{\"prefix\":\"B\"}\n").is_err()
            || fs::write(reg.join("memory.md"), b"").is_err()
        {
            return Ok(None);
        }
        let fn_name = format!("{}.md", self.contract_key);
        let _ = fs::remove_file(reg.join("open").join(&fn_name));
        let _ = fs::remove_file(reg.join("closed").join(&fn_name));
        if fs::write(dir.join(rel), content).is_err() {
            return Ok(None);
        }
        let out = self.blt_in(&dir, &reg, &["show", &self.contract_key, "--json"])?;
        if out.code != 0 {
            return Ok(None);
        }
        let Some(mut vals) = json::stream(&out.stdout) else {
            return Ok(None);
        };
        Ok((vals.len() == 1).then(|| vals.remove(0)))
    }

    fn check_renumber(&mut self, prior: &str) -> Result<bool, ReceiveErr> {
        let parent = format!("{prior}^");
        let key = self.contract_key.clone();
        if !self.issue_at(&parent, &key)? {
            return Ok(false);
        }
        let path = self.issue_path.clone();
        let before = self.blob_bytes(&parent, &path)?;
        let Some(pre) = self.renumber_view(&path, &before)? else {
            return Ok(false);
        };
        let after = self.blob_bytes(prior, &path)?;
        let Some(post) = self.renumber_view(&path, &after)? else {
            return Ok(false);
        };
        let Some(fixed) = undo_renumber_blob(&before, &after, &after, &pre, &post, &post) else {
            return Ok(false);
        };
        if fixed != before {
            return Ok(false);
        }
        let paths = self.changed_paths(&parent, prior)?;
        Ok(paths.len() == 1 && paths[0] == path)
    }

    fn import_old_renumbers(&mut self) -> Result<(), ReceiveErr> {
        let Some(work) = &self.work else {
            return Ok(());
        };
        let Some(root) = work.parent() else {
            return Ok(());
        };
        let prefix = format!("blt-loop-pr-{}-", self.number);
        let Ok(entries) = fs::read_dir(root) else {
            return Ok(());
        };
        let mut candidates = Vec::new();
        for entry in entries.flatten() {
            let dir = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with(&prefix) {
                continue;
            }
            let wt = dir.join("pr");
            if Some(&wt) == self.wt.as_ref() {
                continue;
            }
            let Ok(d_meta) = fs::symlink_metadata(&dir) else {
                continue;
            };
            let Ok(w_meta) = fs::symlink_metadata(&wt) else {
                continue;
            };
            let Ok(g_meta) = fs::symlink_metadata(wt.join(".git")) else {
                continue;
            };
            if d_meta.file_type().is_symlink()
                || w_meta.file_type().is_symlink()
                || !w_meta.file_type().is_dir()
                || g_meta.file_type().is_symlink()
                || !g_meta.file_type().is_file()
            {
                continue;
            }
            candidates.push(wt);
        }
        for lr_wt in candidates {
            let Ok(common_out) = self.git_run(
                &lr_wt,
                &["rev-parse".into(), "--git-common-dir".into()],
                None,
            ) else {
                continue;
            };
            if common_out.code != 0 {
                continue;
            }
            let common_str = String::from_utf8_lossy(&common_out.stdout)
                .trim_end_matches('\n')
                .to_string();
            if crate::paths::canonical(lr_wt.join(common_str))
                .ok()
                .as_ref()
                != Some(&self.common)
            {
                continue;
            }
            if self
                .git_run(
                    &lr_wt,
                    &["symbolic-ref".into(), "-q".into(), "HEAD".into()],
                    None,
                )
                .is_ok_and(|o| o.code == 0)
            {
                continue;
            }
            let Ok(log_out) = self.git_run(
                &lr_wt,
                &[
                    "reflog".into(),
                    "show".into(),
                    "--no-notes".into(),
                    "--no-show-signature".into(),
                    "--format=%H%x09%gs".into(),
                    "HEAD".into(),
                ],
                None,
            ) else {
                continue;
            };
            if log_out.code != 0 {
                continue;
            }
            let log_text = String::from_utf8_lossy(&log_out.stdout).into_owned();
            for line in log_text.lines() {
                let Some((sha, msg)) = line.split_once('\t') else {
                    continue;
                };
                if !msg.starts_with("commit: Renumber ") || !valid_sha(sha) {
                    continue;
                }
                if self.local.join(format!("renumber-{sha}")).is_file() {
                    continue;
                }
                if self.check_renumber(sha).unwrap_or(false) {
                    let _ = self.record_renumber(sha);
                }
            }
        }
        let saved = self
            .common
            .join("blt-loop-receive")
            .join(format!("renumber-import-{}", self.number));
        if let Ok(text) = fs::read_to_string(saved) {
            for sha in text.lines() {
                if !valid_sha(sha) {
                    continue;
                }
                if self.local.join(format!("renumber-{sha}")).is_file() {
                    continue;
                }
                if self.check_renumber(sha).unwrap_or(false) {
                    let _ = self.record_renumber(sha);
                }
            }
        }
        Ok(())
    }

    fn find_renumbers(&mut self, list: &[String]) -> Result<Vec<String>, ReceiveErr> {
        let has_patch = fs::read_dir(&self.local)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .any(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|n| n.starts_with("renumber-patch-"))
                    && e.path().is_file()
            });
        let mut found = Vec::new();
        for sha in list {
            if self.local.join(format!("renumber-{sha}")).is_file() {
                found.push(sha.clone());
            } else if has_patch
                && let Some(sig) = self.renumber_signature(sha)?
                && self.local.join(format!("renumber-patch-{sig}")).is_file()
            {
                found.push(sha.clone());
            }
        }
        Ok(found)
    }

    fn replay_after_renumber(&mut self, prior: &str, head: &str) -> Result<bool, ReceiveErr> {
        if !self.check_renumber(prior)? {
            return Ok(false);
        }
        let parent_rev = format!("{prior}^");
        let Some(pre) = self.renumber_view(
            &self.issue_path.clone(),
            &self.blob_bytes(&parent_rev, &self.issue_path.clone())?,
        )?
        else {
            return Ok(false);
        };
        let rr_path_orig = self.issue_path.clone();
        let before = self.blob_bytes(&parent_rev, &rr_path_orig)?;
        let after = self.blob_bytes(prior, &rr_path_orig)?;
        let Some(post) = self.renumber_view(&rr_path_orig, &after)? else {
            return Ok(false);
        };
        let wt = self.wt.clone().unwrap();
        let mut rr_parent =
            self.git_out(&wt, "git rev-parse", &["rev-parse".into(), parent_rev])?;
        let rev_out = self.git_out(
            &wt,
            "git rev-list",
            &[
                "rev-list".into(),
                "--reverse".into(),
                format!("{prior}..{head}"),
            ],
        )?;
        let list: Vec<String> = rev_out
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        let key = self.contract_key.clone();
        let idx_file = self.tmp.join("renumber.index");
        for commit in list {
            let has_issue = self.issue_at(&commit, &key)?;
            let mut read_cmd = self.command_in("git", &wt)?;
            read_cmd.env("GIT_INDEX_FILE", &idx_file).args([
                "-C",
                &String::from_utf8_lossy(&path_bytes(&wt)),
                "read-tree",
                &commit,
            ]);
            let rt = self.run_timed_in_dir(read_cmd, std::time::Duration::from_secs(120), None)?;
            if rt.code != 0 {
                return Ok(false);
            }
            if has_issue {
                let rr_path = self.issue_path.clone();
                let rr_mode = self.issue_mode.clone();
                let input = self.blob_bytes(&commit, &rr_path)?;
                let Some(cur) = self.renumber_view(&rr_path, &input)? else {
                    return Ok(false);
                };
                let Some(fixed) = undo_renumber_blob(&before, &after, &input, &pre, &post, &cur)
                else {
                    return Ok(false);
                };
                let fixed_file = self.tmp.join("renumber-fixed");
                if fs::write(&fixed_file, fixed).is_err() {
                    return Ok(false);
                }
                let fixed_arg = os_from_bytes(&path_bytes(&fixed_file));
                let hash_out = self.git_run(
                    &wt,
                    &[
                        "hash-object".into(),
                        "-w".into(),
                        "--no-filters".into(),
                        fixed_arg,
                    ],
                    None,
                )?;
                let rr_blob = String::from_utf8_lossy(&hash_out.stdout)
                    .trim_end_matches('\n')
                    .to_string();
                if hash_out.code != 0 || !valid_sha(&rr_blob) {
                    return Ok(false);
                }
                let mut upd_cmd = self.command_in("git", &wt)?;
                upd_cmd.env("GIT_INDEX_FILE", &idx_file).args([
                    "-C",
                    &String::from_utf8_lossy(&path_bytes(&wt)),
                    "update-index",
                    "--cacheinfo",
                    &format!("{rr_mode},{rr_blob},{rr_path}"),
                ]);
                let uo =
                    self.run_timed_in_dir(upd_cmd, std::time::Duration::from_secs(120), None)?;
                if uo.code != 0 {
                    return Ok(false);
                }
            }
            let mut wt_cmd = self.command_in("git", &wt)?;
            wt_cmd.env("GIT_INDEX_FILE", &idx_file).args([
                "-C",
                &String::from_utf8_lossy(&path_bytes(&wt)),
                "write-tree",
            ]);
            let wo = self.run_timed_in_dir(wt_cmd, std::time::Duration::from_secs(120), None)?;
            let tree = String::from_utf8_lossy(&wo.stdout)
                .trim_end_matches('\n')
                .to_string();
            if wo.code != 0 || !valid_sha(&tree) {
                return Ok(false);
            }
            let author_out = self.git_out(
                &wt,
                "git show",
                &[
                    "show".into(),
                    "-s".into(),
                    "--no-show-signature".into(),
                    "--no-notes".into(),
                    "--format=%an%n%ae%n%aI".into(),
                    commit.clone(),
                ],
            )?;
            let mut alines = author_out.lines();
            let an = alines.next().unwrap_or("");
            let ae = alines.next().unwrap_or("");
            let ad = alines.next().unwrap_or("");
            let raw_commit = self.git_run(
                &wt,
                &["cat-file".into(), "commit".into(), commit.into()],
                None,
            )?;
            if raw_commit.code != 0 {
                return Ok(false);
            }
            let msg_bytes = match raw_commit.stdout.windows(2).position(|w| w == b"\n\n") {
                Some(p) => &raw_commit.stdout[p + 2..],
                None => b"".as_slice(),
            };
            let msg_file = self.tmp.join("renumber-message");
            if fs::write(&msg_file, msg_bytes).is_err() {
                return Ok(false);
            }
            let mut ct_cmd = self.command_in("git", &wt)?;
            ct_cmd
                .env("GIT_AUTHOR_NAME", an)
                .env("GIT_AUTHOR_EMAIL", ae)
                .env("GIT_AUTHOR_DATE", ad)
                .args([
                    "-C",
                    &String::from_utf8_lossy(&path_bytes(&wt)),
                    "commit-tree",
                    &tree,
                    "-p",
                    &rr_parent,
                    "-F",
                    &String::from_utf8_lossy(&path_bytes(&msg_file)),
                ]);
            let co = self.run_timed_in_dir(ct_cmd, std::time::Duration::from_secs(120), None)?;
            if co.code != 0 {
                return Ok(false);
            }
            rr_parent = String::from_utf8_lossy(&co.stdout)
                .trim_end_matches('\n')
                .to_string();
        }
        let co_out = self.git_run(
            &wt,
            &["checkout".into(), "--detach".into(), rr_parent.into()],
            None,
        )?;
        Ok(co_out.code == 0)
    }

    fn reuse_renumber(&mut self) -> Result<bool, ReceiveErr> {
        let Some(rec) = &self.audit_record else {
            return Ok(false);
        };
        if !rec.get("base").is_some_and(|v| v.is(&self.base))
            || !rec.get("head").is_some_and(|v| v.is(&self.head))
            || !rec
                .get("contract")
                .is_some_and(|v| v.is(&self.contract_hash))
        {
            return Ok(false);
        }
        let Some(sha) = rec.get("candidate").and_then(J::str).map(str::to_string) else {
            return Ok(false);
        };
        if !self.local.join(format!("renumber-{sha}")).is_file() {
            return Ok(false);
        }
        let wt = self.wt.clone().unwrap();
        let cat = self.git_run(
            &wt,
            &["cat-file".into(), "-t".into(), sha.clone().into()],
            None,
        )?;
        if cat.code != 0 || String::from_utf8_lossy(&cat.stdout).trim() != "commit" {
            return Ok(false);
        }
        if !self.git_ok(
            &wt,
            &[
                "merge-base".into(),
                "--is-ancestor".into(),
                self.base.clone().into(),
                sha.clone().into(),
            ],
        )? {
            return Ok(false);
        }
        self.git_out(
            &wt,
            "git checkout --detach",
            &["checkout".into(), "--detach".into(), sha.clone()],
        )?;
        self.candidate = sha;
        Ok(true)
    }

    fn reapply_renumber(
        &mut self,
        head: &str,
        issue_path: &str,
        target: u64,
    ) -> Result<bool, ReceiveErr> {
        let Some(rec) = &self.audit_record else {
            return Ok(false);
        };
        let origin = rec
            .get("origin")
            .and_then(J::str)
            .or_else(|| rec.get("head").and_then(J::str));
        let patch = rec.get("patch").and_then(J::str).unwrap_or("");
        if rec.get("base").is_some_and(|v| v.is(&self.base))
            || !rec.get("head").is_some_and(|v| v.is(&self.head))
            || origin != Some(self.head_origin.as_str())
            || !rec
                .get("contract")
                .is_some_and(|v| v.is(&self.contract_hash))
            || patch.is_empty()
        {
            return Ok(false);
        }
        let Some(old) = rec.get("candidate").and_then(J::str).map(str::to_string) else {
            return Ok(false);
        };
        let patch = patch.to_string();
        if !self.local.join(format!("renumber-{old}")).is_file() {
            return Ok(false);
        }
        let wt = self.wt.clone().unwrap();
        let show = self.git_run(
            &wt,
            &["show".into(), format!("{old}:{issue_path}").into()],
            None,
        )?;
        if show.code != 0 {
            return Ok(false);
        }
        if issue_number_str(&show.stdout).as_deref() != Some(&target.to_string()) {
            return Ok(false);
        }
        let cp = self.git_run(
            &wt,
            &["cherry-pick".into(), "--no-edit".into(), old.into()],
            None,
        )?;
        if cp.code == 124 {
            return Err(self.timed_out("git"));
        }
        if cp.code == 0 {
            let new_sha = self.git_out(
                &wt,
                "git rev-parse HEAD",
                &["rev-parse".into(), "HEAD".into()],
            )?;
            let diff_out = self.candidate_diff(&self.base, &new_sha)?;
            if diff_out.code == 0
                && self.patch_id(&diff_out.stdout)?.as_deref() == Some(patch.as_str())
            {
                self.candidate = new_sha.clone();
                self.record_renumber(&new_sha)?;
                return Ok(true);
            }
        } else if self.git_ok(
            &wt,
            &[
                "rev-parse".into(),
                "--verify".into(),
                "-q".into(),
                "CHERRY_PICK_HEAD".into(),
            ],
        )? {
            self.git_out(
                &wt,
                "git cherry-pick --abort",
                &["cherry-pick".into(), "--abort".into()],
            )?;
        }
        self.git_out(
            &wt,
            "git checkout --detach",
            &["checkout".into(), "--detach".into(), head.to_string()],
        )?;
        Ok(false)
    }

    pub(crate) fn prepare_candidate(&mut self) -> Result<(), ReceiveErr> {
        let wt = self.wt.clone().unwrap();
        let mut pc_head = self.git_out(
            &wt,
            "git rev-parse HEAD",
            &["rev-parse".into(), "HEAD".into()],
        )?;
        let merge_base = self.git_out(
            &wt,
            "git merge-base",
            &["merge-base".into(), self.base.clone(), pc_head.clone()],
        )?;
        let pc_rebase = !self.git_ok(
            &wt,
            &[
                "merge-base".into(),
                "--is-ancestor".into(),
                self.base.clone().into(),
                pc_head.clone().into(),
            ],
        )?;
        let mut pc_renumber = false;
        let mut pc_target: u64 = 0;
        if !self.contract_key.is_empty() {
            self.base_numbers()?;
            let base_number = self
                .base_numbers
                .iter()
                .find(|(k, _)| k == &self.contract_key)
                .map(|(_, n)| *n);
            pc_target = base_number.unwrap_or_else(|| self.base_max + 1);
            let blob = self.blob_bytes(&pc_head, &self.contract_issue_path)?;
            let Some(cur_str) = issue_number_str(&blob) else {
                return Err(self.contract_invalid("the issue file has no number header"));
            };
            let cur_num = self.check_issue_number(&cur_str)?;
            if base_number.is_none()
                && let Some((key, rel)) = self.local_number_owner(pc_target)?
            {
                let retry = String::from_utf8_lossy(&self.retry);
                return Err(self.stop(
                    &format!(
                        "the pull request adds a new issue with number {pc_target}, which the local registry already uses for {key} at {rel}."
                    ),
                    &format!(
                        "give the local issue another number or remove it, then run {retry} again"
                    ),
                    None,
                ));
            }
            if cur_num != pc_target {
                pc_renumber = true;
            }
        }
        if !pc_rebase && !pc_renumber {
            self.candidate = pc_head;
            return Ok(());
        }
        if !self.can_edit {
            return Err(self.no_edit("the fork does not let maintainers edit the branch"));
        }
        if pc_renumber && self.reuse_renumber()? {
            return Ok(());
        }
        let mut pc_priors = Vec::new();
        if !self.contract_key.is_empty() {
            if pc_renumber {
                self.import_old_renumbers()?;
            }
            let list_out = self.git_out(
                &wt,
                "git rev-list",
                &["rev-list".into(), format!("{merge_base}..{pc_head}")],
            )?;
            let list: Vec<String> = list_out
                .lines()
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect();
            pc_priors = self.find_renumbers(&list)?;
        }
        let pc_drop = !pc_priors.is_empty() && pc_renumber;
        let key = self.contract_key.clone();
        if pc_rebase
            && !key.is_empty()
            && self.base_numbers.iter().any(|(k, _)| k == &key)
            && !self.issue_at(&merge_base, &key)?
        {
            return Err(self.no_edit("the issue key first appeared on both sides"));
        }
        let single_head_prior = pc_priors.len() == 1 && pc_priors[0] == pc_head;
        if pc_rebase || (pc_drop && !single_head_prior) {
            let drv = self.git_run(
                &wt,
                &[
                    "config".into(),
                    "--name-only".into(),
                    "--get-regexp".into(),
                    "^merge\\..+\\.driver$".into(),
                ],
                None,
            )?;
            if drv.code == 0 {
                return Err(self.stop(
                    "the git config has a custom merge driver; receive cannot rebase safely.",
                    "a person rebases the pull request by hand",
                    None,
                ));
            }
            if drv.code == 124 {
                return Err(self.timed_out("git"));
            }
            if drv.code != 1 {
                return Err(self.stop(
                    &format!("git config failed: {}", safe_line(&drv.stderr)),
                    &format!(
                        "fix the cause, then run {} again",
                        String::from_utf8_lossy(&self.retry)
                    ),
                    None,
                ));
            }
            let merges = self.git_out(
                &wt,
                "git rev-list",
                &[
                    "rev-list".into(),
                    "--merges".into(),
                    "--count".into(),
                    format!("{merge_base}..{pc_head}"),
                ],
            )?;
            if merges != "0" {
                return Err(self.no_edit("the branch has merge commits a plain rebase could lose"));
            }
        }
        if pc_rebase {
            if !self.rebase_onto(&self.base, &merge_base)? {
                return Err(self.no_edit(&format!(
                    "the rebase onto {} stopped at a conflict",
                    self.base_name
                )));
            }
            pc_head = self.git_out(
                &wt,
                "git rev-parse HEAD",
                &["rev-parse".into(), "HEAD".into()],
            )?;
            if !self.git_ok(
                &wt,
                &[
                    "merge-base".into(),
                    "--is-ancestor".into(),
                    self.base.clone().into(),
                    pc_head.clone().into(),
                ],
            )? {
                return Err(self.stop(
                    &format!(
                        "the rebase did not put the candidate on {}.",
                        self.base_name
                    ),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            self.inspect_blt_tree(&pc_head)?;
            let mut rebased = Vec::with_capacity(pc_priors.len());
            for prior in &pc_priors {
                let dist = self.git_out(
                    &wt,
                    "git rev-list",
                    &[
                        "rev-list".into(),
                        "--count".into(),
                        format!("{prior}..{}", self.head),
                    ],
                )?;
                let mapped = self.git_out(
                    &wt,
                    "git rev-parse",
                    &["rev-parse".into(), format!("{pc_head}~{dist}")],
                )?;
                if !pc_drop {
                    self.record_renumber(&mapped)?;
                }
                rebased.push(mapped);
            }
            pc_priors = rebased;
        }
        if pc_drop {
            for prior in &pc_priors {
                if prior == &pc_head {
                    self.git_out(
                        &wt,
                        "git checkout --detach",
                        &["checkout".into(), "--detach".into(), format!("{prior}^")],
                    )?;
                } else if !self.replay_after_renumber(prior, &pc_head)? {
                    return Err(self.no_edit(
                        "the earlier renumber could not be replaced without changing the author's work",
                    ));
                }
                pc_head = self.git_out(
                    &wt,
                    "git rev-parse HEAD",
                    &["rev-parse".into(), "HEAD".into()],
                )?;
            }
            if !self.issue_at(&pc_head, &key)? {
                return Err(self.contract_invalid("the issue file does not survive the rebase"));
            }
            let ipath = self.issue_path.clone();
            let blob = self.blob_bytes(&pc_head, &ipath)?;
            let Some(now_str) = issue_number_str(&blob) else {
                return Err(self.contract_invalid("the issue file has no number header"));
            };
            if now_str.parse::<u64>().ok() == Some(pc_target) {
                pc_renumber = false;
            }
        }
        if pc_renumber {
            self.inspect_blt_tree(&pc_head)?;
            self.check_worktree_bytes(&pc_head)?;
            if !self.issue_at(&pc_head, &key)? {
                return Err(self.contract_invalid("the issue file does not survive the rebase"));
            }
            let ipath = self.issue_path.clone();
            if pc_rebase && self.reapply_renumber(&pc_head, &ipath, pc_target)? {
                return Ok(());
            }
            let target_s = pc_target.to_string();
            let upd = self.blt_in(
                &wt,
                &wt.join(".blt"),
                &["update", &key, "--number", &target_s],
            )?;
            if upd.code == 124 {
                return Err(self.timed_out("blt"));
            }
            if upd.code != 0 {
                return Err(self.stop(
                    &format!(
                        "blt update {key} --number {target_s} failed: {}",
                        safe_line(&upd.stderr)
                    ),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            if !self.git_ok(&wt, &["add".into(), "--".into(), ipath.clone().into()])? {
                return Err(self.stop(
                    "git add failed.",
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            let title_s = String::from_utf8_lossy(&self.contract_title).into_owned();
            let cmt = self.git_run(
                &wt,
                &[
                    "commit".into(),
                    "--only".into(),
                    "-m".into(),
                    format!("Renumber {title_s}").into(),
                    "--".into(),
                    ipath.clone().into(),
                ],
                None,
            )?;
            if cmt.code == 124 {
                return Err(self.timed_out("git"));
            }
            if cmt.code != 0 {
                return Err(self.stop(
                    &format!("the renumber commit failed: {}", safe_line(&cmt.stderr)),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            let new_sha = self.git_out(
                &wt,
                "git rev-parse HEAD",
                &["rev-parse".into(), "HEAD".into()],
            )?;
            let changed = self.changed_paths(&pc_head, &new_sha)?;
            if changed.len() != 1 || changed[0] != ipath {
                return Err(self.stop(
                    &format!("the renumber commit changed more than {ipath}."),
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            let blob = self.blob_bytes(&new_sha, &ipath)?;
            if issue_number_str(&blob).as_deref() != Some(target_s.as_str()) {
                return Err(self.stop(
                    "the renumber commit has a wrong number header.",
                    "a person reviews the pull request by hand",
                    None,
                ));
            }
            pc_head = new_sha.clone();
            self.record_renumber(&new_sha)?;
        }
        self.candidate = pc_head;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{is_renumber_event, undo_renumber_blob};
    use crate::json::J;

    #[test]
    fn undo_renumber_blob_restores_pre_issue_and_rejects_ambiguous_history() {
        assert!(is_renumber_event(
            "- 2026-01-01 00:00:00 UTC number: B1 -> B3"
        ));
        assert!(!is_renumber_event("- 2026-01-01 00:00:00 UTC approved"));
        assert!(!is_renumber_event(
            "- 2026-01-01 00:00:00 UTC number: B1 -> B3\nextra"
        ));

        let before = b"---\nid: \"2bbbbb\"\nnumber: 1\ntitle: \"PR\"\nupdated_at: \"2026-01-01T00:00:00Z\"\n---\n\nBody.\n\n## History\n\n- 2026-01-01 00:00:00 UTC approved\n\n## Notes\n";
        let after = b"---\nid: \"2bbbbb\"\nnumber: 3\ntitle: \"PR\"\nupdated_at: \"2026-01-02T00:00:00Z\"\n---\n\nBody.\n\n## History\n\n- 2026-01-01 00:00:00 UTC approved\n- 2026-01-02 00:00:00 UTC number: B1 -> B3\n\n## Notes\n";
        let pre = J::Obj(vec![(
            "history".into(),
            J::Str("- 2026-01-01 00:00:00 UTC approved".into()),
        )]);
        let post = J::Obj(vec![(
            "history".into(),
            J::Str(
                "- 2026-01-01 00:00:00 UTC approved\n- 2026-01-02 00:00:00 UTC number: B1 -> B3"
                    .into(),
            ),
        )]);
        let cur = post.clone();
        let restored = undo_renumber_blob(before, after, after, &pre, &post, &cur).unwrap();
        assert_eq!(restored, before);

        let cur_extra = J::Obj(vec![(
            "history".into(),
            J::Str("- 2026-01-01 00:00:00 UTC approved\n- 2026-01-02 00:00:00 UTC number: B1 -> B3\n- 2026-01-02 00:00:00 UTC number: B1 -> B3".into()),
        )]);
        assert_eq!(
            undo_renumber_blob(before, after, after, &pre, &post, &cur_extra),
            None
        );
    }
}
