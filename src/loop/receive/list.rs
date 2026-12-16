use super::preflight::{check_whole_id, path_issue_key};
use super::{Receive, ReceiveErr, parse_url, safe_line, sanitize_display, valid_sha};
use crate::json::J;
use std::collections::BTreeSet;
use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn clean_field(text: &str) -> String {
    let flat: String = sanitize_display(text)
        .chars()
        .map(|c| match c {
            '\u{2028}' | '\u{2029}' => ' ',
            _ => c,
        })
        .collect();
    safe_line(flat.as_bytes())
}

impl Receive {
    fn list_unexpected(&self) -> ReceiveErr {
        self.stop(
            "GitHub returned unexpected pull request data.",
            &format!("run {} again", String::from_utf8_lossy(&self.retry)),
            None,
        )
    }

    fn list_preflight(&mut self) -> Result<(), ReceiveErr> {
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let retry = String::from_utf8_lossy(&self.retry).into_owned();
        for tool in ["git", "gh"] {
            if self.find_tool(tool).is_some() {
                continue;
            }
            if tool == "gh" {
                return Err(self.stop(
                    "gh is required but not installed",
                    "install gh: https://cli.github.com/",
                    None,
                ));
            }
            return Err(self.stop(
                &format!("{tool} is required but not installed"),
                &format!("install {tool}, then run {retry} again"),
                None,
            ));
        }
        let top = self.git_out(
            &cwd,
            "git rev-parse --show-toplevel",
            &["rev-parse".into(), "--show-toplevel".into()],
        )?;
        self.main = crate::paths::canonical(Path::new(&top)).map_err(|_| ReceiveErr::Stop(2))?;
        let main_dir = self.main.clone();
        let url_out = self.git_run(
            &main_dir,
            &["config".into(), "--get".into(), "remote.origin.url".into()],
            None,
        )?;
        if url_out.code == 124 {
            return Err(self.timed_out("git"));
        }
        if url_out.code != 0 {
            return Err(self.stop(
                "there is no remote origin.",
                &format!("point origin at the upstream repository, then run {retry} again"),
                None,
            ));
        }
        self.origin_url = String::from_utf8_lossy(&url_out.stdout)
            .trim_end_matches('\n')
            .to_string();
        let Some((host, repo)) = parse_url(&self.origin_url) else {
            return Err(self.stop(
                "origin is not a GitHub URL that receive can use.",
                "use https://HOST/OWNER/REPO, git@HOST:OWNER/REPO or ssh://git@HOST/OWNER/REPO as the url of origin",
                None,
            ));
        };
        self.host = host;
        self.repo = repo;
        self.require_gh(
            "api",
            &[
                "api",
                "--hostname",
                "github.com",
                "--paginate",
                "--method",
                "GET",
                "-f",
                "key=value",
                "-F",
                "number=1",
            ],
        )?;
        let auth = self.gh_run(
            &main_dir,
            &[
                "auth".into(),
                "status".into(),
                "--hostname".into(),
                self.host.clone().into(),
            ],
            &[],
        )?;
        if auth.code == 124 {
            return Err(self.timed_out("gh"));
        }
        if auth.code != 0 {
            return Err(self.stop(
                &format!("gh is not logged in on {}.", self.host),
                "gh auth login",
                None,
            ));
        }
        let host = self.host.clone();
        self.git_conf(
            &format!("credential.https://{host}.helper"),
            "!gh auth git-credential",
        );
        let heads = self.git_run(
            &main_dir,
            &[
                "ls-remote".into(),
                "--symref".into(),
                "origin".into(),
                "HEAD".into(),
            ],
            None,
        )?;
        if heads.code == 124 {
            return Err(self.timed_out("git"));
        }
        if heads.code != 0 {
            return Err(self.stop(
                &format!("git ls-remote origin failed: {}", safe_line(&heads.stderr)),
                &format!("fix the cause (access to origin), then run {retry} again"),
                None,
            ));
        }
        let mut base_ref = String::new();
        let mut tip = String::new();
        for line in String::from_utf8_lossy(&heads.stdout).lines() {
            if let Some((f1, f2)) = line.split_once('\t')
                && f2 == "HEAD"
            {
                if let Some(name) = f1.strip_prefix("ref: refs/heads/") {
                    base_ref = name.to_string();
                } else {
                    tip = f1.to_string();
                }
            }
        }
        if !self.safe_ref(&base_ref)? || !valid_sha(&tip) {
            return Err(self.stop(
                "cannot tell the default branch of origin.",
                &format!("check the remote origin, then run {retry} again"),
                None,
            ));
        }
        self.base_name = base_ref;
        Ok(())
    }

    fn list_is_base(&self, pr: &J) -> Result<bool, ReceiveErr> {
        let Some(base) = pr.get("base") else {
            return Err(self.list_unexpected());
        };
        if base.fields().is_none() {
            return Err(self.list_unexpected());
        }
        let Some(base_ref) = base.get("ref").and_then(J::str) else {
            return Err(self.list_unexpected());
        };
        if base_ref != self.base_name {
            return Ok(false);
        }
        let Some(base_repo) = base.get("repo") else {
            return Err(self.list_unexpected());
        };
        let Some(base_name) = base_repo.get("full_name").and_then(J::str) else {
            return Err(self.list_unexpected());
        };
        Ok(base_name == self.repo)
    }

    fn list_is_fork(&self, pr: &J) -> Result<bool, ReceiveErr> {
        let Some(head) = pr.get("head") else {
            return Err(self.list_unexpected());
        };
        if head.fields().is_none() {
            return Err(self.list_unexpected());
        }
        let Some(head_repo) = head.get("repo") else {
            return Ok(false);
        };
        if matches!(head_repo, J::Null) {
            return Ok(false);
        }
        if head_repo.fields().is_none() {
            return Err(self.list_unexpected());
        }
        if !matches!(head_repo.get("fork"), Some(J::Bool(true))) {
            return Ok(false);
        }
        let Some(full_name) = head_repo.get("full_name").and_then(J::str) else {
            return Err(self.list_unexpected());
        };
        Ok(full_name != self.repo)
    }

    fn list_pr_issue_keys(&self, number: &str) -> Result<Vec<String>, ReceiveErr> {
        let endpoint = format!("repos/{}/pulls/{}/files", self.repo, number);
        let files = self.gh_api_pages(&endpoint, &["--method", "GET", "-f", "per_page=100"])?;
        let mut keys = BTreeSet::new();
        for file in files {
            if file.fields().is_none() {
                return Err(self.list_unexpected());
            }
            let Some(name) = file.get("filename").and_then(J::str) else {
                return Err(self.list_unexpected());
            };
            if let Some(key) = path_issue_key(name.as_bytes()) {
                keys.insert(key);
            }
            if let Some(prev) = file.get("previous_filename").and_then(J::str)
                && let Some(key) = path_issue_key(prev.as_bytes())
            {
                keys.insert(key);
            }
        }
        Ok(keys.into_iter().collect())
    }

    pub(crate) fn list(&mut self) -> Result<u8, ReceiveErr> {
        self.list_preflight()?;
        let base_filter = format!("base={}", self.base_name);
        let pulls = self.gh_api_pages(
            &format!("repos/{}/pulls", self.repo),
            &[
                "--method",
                "GET",
                "-f",
                "state=open",
                "-f",
                &base_filter,
                "-f",
                "per_page=100",
            ],
        )?;
        let mut rows: Vec<(String, String, String, String)> = Vec::new();
        for pr in pulls {
            if pr.fields().is_none() {
                return Err(self.list_unexpected());
            }
            match pr.get("state").and_then(J::str) {
                Some("open") => {}
                Some(_) => continue,
                None => return Err(self.list_unexpected()),
            }
            if !self.list_is_base(&pr)? || !self.list_is_fork(&pr)? {
                continue;
            }
            let Some(number) = check_whole_id(pr.get("number")) else {
                return Err(self.list_unexpected());
            };
            let Some(author) = pr
                .get("user")
                .and_then(|user| user.get("login"))
                .and_then(J::str)
            else {
                return Err(self.list_unexpected());
            };
            let Some(title) = pr.get("title").and_then(J::str) else {
                return Err(self.list_unexpected());
            };
            let author = clean_field(author);
            if author.is_empty() {
                return Err(self.list_unexpected());
            }
            let title = clean_field(title);
            let keys = self.list_pr_issue_keys(&number)?;
            let issue = if keys.is_empty() {
                "no issue".to_string()
            } else {
                keys.join(",")
            };
            rows.push((number, author, title, issue));
        }
        let mut out = io::stdout().lock();
        for (number, author, title, issue) in rows {
            let _ = writeln!(out, "{number} {author} {title} {issue}");
        }
        Ok(0)
    }
}
