use crate::archive;
use crate::contract_role::{self, Role};
use crate::issue::{self, Issue};
use crate::session_state::SessionState;
use crate::status;
use crate::{config, os_from_bytes, path_bytes, quote, refuse, text};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const COMMON: &str = include_str!("../../loop/roles/common.md");
const DEV: &str = include_str!("../../loop/roles/dev.md");
const AUDITING: &str = include_str!("../../loop/roles/auditing.md");
const AUDITOR: &str = include_str!("../../loop/roles/audit.md");
const LEAD: &str = include_str!("../../loop/roles/lead.md");
const GATE: &str = include_str!("../../loop/roles/gate.md");
const HANDOFF: &str = include_str!("../../loop/templates/handoff.md");
const REPORT: &str = include_str!("../../loop/templates/audit.md");
const DECISION: &str = include_str!("../../loop/templates/decision.md");

const AUDIT_USAGE: &[u8] =
    b"usage: blt-loop audit ID... or blt-loop audit ID [--extra [N]] or blt-loop audit ID --gate";

fn refuse_usage() -> io::Result<u8> {
    let mut msg = AUDIT_USAGE.to_vec();
    msg.extend_from_slice(
        b"\nWithout a flag it runs the lead; extra auditors are numbered from 2.",
    );
    refuse(&msg, None)
}

fn deny(msg: &[u8], next: Option<&[u8]>) -> u8 {
    refuse(msg, next).unwrap_or(2)
}

fn absolute(path: &Path) -> Option<PathBuf> {
    crate::paths::canonical(path).ok()
}

fn is_combining_mark(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'..='\u{036F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

fn latin_base(c: char) -> Option<&'static str> {
    Some(match c {
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'Ā' | 'ā' | 'Ă'
        | 'ă' | 'Ą' | 'ą' | 'Ǎ' | 'ǎ' | 'Ǟ' | 'ǟ' | 'Ǡ' | 'ǡ' | 'Ǻ' | 'ǻ' | 'Ȁ' | 'ȁ' | 'Ȃ'
        | 'ȃ' | 'Ȧ' | 'ȧ' | 'Ḁ' | 'ḁ' | 'Ạ' | 'ạ' | 'Ả' | 'ả' | 'Ấ' | 'ấ' | 'Ầ' | 'ầ' | 'Ẩ'
        | 'ẩ' | 'Ẫ' | 'ẫ' | 'Ậ' | 'ậ' | 'Ắ' | 'ắ' | 'Ằ' | 'ằ' | 'Ẳ' | 'ẳ' | 'Ẵ' | 'ẵ' | 'Ặ'
        | 'ặ' | 'ₐ' => "a",
        'Æ' | 'æ' => "ae",
        'Ḃ' | 'ḃ' | 'Ḅ' | 'ḅ' | 'Ḇ' | 'ḇ' => "b",
        'Ç' | 'ç' | 'Ć' | 'ć' | 'Ĉ' | 'ĉ' | 'Ċ' | 'ċ' | 'Č' | 'č' | 'Ḉ' | 'ḉ' => "c",
        'Ď' | 'ď' | 'Ḋ' | 'ḋ' | 'Ḍ' | 'ḍ' | 'Ḏ' | 'ḏ' | 'Ḑ' | 'ḑ' | 'Ḓ' | 'ḓ' => {
            "d"
        }
        'Ǆ' | 'ǅ' | 'ǆ' | 'Ǳ' | 'ǲ' | 'ǳ' => "dz",
        'È' | 'É' | 'Ê' | 'Ë' | 'è' | 'é' | 'ê' | 'ë' | 'Ē' | 'ē' | 'Ĕ' | 'ĕ' | 'Ė' | 'ė' | 'Ę'
        | 'ę' | 'Ě' | 'ě' | 'Ȅ' | 'ȅ' | 'Ȇ' | 'ȇ' | 'Ȩ' | 'ȩ' | 'Ḕ' | 'ḕ' | 'Ḗ' | 'ḗ' | 'Ḙ'
        | 'ḙ' | 'Ḛ' | 'ḛ' | 'Ḝ' | 'ḝ' | 'Ẹ' | 'ẹ' | 'Ẻ' | 'ẻ' | 'Ẽ' | 'ẽ' | 'Ế' | 'ế' | 'Ề'
        | 'ề' | 'Ể' | 'ể' | 'Ễ' | 'ễ' | 'Ệ' | 'ệ' | 'ₑ' => "e",
        'Ḟ' | 'ḟ' => "f",
        'ﬀ' => "ff",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'Ĝ' | 'ĝ' | 'Ğ' | 'ğ' | 'Ġ' | 'ġ' | 'Ģ' | 'ģ' | 'Ǧ' | 'ǧ' | 'Ǵ' | 'ǵ' | 'Ḡ' | 'ḡ' => {
            "g"
        }
        'Ĥ' | 'ĥ' | 'Ȟ' | 'ȟ' | 'Ḣ' | 'ḣ' | 'Ḥ' | 'ḥ' | 'Ḧ' | 'ḧ' | 'Ḩ' | 'ḩ' | 'Ḫ' | 'ḫ' | 'ẖ'
        | 'ₕ' => "h",
        'Ì' | 'Í' | 'Î' | 'Ï' | 'ì' | 'í' | 'î' | 'ï' | 'Ĩ' | 'ĩ' | 'Ī' | 'ī' | 'Ĭ' | 'ĭ' | 'Į'
        | 'į' | 'İ' | 'Ǐ' | 'ǐ' | 'Ȉ' | 'ȉ' | 'Ȋ' | 'ȋ' | 'ᵢ' | 'Ḭ' | 'ḭ' | 'Ḯ' | 'ḯ' | 'Ỉ'
        | 'ỉ' | 'Ị' | 'ị' => "i",
        'Ĳ' | 'ĳ' => "ij",
        'Ĵ' | 'ĵ' | 'ǰ' | 'ⱼ' => "j",
        'Ķ' | 'ķ' | 'Ǩ' | 'ǩ' | 'Ḱ' | 'ḱ' | 'Ḳ' | 'ḳ' | 'Ḵ' | 'ḵ' | 'ₖ' => "k",
        'Ĺ' | 'ĺ' | 'Ļ' | 'ļ' | 'Ľ' | 'ľ' | 'Ł' | 'ł' | 'Ḷ' | 'ḷ' | 'Ḹ' | 'ḹ' | 'Ḻ' | 'ḻ' | 'Ḽ'
        | 'ḽ' | 'ₗ' => "l",
        'Ǉ' | 'ǈ' | 'ǉ' => "lj",
        'Ḿ' | 'ḿ' | 'Ṁ' | 'ṁ' | 'Ṃ' | 'ṃ' | 'ₘ' => "m",
        'Ñ' | 'ñ' | 'Ń' | 'ń' | 'Ņ' | 'ņ' | 'Ň' | 'ň' | 'Ǹ' | 'ǹ' | 'Ṅ' | 'ṅ' | 'Ṇ' | 'ṇ' | 'Ṉ'
        | 'ṉ' | 'Ṋ' | 'ṋ' | 'ₙ' => "n",
        'Ǌ' | 'ǋ' | 'ǌ' => "nj",
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'Ō' | 'ō' | 'Ŏ' | 'ŏ' | 'Ő'
        | 'ő' | 'Ơ' | 'ơ' | 'Ǒ' | 'ǒ' | 'Ǫ' | 'ǫ' | 'Ǭ' | 'ǭ' | 'Ȍ' | 'ȍ' | 'Ȏ' | 'ȏ' | 'Ȫ'
        | 'ȫ' | 'Ȭ' | 'ȭ' | 'Ȯ' | 'ȯ' | 'Ȱ' | 'ȱ' | 'Ṍ' | 'ṍ' | 'Ṏ' | 'ṏ' | 'Ṑ' | 'ṑ' | 'Ṓ'
        | 'ṓ' | 'Ọ' | 'ọ' | 'Ỏ' | 'ỏ' | 'Ố' | 'ố' | 'Ồ' | 'ồ' | 'Ổ' | 'ổ' | 'Ỗ' | 'ỗ' | 'Ộ'
        | 'ộ' | 'Ớ' | 'ớ' | 'Ờ' | 'ờ' | 'Ở' | 'ở' | 'Ỡ' | 'ỡ' | 'Ợ' | 'ợ' | 'ₒ' => {
            "o"
        }
        'Œ' | 'œ' => "oe",
        'Ṕ' | 'ṕ' | 'Ṗ' | 'ṗ' | 'ₚ' => "p",
        'Ŕ' | 'ŕ' | 'Ŗ' | 'ŗ' | 'Ř' | 'ř' | 'Ȑ' | 'ȑ' | 'Ȓ' | 'ȓ' | 'ᵣ' | 'Ṙ' | 'ṙ' | 'Ṛ' | 'ṛ'
        | 'Ṝ' | 'ṝ' | 'Ṟ' | 'ṟ' => "r",
        'Ś' | 'ś' | 'Ŝ' | 'ŝ' | 'Ş' | 'ş' | 'Š' | 'š' | 'ſ' | 'Ș' | 'ș' | 'Ṡ' | 'ṡ' | 'Ṣ' | 'ṣ'
        | 'Ṥ' | 'ṥ' | 'Ṧ' | 'ṧ' | 'Ṩ' | 'ṩ' | 'ẛ' | 'ₛ' => "s",
        'ß' | 'ẞ' => "ss",
        'ﬅ' | 'ﬆ' => "st",
        'Ţ' | 'ţ' | 'Ť' | 'ť' | 'Ț' | 'ț' | 'Ṫ' | 'ṫ' | 'Ṭ' | 'ṭ' | 'Ṯ' | 'ṯ' | 'Ṱ' | 'ṱ' | 'ẗ'
        | 'ₜ' => "t",
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'ù' | 'ú' | 'û' | 'ü' | 'Ũ' | 'ũ' | 'Ū' | 'ū' | 'Ŭ' | 'ŭ' | 'Ů'
        | 'ů' | 'Ű' | 'ű' | 'Ų' | 'ų' | 'Ư' | 'ư' | 'Ǔ' | 'ǔ' | 'Ǖ' | 'ǖ' | 'Ǘ' | 'ǘ' | 'Ǚ'
        | 'ǚ' | 'Ǜ' | 'ǜ' | 'Ȕ' | 'ȕ' | 'Ȗ' | 'ȗ' | 'ᵤ' | 'Ṳ' | 'ṳ' | 'Ṵ' | 'ṵ' | 'Ṷ' | 'ṷ'
        | 'Ṹ' | 'ṹ' | 'Ṻ' | 'ṻ' | 'Ụ' | 'ụ' | 'Ủ' | 'ủ' | 'Ứ' | 'ứ' | 'Ừ' | 'ừ' | 'Ử' | 'ử'
        | 'Ữ' | 'ữ' | 'Ự' | 'ự' => "u",
        'ᵥ' | 'Ṽ' | 'ṽ' | 'Ṿ' | 'ṿ' => "v",
        'Ŵ' | 'ŵ' | 'Ẁ' | 'ẁ' | 'Ẃ' | 'ẃ' | 'Ẅ' | 'ẅ' | 'Ẇ' | 'ẇ' | 'Ẉ' | 'ẉ' | 'ẘ' => {
            "w"
        }
        'Ẋ' | 'ẋ' | 'Ẍ' | 'ẍ' | 'ₓ' => "x",
        'Ý' | 'ý' | 'ÿ' | 'Ŷ' | 'ŷ' | 'Ÿ' | 'Ȳ' | 'ȳ' | 'Ẏ' | 'ẏ' | 'ẙ' | 'Ỳ' | 'ỳ' | 'Ỵ' | 'ỵ'
        | 'Ỷ' | 'ỷ' | 'Ỹ' | 'ỹ' => "y",
        'Ź' | 'ź' | 'Ż' | 'ż' | 'Ž' | 'ž' | 'Ẑ' | 'ẑ' | 'Ẓ' | 'ẓ' | 'Ẕ' | 'ẕ' => {
            "z"
        }
        _ => return None,
    })
}

fn push_part(out: &mut Vec<u8>, pending: &mut bool, part: &[u8]) {
    if *pending && !out.is_empty() {
        out.push(b'-');
    }
    out.extend_from_slice(part);
    *pending = false;
}

fn slug(title: &str) -> String {
    let mut out = Vec::new();
    let mut pending = false;
    for c in title.chars() {
        if is_combining_mark(c) {
            continue;
        }
        if c.is_ascii() {
            let b = (c as u8).to_ascii_lowercase();
            if b.is_ascii_lowercase() || b.is_ascii_digit() {
                push_part(&mut out, &mut pending, &[b]);
            } else {
                pending = true;
            }
        } else if let Some(base) = latin_base(c) {
            push_part(&mut out, &mut pending, base.as_bytes());
        } else {
            pending = true;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

enum Place {
    Here,
    Kept {
        worktree: Vec<u8>,
        branch: Vec<u8>,
    },
    New {
        main: PathBuf,
        main_branch: Vec<u8>,
        worktree: PathBuf,
        branch: String,
    },
}

fn last_event(issue: &Issue) -> &str {
    issue
        .history
        .lines()
        .rev()
        .find_map(|line| {
            let rest = line.strip_prefix("- ")?;
            let (_, text) = rest.split_once(" UTC ")?;
            (text.starts_with("submitted for review")
                || text.starts_with("rework requested")
                || text.starts_with("reopened:"))
            .then_some(text)
        })
        .unwrap_or("")
}

pub(crate) fn kept_place(issue: &Issue) -> Option<(Vec<u8>, Vec<u8>, String)> {
    let mut n = issue.rounds + 1;
    while n > issue.reopen_rounds {
        let file = format!("{}/review/{}/handoff.md", issue.docs, status::round_name(n));
        let path = issue.root.join(&file);
        if path.is_file()
            && let Some(worktree) = status::recorded(&path, "Worktree")
        {
            let branch = status::recorded(&path, "Branch").unwrap_or_default();
            return Some((worktree, branch, file));
        }
        n -= 1;
    }
    None
}

fn git_stdout<S: AsRef<OsStr>>(cwd: &Path, args: &[S]) -> Option<Vec<u8>> {
    issue::git_stdout(cwd, args).map(|mut out| {
        while out.last() == Some(&b'\n') {
            out.pop();
        }
        out
    })
}

fn git_quiet<S: AsRef<OsStr>>(cwd: &Path, args: &[S]) -> bool {
    issue::git_run(cwd, args).is_some_and(|out| out.status.success())
}

fn git_at(dir: &Path, args: &[&str]) -> Vec<OsString> {
    let mut full = Vec::with_capacity(args.len() + 2);
    full.push(OsString::from("-C"));
    full.push(os_from_bytes(&path_bytes(dir)));
    full.extend(args.iter().map(OsString::from));
    full
}

fn code_at(here: &Path) -> Option<(Vec<u8>, Vec<u8>)> {
    let top = git_stdout(here, &["rev-parse", "--show-toplevel"])?;
    if top.is_empty() {
        return None;
    }
    let code = absolute(&PathBuf::from(os_from_bytes(&top)))
        .map(|top| path_bytes(&top).into_owned())
        .unwrap_or_default();
    if code.is_empty() {
        return None;
    }
    let branch =
        git_stdout(here, &["symbolic-ref", "-q", "--short", "HEAD"]).unwrap_or_else(|| {
            let mut branch = b"detached at ".to_vec();
            branch.extend_from_slice(
                &git_stdout(here, &["rev-parse", "--short", "HEAD"])
                    .unwrap_or_else(|| b"no commit".to_vec()),
            );
            branch
        });
    Some((code, branch))
}

fn plan_worktree(issue: &Issue, loop_name: &[u8]) -> Result<Place, u8> {
    let root = &issue.root;
    let id = issue.id.as_str();
    if git_stdout(root, &["rev-parse", "--show-toplevel"]).is_none_or(|top| top.is_empty()) {
        let mut msg = b"the blt-loop mode is worktree, but the registry ".to_vec();
        msg.extend_from_slice(&path_bytes(root));
        msg.extend_from_slice(b" is not in a git repository.");
        let mut next = b"a person sets the mode to checkout with ".to_vec();
        next.extend_from_slice(loop_name);
        next.extend_from_slice(b" config");
        return Err(deny(&msg, Some(&next)));
    }
    let list = issue::command("git", root)
        .and_then(|mut cmd| {
            cmd.args(["worktree", "list", "--porcelain"])
                .stderr(std::process::Stdio::inherit())
                .output()
        })
        .map(|out| out.stdout)
        .unwrap_or_default();
    let mut lines = text::lines(&list);
    let first = lines
        .next()
        .and_then(|line| line.strip_prefix(b"worktree "));
    if lines.next() == Some(b"bare") {
        let mut msg = b"the blt-loop mode is worktree, but the registry ".to_vec();
        msg.extend_from_slice(&path_bytes(root));
        msg.extend_from_slice(
            b" is in a linked worktree of a bare repository: there is no main checkout.",
        );
        let mut next = b"a person sets the mode to checkout with ".to_vec();
        next.extend_from_slice(loop_name);
        next.extend_from_slice(b" config");
        return Err(deny(&msg, Some(&next)));
    }
    let main = first
        .and_then(|first| absolute(&PathBuf::from(os_from_bytes(first))))
        .ok_or_else(|| {
            let mut msg = b"the main checkout of ".to_vec();
            msg.extend_from_slice(&path_bytes(root));
            msg.extend_from_slice(b" is missing.");
            deny(&msg, None)
        })?;
    let main_branch = match git_stdout(
        root,
        &git_at(&main, &["symbolic-ref", "-q", "--short", "HEAD"]),
    ) {
        Some(branch) if !branch.is_empty() => branch,
        _ => {
            let mut msg = b"the blt-loop mode is worktree, but the main checkout ".to_vec();
            msg.extend_from_slice(&path_bytes(&main));
            msg.extend_from_slice(b" is not on a branch.");
            let mut next = b"check out a branch in ".to_vec();
            next.extend_from_slice(&quote(&path_bytes(&main), false));
            next.push(b',');
            next.extend_from_slice(b" then run ");
            next.extend_from_slice(loop_name);
            next.extend_from_slice(format!(" dev {id} again").as_bytes());
            return Err(deny(&msg, Some(&next)));
        }
    };
    let lower = issue.id.to_ascii_lowercase();
    let mut name = main
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_default();
    name.push(format!("-{lower}"));
    let new_worktree = main
        .parent()
        .map(|parent| parent.join(&name))
        .unwrap_or_else(|| PathBuf::from(&name));
    let title = slug(&issue.title);
    let new_branch = if title.is_empty() {
        lower
    } else {
        format!("{lower}-{title}")
    };
    let mut found = Vec::new();
    let mut verb = "exists";
    let mut it = "it";
    if new_worktree.exists() || new_worktree.symlink_metadata().is_ok() {
        found.extend_from_slice(b"the path ");
        found.extend_from_slice(&path_bytes(&new_worktree));
    } else {
        let registered = [b"worktree ".as_slice(), &path_bytes(&new_worktree)].concat();
        if text::lines(&list).any(|line| line == registered.as_slice()) {
            let mut msg = format!(
                "the blt-loop mode is worktree, and no handoff of {id} records a worktree, but git still registers the worktree "
            )
            .into_bytes();
            msg.extend_from_slice(&path_bytes(&new_worktree));
            msg.extend_from_slice(
                b", whose directory is gone. blt-loop does not reuse or remove it.",
            );
            let mut next = b"a person runs git worktree prune in ".to_vec();
            next.extend_from_slice(&quote(&path_bytes(&main), false));
            next.extend_from_slice(b", then runs ");
            next.extend_from_slice(loop_name);
            next.extend_from_slice(format!(" dev {id} again").as_bytes());
            return Err(deny(&msg, Some(&next)));
        }
    }
    if git_quiet(
        root,
        &git_at(
            &main,
            &[
                "show-ref",
                "--verify",
                "-q",
                &format!("refs/heads/{new_branch}"),
            ],
        ),
    ) {
        if !found.is_empty() {
            verb = "exist";
            it = "them";
            found.extend_from_slice(b" and ");
        }
        found.extend_from_slice(format!("the branch {new_branch}").as_bytes());
    }
    if !found.is_empty() {
        let mut msg = format!(
            "the blt-loop mode is worktree, and no handoff of {id} records a worktree, but "
        )
        .into_bytes();
        msg.extend_from_slice(&found);
        msg.extend_from_slice(
            format!(" already {verb}. blt-loop does not reuse or remove {it}.").as_bytes(),
        );
        let mut next = format!("a person removes or renames {it}, then runs ").into_bytes();
        next.extend_from_slice(loop_name);
        next.extend_from_slice(format!(" dev {id} again").as_bytes());
        return Err(deny(&msg, Some(&next)));
    }
    Ok(Place::New {
        main,
        main_branch,
        worktree: new_worktree,
        branch: new_branch,
    })
}

fn place_code(issue: &Issue, mode: Option<&str>, loop_name: &[u8]) -> Result<Place, u8> {
    if let Some((worktree, branch, file)) = kept_place(issue) {
        if !issue.root.join(os_from_bytes(&worktree)).is_dir() {
            let mut msg = format!(
                "the worktree recorded for {} in {file} does not exist: ",
                issue.id
            )
            .into_bytes();
            msg.extend_from_slice(&worktree);
            msg.push(b'.');
            let mut next = b"a person restores it, or writes the place of the code in the Worktree: and Branch: lines of ".to_vec();
            next.extend_from_slice(file.as_bytes());
            next.extend_from_slice(b", then runs ");
            next.extend_from_slice(loop_name);
            next.extend_from_slice(format!(" dev {} again", issue.id).as_bytes());
            return Err(deny(&msg, Some(&next)));
        }
        return Ok(Place::Kept { worktree, branch });
    }
    if mode == Some("worktree") {
        return plan_worktree(issue, loop_name);
    }
    Ok(Place::Here)
}

fn create(path: &Path, template: &str, fields: &[(&[u8], &[u8])]) -> bool {
    if path.exists() {
        return true;
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = fs::File::create(path) {
        let _ = text::write_rendered(&mut file, template, fields);
    }
    false
}

fn record_code(path: &Path, worktree: &[u8], branch: &[u8]) -> io::Result<()> {
    let text_in = fs::read(path)?;
    let mut out = Vec::new();
    let mut done = false;
    let write_place = |out: &mut Vec<u8>| {
        out.extend_from_slice(b"Worktree: ");
        out.extend_from_slice(worktree);
        out.extend_from_slice(b"\nBranch: ");
        out.extend_from_slice(branch);
        out.push(b'\n');
    };
    for line in text::lines(&text_in) {
        if line.starts_with(b"Worktree: ") || line.starts_with(b"Branch: ") {
            continue;
        }
        if line.starts_with(b"Fingerprint:") && !done {
            write_place(&mut out);
            done = true;
        }
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    if !done {
        write_place(&mut out);
    }
    let tmp = path.with_file_name(format!(
        "{}.loop-tmp",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    fs::write(&tmp, &out)?;
    fs::rename(&tmp, path)
}

fn described(existing: bool, path: &Path) -> String {
    if existing {
        format!("existing, verdict: {}", issue::verdict(path))
    } else {
        "created".to_string()
    }
}

fn contract_notes_ids(issue: &Issue) -> String {
    let path = issue.path("contract-audit.md");
    if !path.is_file() {
        return String::new();
    }
    let only_p3 = match status::contract_verdict(issue).as_str() {
        "accepted with notes" => true,
        "changes needed"
            if SessionState::new(issue).contract_audit_decision(issue) == "go to dev" =>
        {
            false
        }
        _ => return String::new(),
    };
    let mut ids = Vec::new();
    for heading in issue::headings(&path, "Findings") {
        let Some(space) = heading.iter().position(|b| *b == b' ') else {
            continue;
        };
        let id = &heading[..space];
        if id.is_empty() {
            continue;
        }
        let Some(p) = heading[space + 1..].strip_prefix(b"(P") else {
            continue;
        };
        let digits = p.iter().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 || p.get(digits) != Some(&b')') {
            continue;
        }
        if only_p3 && &p[..digits] != b"3" {
            continue;
        }
        match p.get(digits + 1) {
            None | Some(b' ') | Some(b':') => ids.push(id.to_vec()),
            _ => {}
        }
    }
    ids.iter()
        .map(|id| String::from_utf8_lossy(id).into_owned())
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn prepared_for(role: &str, prepared: &str) -> &'static str {
    let choices = status::preparation_choices(prepared);
    if choices.contains(&format!("{role} not needed")) {
        "not needed"
    } else if choices.contains(&format!("{role} done by hand")) {
        "done by hand"
    } else if choices.contains(&format!("{role} needed")) {
        "needed, not reviewed"
    } else {
        "not reviewed, not asked"
    }
}

struct Fields<'a> {
    issue: &'a Issue,
    round: &'a str,
    auditor: &'a str,
    loop_call: &'a [u8],
    blt: &'a [u8],
    handoff: &'a str,
    report: &'a str,
    decision: &'a str,
    previous: &'a str,
    worktree: &'a [u8],
    branch: &'a [u8],
    main: &'a [u8],
    main_branch: &'a [u8],
    config_shown: &'a [u8],
    root_q: &'a [u8],
}

fn render_fields<'a>(fields: &'a Fields<'a>) -> Vec<(&'a [u8], &'a [u8])> {
    vec![
        (b"ID".as_slice(), fields.issue.id.as_bytes()),
        (b"ROUND", fields.round.as_bytes()),
        (b"AUDITOR", fields.auditor.as_bytes()),
        (b"LOOP", fields.loop_call),
        (b"DOCS", fields.issue.docs.as_bytes()),
        (b"HANDOFF", fields.handoff.as_bytes()),
        (b"REPORT", fields.report.as_bytes()),
        (b"DECISION", fields.decision.as_bytes()),
        (b"PREVIOUS", fields.previous.as_bytes()),
        (b"DOCUMENT", b"none"),
        (b"BLT", fields.blt),
        (b"WORKTREE", fields.worktree),
        (b"BRANCH", fields.branch),
        (b"MAIN", fields.main),
        (b"MAIN_BRANCH", fields.main_branch),
        (b"KEY", fields.issue.key.as_bytes()),
        (b"ROOT", fields.root_q),
        (b"FILES", b""),
        (b"FINISH", b""),
        (b"CLOSE_COMMAND", b""),
        (b"CONFIG", fields.config_shown),
        (b"LOOP_FILE", b""),
    ]
}

fn header(out: &mut Vec<u8>, role: &str, issue: &Issue, round: &str, kind: &str) {
    out.extend_from_slice(format!("Role:  {role}\n").as_bytes());
    out.extend_from_slice(format!("Issue: {} ({})\n", issue.id, issue.status).as_bytes());
    if !round.is_empty() {
        out.extend_from_slice(format!("Round: {round}\n").as_bytes());
    }
    if !kind.is_empty() {
        out.extend_from_slice(format!("Round kind: {kind}\n").as_bytes());
    }
    out.extend_from_slice(b"Root:  ");
    out.extend_from_slice(&path_bytes(&issue.root));
    out.extend_from_slice(b" (paths below are relative to it)\n");
    out.extend_from_slice(
        &crate::write_dirs::resolve(&issue.root, None).header(role == "developer"),
    );
}

const FIRST_ROUND_KIND: &str = "first round (the first since the issue began or was reopened)";
const FULL_ROUND_KIND: &str = "full round (the last two decisions both have a P1 or P2 item)";
const LATER_ROUND_KIND: &str = "later round";

fn decision_has_blocking_item(issue: &Issue, round: i64) -> bool {
    let path = issue.path(&format!("review/{}/decision.md", status::round_name(round)));
    issue::priority_counts(&path, "Changes")
        .into_iter()
        .any(|(priority, count)| (priority == 1 || priority == 2) && count > 0)
}

fn round_kind(issue: &Issue) -> &'static str {
    if issue.rounds - issue.reopen_rounds == 1 {
        return FIRST_ROUND_KIND;
    }
    if issue.rounds > 2
        && decision_has_blocking_item(issue, issue.rounds - 1)
        && decision_has_blocking_item(issue, issue.rounds - 2)
    {
        return FULL_ROUND_KIND;
    }
    LATER_ROUND_KIND
}

fn claim_blt(issue: &Issue) -> Option<Vec<u8>> {
    let out = contract_role::blt(issue, &["claim", issue.id.as_str(), "--by", "dev"], true)?;
    let mut text = out.stdout;
    while text.last() == Some(&b'\n') {
        text.pop();
    }
    Some(text)
}

fn worktree_add(
    root: &Path,
    main: &Path,
    worktree: &Path,
    branch: &str,
    main_branch: &[u8],
) -> Option<(bool, Vec<u8>)> {
    let (reader, writer) = io::pipe().ok()?;
    let mut cmd = issue::command("git", root).ok()?;
    cmd.args([
        OsStr::new("-C"),
        os_from_bytes(&path_bytes(main)).as_os_str(),
        OsStr::new("worktree"),
        OsStr::new("add"),
        OsStr::new("-q"),
        OsStr::new("-b"),
        OsStr::new(branch),
        os_from_bytes(&path_bytes(worktree)).as_os_str(),
        os_from_bytes(main_branch).as_os_str(),
    ])
    .stdout(writer.try_clone().ok()?)
    .stderr(writer);
    let mut child = cmd.spawn().ok()?;
    drop(cmd);
    let mut out = Vec::new();
    let mut reader = reader;
    let _ = reader.read_to_end(&mut out);
    let status = child.wait().ok()?;
    Some((status.success(), out))
}

pub(crate) fn lineage(issue: &Issue) -> (Vec<String>, Option<String>, Option<String>) {
    let mut documents = Vec::new();
    for &(file, kind) in contract_role::DOCS {
        if issue.path(file).is_file() {
            documents.push(format!("{}/{file} ({kind})", issue.docs));
        }
    }
    let designer =
        issue::role_note("designer", &issue.notes).map(|note| format!("{} {note}", issue.id));
    let architect =
        issue::role_note("architect", &issue.notes).map(|note| format!("{} {note}", issue.id));
    (documents, designer, architect)
}

fn previous_decision(issue: &Issue) -> String {
    if issue.rounds > 1 {
        let prev = format!(
            "{}/review/{}/decision.md",
            issue.docs,
            status::round_name(issue.rounds - 1)
        );
        if issue.root.join(&prev).is_file() {
            return prev;
        }
    }
    "none".to_string()
}

pub(crate) fn dev(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    if args.len() != 1 {
        return refuse(b"usage: blt-loop dev ID", None);
    }
    let id = args[0].as_os_str();
    if !issue::valid_id(id) {
        return refuse(b"usage: blt-loop dev ID", Some(b"blt-loop dev ID"));
    }
    let code = code_at(&here);
    let (root, blt_dir) = match issue::locate(&here) {
        Ok(found) => found,
        Err(code) => return Ok(code),
    };
    let mut issue = match issue::load_at(id, root, blt_dir) {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    if let Some(code) = crate::write_dirs::refuse(&issue.root) {
        return Ok(code);
    }
    let loop_name = issue::loop_name(self_path);
    match issue.status.as_str() {
        "open" | "claimed" => {}
        "review" => {
            return refuse(
                format!(
                    "{} is in review: the code is frozen until the lead auditor returns it with blt rework.",
                    issue.id
                )
                .as_bytes(),
                Some(&status::next_step(&issue, &loop_name)),
            );
        }
        "proposed" => {
            return refuse(
                format!(
                    "{} is proposed: a person approves it first (blt approve {}).",
                    issue.id, issue.id
                )
                .as_bytes(),
                None,
            );
        }
        status => {
            return refuse(
                format!("{} is {status}: there is no work to do.", issue.id).as_bytes(),
                Some(&status::next_step(&issue, &loop_name)),
            );
        }
    }
    let holder = status::contract_holder(&issue);
    if !holder.is_empty()
        && !(holder == "contract-auditor"
            && status::contract_verdict(&issue) == "changes needed"
            && SessionState::new(&issue).contract_audit_decision(&issue) == "go to dev")
    {
        return refuse(
            format!(
                "{} is claimed by the {holder}: the developer starts after it ends.",
                issue.id
            )
            .as_bytes(),
            Some(&status::next_step(&issue, &loop_name)),
        );
    }
    let first = status::pending_first(&issue.notes);
    if !first.is_empty() {
        return refuse(
            format!(
                "{} waits for the {first}: its \"{first} first:\" note has no later ready note.",
                issue.id
            )
            .as_bytes(),
            Some(&status::next_step(&issue, &loop_name)),
        );
    }
    let project = config::read_project(&issue.root, issue.blt_dir.as_deref());
    if !project.problems.is_empty() {
        let mut msg = b"the blt-loop section of ".to_vec();
        msg.extend_from_slice(&project.shown);
        msg.extend_from_slice(b" is not valid:\n");
        msg.extend_from_slice(&project.problems);
        let mut next = b"a person runs ".to_vec();
        next.extend_from_slice(&loop_name);
        next.extend_from_slice(b" config, or corrects the section by hand");
        return refuse(&msg, Some(&next));
    }
    let place = match place_code(&issue, project.mode.as_deref(), &loop_name) {
        Ok(place) => place,
        Err(code) => return Ok(code),
    };
    let prepare_run = std::env::var("BLT_LOOP_PREPARE_RUN_ID")
        .ok()
        .filter(|run_id| !run_id.is_empty());
    let _prepare_guard = match &prepare_run {
        Some(run_id) => match crate::engine::hold_cruise_run(&issue.root, run_id)? {
            Some(guard) => Some(guard),
            None => return Ok(2),
        },
        None => None,
    };
    let mut claimed = Vec::new();
    if issue.status == "open" {
        let Some(taken) = claim_blt(&issue) else {
            return Ok(2);
        };
        claimed = taken;
        issue = match contract_role::reload(&issue, OsStr::new(&issue.id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
    } else if holder == "contract-auditor" {
        if contract_role::blt(&issue, &["unclaim", issue.id.as_str()], false).is_none() {
            return Ok(2);
        }
        let Some(taken) = claim_blt(&issue) else {
            return refuse(
                format!(
                    "blt could not claim {} for dev; the claim of contract-auditor is released.",
                    issue.id
                )
                .as_bytes(),
                Some(format!("a person checks {} with blt show {}", issue.id, issue.id).as_bytes()),
            );
        };
        claimed = taken;
        claimed.extend_from_slice(b" (taken over from contract-auditor)");
        issue = match contract_role::reload(&issue, OsStr::new(&issue.id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
    }
    let round = format!("{:02}", issue.rounds + 1);
    let dir = format!("{}/review/round-{round}", issue.docs);
    let handoff = format!("{dir}/handoff.md");
    let (mode, decision) = if last_event(&issue).starts_with("rework requested") {
        let path = format!(
            "{}/review/{}/decision.md",
            issue.docs,
            status::round_name(issue.rounds)
        );
        if issue.root.join(&path).is_file() {
            ("fixes", path)
        } else {
            let mut text = b"none (read the rework reason in ".to_vec();
            text.extend_from_slice(&issue::blt_command(&issue));
            text.extend_from_slice(format!(" show {})", issue.id).as_bytes());
            ("fixes", String::from_utf8_lossy(&text).into_owned())
        }
    } else {
        ("new", "none".to_string())
    };
    let started = match &code {
        Some((top, _)) => top.clone(),
        None => path_bytes(&here).into_owned(),
    };
    let (worktree, branch) = match &place {
        Place::Kept { worktree, branch } => (worktree.clone(), branch.clone()),
        Place::New {
            main,
            main_branch,
            worktree,
            branch,
        } => {
            let Some((ok, output)) = worktree_add(&issue.root, main, worktree, branch, main_branch)
            else {
                return Ok(2);
            };
            if !ok {
                let mut msg = b"git could not make the worktree ".to_vec();
                msg.extend_from_slice(&path_bytes(worktree));
                msg.extend_from_slice(format!(" of {}:", issue.id).as_bytes());
                msg.push(b'\n');
                let mut detail = output;
                while detail.last() == Some(&b'\n') {
                    detail.pop();
                }
                msg.extend_from_slice(&detail);
                let next = format!(
                    "a person fixes the cause, removes what git left, and runs {} dev {} again",
                    String::from_utf8_lossy(&loop_name),
                    issue.id
                );
                return refuse(&msg, Some(next.as_bytes()));
            }
            let worktree = absolute(worktree).unwrap_or_else(|| worktree.clone());
            (
                path_bytes(&worktree).into_owned(),
                branch.clone().into_bytes(),
            )
        }
        Place::Here => match &code {
            Some((top, branch)) => (top.clone(), branch.clone()),
            None => (path_bytes(&issue.root).into_owned(), Vec::new()),
        },
    };
    let handoff_path = issue.path(&format!("review/round-{round}/handoff.md"));
    let blt = issue::blt_command(&issue);
    let loop_call = text::render_loop_name(self_path, &loop_name, issue.blt_dir.as_deref());
    let worktree_q = quote(&worktree, false);
    let branch_q = quote(&branch, false);
    let (main_q, main_branch_q) = match &place {
        Place::New {
            main, main_branch, ..
        } => (quote(&path_bytes(main), false), quote(main_branch, false)),
        _ => (b"''".to_vec(), b"''".to_vec()),
    };
    let root_q = quote(&path_bytes(&issue.root), false);
    let spec = Fields {
        issue: &issue,
        round: &round,
        auditor: "",
        loop_call: &loop_call,
        blt: &blt,
        handoff: &handoff,
        report: "none",
        decision: &decision,
        previous: "none",
        worktree: &worktree_q,
        branch: &branch_q,
        main: &main_q,
        main_branch: &main_branch_q,
        config_shown: &project.shown,
        root_q: &root_q,
    };
    let fields = render_fields(&spec);
    let existed = create(&handoff_path, HANDOFF, &fields);
    if !(matches!(place, Place::Here) && code.is_none())
        && record_code(&handoff_path, &worktree, &branch).is_err()
    {
        return Ok(2);
    }
    let (documents, designer, architect) = lineage(&issue);
    let prepared = status::preparation_note(&issue.notes);
    let mut out = Vec::new();
    header(&mut out, "developer", &issue, &round, "");
    if !claimed.is_empty() {
        out.extend_from_slice(b"Claim: ");
        out.extend_from_slice(&claimed);
        out.push(b'\n');
    } else {
        let who = if issue.assignee.is_empty() {
            "(no name)"
        } else {
            issue.assignee.as_str()
        };
        out.extend_from_slice(format!("Claimed by: {who}\n").as_bytes());
    }
    match (&designer, &prepared) {
        (Some(note), _) => {
            out.extend_from_slice(format!("Designer: reviewed ({note})\n").as_bytes())
        }
        (None, Some(prepared)) => out.extend_from_slice(
            format!(
                "Designer: {} (supervisor {prepared})\n",
                prepared_for("designer", prepared)
            )
            .as_bytes(),
        ),
        _ => out.extend_from_slice(b"Designer: not reviewed\n"),
    }
    match (&architect, &prepared) {
        (Some(note), _) => {
            out.extend_from_slice(format!("Architect: reviewed ({note})\n").as_bytes())
        }
        (None, Some(prepared)) => out.extend_from_slice(
            format!(
                "Architect: {} (supervisor {prepared})\n",
                prepared_for("architect", prepared)
            )
            .as_bytes(),
        ),
        _ => out.extend_from_slice(b"Architect: not reviewed\n"),
    }
    if let Some(prepared) = &prepared {
        out.extend_from_slice(
            format!(
                "Contract audit decision: {} (supervisor {prepared})\n",
                status::prepared_audit(prepared)
            )
            .as_bytes(),
        );
    }
    let contract = issue.path("contract-audit.md");
    if contract.is_file() {
        out.extend_from_slice(
            format!(
                "Contract audit: {}\n",
                issue::summary(&contract, "Findings", "finding")
            )
            .as_bytes(),
        );
    }
    let notes = contract_notes_ids(&issue);
    if !notes.is_empty() {
        out.extend_from_slice(
            format!(
                "Contract notes: {notes} in {}/contract-audit.md\n",
                issue.docs
            )
            .as_bytes(),
        );
    }
    match &project.mode {
        Some(mode) => out.extend_from_slice(
            format!(
                "Loop mode: {mode} ({})\n",
                String::from_utf8_lossy(&project.shown)
            )
            .as_bytes(),
        ),
        None => out.extend_from_slice(
            format!(
                "Loop mode: not set in {}, so blt-loop works as in checkout; {} config sets it\n",
                String::from_utf8_lossy(&project.shown),
                String::from_utf8_lossy(&loop_name)
            )
            .as_bytes(),
        ),
    }
    match &place {
        Place::Kept { .. } => {
            out.extend_from_slice(b"Worktree: ");
            out.extend_from_slice(&worktree);
            out.extend_from_slice(b" (branch ");
            out.extend_from_slice(&branch);
            out.extend_from_slice(b"), recorded in the handoff");
            if started != worktree {
                out.extend_from_slice(b"; work there, not in ");
                out.extend_from_slice(&started);
                out.extend_from_slice(b" where blt-loop was started");
            }
            out.push(b'\n');
        }
        Place::New { main_branch, .. } => {
            out.extend_from_slice(b"Worktree: ");
            out.extend_from_slice(&worktree);
            out.extend_from_slice(b" (branch ");
            out.extend_from_slice(&branch);
            out.extend_from_slice(b"), made by blt-loop from ");
            out.extend_from_slice(main_branch);
            out.extend_from_slice(b", recorded in the handoff");
            if started != worktree {
                out.extend_from_slice(b"; work there, not in ");
                out.extend_from_slice(&started);
                out.extend_from_slice(b" where blt-loop was started");
            }
            out.push(b'\n');
        }
        Place::Here => {
            if code.is_some() {
                out.extend_from_slice(b"Worktree: ");
                out.extend_from_slice(&worktree);
                out.extend_from_slice(b" (branch ");
                out.extend_from_slice(&branch);
                out.extend_from_slice(b"), recorded in the handoff\n");
            } else {
                out.extend_from_slice(b"Worktree: none recorded: ");
                out.extend_from_slice(&path_bytes(&here));
                out.extend_from_slice(b" is not in a git repository\n");
            }
        }
    }
    if mode == "fixes" {
        out.extend_from_slice(
            format!("Mode:  fixes after {}\n", status::round_name(issue.rounds)).as_bytes(),
        );
        out.extend_from_slice(format!("Read:  {decision}\n").as_bytes());
        out.extend_from_slice(b"       ");
        out.extend_from_slice(&blt);
        out.extend_from_slice(format!(" show {} (the contract)\n", issue.id).as_bytes());
    } else {
        out.extend_from_slice(b"Mode:  new work\n");
        out.extend_from_slice(b"Read:  ");
        out.extend_from_slice(&blt);
        out.extend_from_slice(format!(" show {} (the contract)\n", issue.id).as_bytes());
    }
    for line in &documents {
        out.extend_from_slice(b"       ");
        out.extend_from_slice(line.as_bytes());
        out.push(b'\n');
    }
    let state = if existed { "existing" } else { "created" };
    out.extend_from_slice(format!("Write: {handoff} ({state})\n").as_bytes());
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    text::role_instructions(&mut stdout, &[COMMON, DEV], &fields)?;
    text::supervised_role_end(&mut stdout, &fields)?;
    Ok(0)
}

struct AuditReport<'a> {
    role: &'a str,
    auditor: &'a str,
    dir: &'a str,
    loop_name: &'a [u8],
    self_path: &'a Path,
    report_existing: bool,
    decision_existing: Option<bool>,
    gate: bool,
}

fn audit_report_body(issue: &Issue, round: &str, rep: &AuditReport<'_>) -> io::Result<u8> {
    let role = rep.role;
    let auditor = rep.auditor;
    let dir = rep.dir;
    let loop_name = rep.loop_name;
    let self_path = rep.self_path;
    let report_existing = rep.report_existing;
    let handoff = format!("{dir}/handoff.md");
    let report = format!("{dir}/audit-{auditor}.md");
    let decision = format!("{dir}/decision.md");
    let previous = previous_decision(issue);
    let (documents, _, _) = lineage(issue);
    let blt = issue::blt_command(issue);
    let loop_call = text::render_loop_name(self_path, loop_name, issue.blt_dir.as_deref());
    let shown = config::read_project(&issue.root, issue.blt_dir.as_deref()).shown;
    let root_q = quote(&path_bytes(&issue.root), false);
    let spec = Fields {
        issue,
        round,
        auditor,
        loop_call: &loop_call,
        blt: &blt,
        handoff: &handoff,
        report: &report,
        decision: &decision,
        previous: &previous,
        worktree: b"''",
        branch: b"''",
        main: b"''",
        main_branch: b"''",
        config_shown: &shown,
        root_q: &root_q,
    };
    let fields = render_fields(&spec);
    let mut out = Vec::new();
    header(&mut out, role, issue, round, round_kind(issue));
    if rep.gate {
        out.extend_from_slice(b"Continue: ");
        out.extend_from_slice(loop_name);
        out.extend_from_slice(format!(" audit {} --gate\n", issue.id).as_bytes());
    } else if auditor != "lead" {
        out.extend_from_slice(b"Continue: ");
        out.extend_from_slice(loop_name);
        out.extend_from_slice(format!(" audit {} --extra {auditor}\n", issue.id).as_bytes());
    }
    status::code_place(issue, &handoff, &mut out);
    out.extend_from_slice(b"Code:  ");
    out.extend_from_slice(&status::code_state(issue, &handoff));
    out.push(b'\n');
    if auditor == "lead" {
        let notes = contract_notes_ids(issue);
        if !notes.is_empty() {
            out.extend_from_slice(
                format!(
                    "Contract notes: {notes} in {}/contract-audit.md\n",
                    issue.docs
                )
                .as_bytes(),
            );
        }
    }
    out.extend_from_slice(b"Read:  ");
    out.extend_from_slice(&blt);
    out.extend_from_slice(format!(" show {} (the contract)\n", issue.id).as_bytes());
    for line in &documents {
        out.extend_from_slice(b"       ");
        out.extend_from_slice(line.as_bytes());
        out.push(b'\n');
    }
    out.extend_from_slice(format!("       {handoff}\n").as_bytes());
    if previous != "none" {
        out.extend_from_slice(format!("       {previous} (previous decision)\n").as_bytes());
    }
    if auditor == "lead" {
        let mut found = false;
        for (name, _) in status::audit_reports(&issue.root.join(dir)) {
            if name == "lead" {
                continue;
            }
            out.extend_from_slice(
                format!("       {dir}/audit-{name}.md (auditor report)\n").as_bytes(),
            );
            found = true;
        }
        if !found {
            out.extend_from_slice(b"       (no other auditor reports)\n");
        }
    }
    let report_path = issue.path(&format!("review/round-{round}/audit-{auditor}.md"));
    out.extend_from_slice(
        format!(
            "Write: {report} ({})\n",
            described(report_existing, &report_path)
        )
        .as_bytes(),
    );
    if rep.gate {
        let decision_path = issue.path(&format!("review/round-{round}/decision.md"));
        let decision_state = if decision_path.is_file() {
            described(true, &decision_path)
        } else {
            "only with \"changes needed\"".to_string()
        };
        out.extend_from_slice(format!("       {decision} ({decision_state})\n").as_bytes());
    } else if let Some(decision_existing) = rep.decision_existing {
        let decision_path = issue.path(&format!("review/round-{round}/decision.md"));
        out.extend_from_slice(
            format!(
                "       {decision} ({})\n",
                described(decision_existing, &decision_path)
            )
            .as_bytes(),
        );
    }
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out)?;
    if auditor == "lead" {
        text::role_instructions(&mut stdout, &[COMMON, AUDITING, LEAD], &fields)?;
    } else if rep.gate {
        text::role_instructions(&mut stdout, &[COMMON, AUDITING, GATE], &fields)?;
    } else {
        text::role_instructions(&mut stdout, &[COMMON, AUDITING, AUDITOR], &fields)?;
    }
    text::supervised_role_end(&mut stdout, &fields)?;
    Ok(0)
}

fn role_lead(issue: &Issue, loop_name: &[u8], self_path: &Path) -> io::Result<u8> {
    if let Some(code) = crate::write_dirs::refuse(&issue.root) {
        return Ok(code);
    }
    if issue.status != "review" {
        let message = match issue.status.as_str() {
            "open" => format!(
                "{} is open: start the developer handoff before audit.",
                issue.id
            ),
            "claimed" => format!(
                "{} is claimed: complete the developer handoff before audit.",
                issue.id
            ),
            status => format!(
                "{} is {status}: the lead can audit only an issue in review.",
                issue.id
            ),
        };
        return refuse(
            message.as_bytes(),
            Some(&status::next_step(issue, loop_name)),
        );
    }
    if let Some(rel) = status::gate_accepted(issue, issue.rounds) {
        let (message, next) = status::gate_accepted_refusal(issue, &rel, loop_name);
        return refuse(&message, Some(&next));
    }
    let round = format!("{:02}", issue.rounds);
    let dir = format!("{}/review/round-{round}", issue.docs);
    let loop_call = text::render_loop_name(self_path, loop_name, issue.blt_dir.as_deref());
    let blt = issue::blt_command(issue);
    let shown = config::read_project(&issue.root, issue.blt_dir.as_deref()).shown;
    let root_q = quote(&path_bytes(&issue.root), false);
    let previous = previous_decision(issue);
    let handoff = format!("{dir}/handoff.md");
    let report = format!("{dir}/audit-lead.md");
    let decision = format!("{dir}/decision.md");
    let spec = Fields {
        issue,
        round: &round,
        auditor: "lead",
        loop_call: &loop_call,
        blt: &blt,
        handoff: &handoff,
        report: &report,
        decision: &decision,
        previous: &previous,
        worktree: b"''",
        branch: b"''",
        main: b"''",
        main_branch: b"''",
        config_shown: &shown,
        root_q: &root_q,
    };
    let fields = render_fields(&spec);
    let report_existing = create(
        &issue.root.join(format!("{dir}/audit-lead.md")),
        REPORT,
        &fields,
    );
    let decision_existing = create(
        &issue.root.join(format!("{dir}/decision.md")),
        DECISION,
        &fields,
    );
    audit_report_body(
        issue,
        &round,
        &AuditReport {
            role: "lead auditor",
            auditor: "lead",
            dir: &dir,
            loop_name,
            self_path,
            report_existing,
            decision_existing: Some(decision_existing),
            gate: false,
        },
    )
}

fn role_gate(issue: &Issue, loop_name: &[u8], self_path: &Path) -> io::Result<u8> {
    if let Some(code) = crate::write_dirs::refuse(&issue.root) {
        return Ok(code);
    }
    if issue.status != "review" {
        let message = match issue.status.as_str() {
            "open" => format!(
                "{} is open: start the developer handoff before audit.",
                issue.id
            ),
            "claimed" => format!(
                "{} is claimed: complete the developer handoff before audit.",
                issue.id
            ),
            status => format!(
                "{} is {status}: the gate auditor can audit only an issue in review.",
                issue.id
            ),
        };
        return refuse(
            message.as_bytes(),
            Some(&status::next_step(issue, loop_name)),
        );
    }
    let round = format!("{:02}", issue.rounds);
    let dir = format!("{}/review/round-{round}", issue.docs);
    if let Some((name, _)) = status::audit_reports(&issue.path(&format!("review/round-{round}")))
        .into_iter()
        .find(|(name, _)| name != "gate")
    {
        let rel = format!("{dir}/audit-{name}.md");
        return refuse(
            format!(
                "round {round} already has the audit report {rel}; the gate audit is the first audit of a round."
            )
            .as_bytes(),
            Some(&status::next_step(issue, loop_name)),
        );
    }
    let loop_call = text::render_loop_name(self_path, loop_name, issue.blt_dir.as_deref());
    let blt = issue::blt_command(issue);
    let shown = config::read_project(&issue.root, issue.blt_dir.as_deref()).shown;
    let root_q = quote(&path_bytes(&issue.root), false);
    let previous = previous_decision(issue);
    let handoff = format!("{dir}/handoff.md");
    let report = format!("{dir}/audit-gate.md");
    let decision = format!("{dir}/decision.md");
    let spec = Fields {
        issue,
        round: &round,
        auditor: "gate",
        loop_call: &loop_call,
        blt: &blt,
        handoff: &handoff,
        report: &report,
        decision: &decision,
        previous: &previous,
        worktree: b"''",
        branch: b"''",
        main: b"''",
        main_branch: b"''",
        config_shown: &shown,
        root_q: &root_q,
    };
    let fields = render_fields(&spec);
    let report_existing = create(
        &issue.root.join(format!("{dir}/audit-gate.md")),
        REPORT,
        &fields,
    );
    audit_report_body(
        issue,
        &round,
        &AuditReport {
            role: "gate auditor",
            auditor: "gate",
            dir: &dir,
            loop_name,
            self_path,
            report_existing,
            decision_existing: None,
            gate: true,
        },
    )
}

fn role_extra(
    issue: &Issue,
    number: Option<&[u8]>,
    loop_name: &[u8],
    self_path: &Path,
) -> io::Result<u8> {
    if let Some(code) = crate::write_dirs::refuse(&issue.root) {
        return Ok(code);
    }
    if issue.status != "review" {
        return refuse(
            format!(
                "{} is {}: there is nothing to audit (an issue is audited while it is in review).",
                issue.id, issue.status
            )
            .as_bytes(),
            Some(&status::next_step(issue, loop_name)),
        );
    }
    if let Some(rel) = status::gate_accepted(issue, issue.rounds) {
        let (message, next) = status::gate_accepted_refusal(issue, &rel, loop_name);
        return refuse(&message, Some(&next));
    }
    let round = format!("{:02}", issue.rounds);
    let dir = format!("{}/review/round-{round}", issue.docs);
    let (number, allocated) = match number {
        Some(number) => {
            let path = issue.root.join(format!(
                "{dir}/audit-{}.md",
                String::from_utf8_lossy(number)
            ));
            if !path.is_file() {
                let mut msg = format!("round {round} has no report of auditor ").into_bytes();
                msg.extend_from_slice(number);
                msg.extend_from_slice(b".\nStart a new auditor with: ");
                msg.extend_from_slice(loop_name);
                msg.extend_from_slice(format!(" audit {} --extra", issue.id).as_bytes());
                return refuse(&msg, None);
            }
            (String::from_utf8_lossy(number).into_owned(), false)
        }
        None => match allocate(&issue.root, &dir) {
            Ok(number) => (number, true),
            Err(code) => return Ok(code),
        },
    };
    if allocated {
        let loop_call = text::render_loop_name(self_path, loop_name, issue.blt_dir.as_deref());
        let blt = issue::blt_command(issue);
        let shown = config::read_project(&issue.root, issue.blt_dir.as_deref()).shown;
        let root_q = quote(&path_bytes(&issue.root), false);
        let previous = previous_decision(issue);
        let handoff = format!("{dir}/handoff.md");
        let report = format!("{dir}/audit-{number}.md");
        let decision = format!("{dir}/decision.md");
        let spec = Fields {
            issue,
            round: &round,
            auditor: &number,
            loop_call: &loop_call,
            blt: &blt,
            handoff: &handoff,
            report: &report,
            decision: &decision,
            previous: &previous,
            worktree: b"''",
            branch: b"''",
            main: b"''",
            main_branch: b"''",
            config_shown: &shown,
            root_q: &root_q,
        };
        let fields = render_fields(&spec);
        if let Ok(mut file) =
            fs::File::create(issue.path(&format!("review/round-{round}/audit-{number}.md")))
        {
            let _ = text::write_rendered(&mut file, REPORT, &fields);
        }
    }
    audit_report_body(
        issue,
        &round,
        &AuditReport {
            role: &format!("auditor {number}"),
            auditor: &number,
            dir: &dir,
            loop_name,
            self_path,
            report_existing: !allocated,
            decision_existing: None,
            gate: false,
        },
    )
}

fn allocate(root: &Path, dir: &str) -> Result<String, u8> {
    if fs::create_dir_all(root.join(dir)).is_err() {
        return Err(2);
    }
    let mut n = 2u32;
    loop {
        let rel = format!("{dir}/audit-{n}.md");
        let path = root.join(&rel);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => return Ok(n.to_string()),
            Err(_) if path.exists() => n += 1,
            Err(_) => {
                return Err(deny(format!("cannot create {rel}").as_bytes(), None));
            }
        }
    }
}

pub(crate) fn audit(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let here = match issue::working_dir_and_tools() {
        Ok(here) => here,
        Err(code) => return Ok(code),
    };
    if args.is_empty() {
        return refuse(AUDIT_USAGE, None);
    }
    if !issue::id_not_option(args[0].as_os_str()) {
        return refuse(AUDIT_USAGE, Some(b"blt-loop audit ID"));
    }
    if args
        .iter()
        .any(|arg| arg.as_encoded_bytes().starts_with(b"-"))
    {
        enum Mode {
            Lead,
            Gate,
            Allocate,
            Explicit,
        }
        let (mode, number) = match args.len() {
            1 => (Mode::Lead, None),
            2 if args[1].as_encoded_bytes() == b"--gate" => (Mode::Gate, None),
            2 if args[1].as_encoded_bytes() == b"--extra" => (Mode::Allocate, None),
            3 if args[1].as_encoded_bytes() == b"--extra" => {
                (Mode::Explicit, Some(args[2].as_encoded_bytes()))
            }
            _ => return refuse_usage(),
        };
        if let Some(number) = number
            && (number.is_empty()
                || number.starts_with(b"0")
                || number == b"1"
                || !number.iter().all(|b| b.is_ascii_digit()))
        {
            return refuse_usage();
        }
        let issue = match issue::load(args[0].as_os_str(), &here) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
        let loop_name = issue::loop_name(self_path);
        return match mode {
            Mode::Lead => role_lead(&issue, &loop_name, self_path),
            Mode::Gate => role_gate(&issue, &loop_name, self_path),
            Mode::Allocate => role_extra(&issue, None, &loop_name, self_path),
            Mode::Explicit => role_extra(&issue, number, &loop_name, self_path),
        };
    }
    if args.len() != 1 {
        let (root, blt_dir) = match issue::locate(&here) {
            Ok(found) => found,
            Err(code) => return Ok(code),
        };
        let loop_name = issue::loop_name(self_path);
        return archive::audit(args, &root, blt_dir.as_deref(), &loop_name, self_path);
    }
    let id = args[0].as_os_str();
    let first = match issue::load(id, &here) {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    let loop_name = issue::loop_name(self_path);
    if contract_role::routes_to_contract_audit(&first) {
        return contract_role::run_loaded(
            Role::Audit,
            contract_role::reload(&first, id),
            &loop_name,
            self_path,
        );
    }
    if first.status == "closed" {
        return archive::audit(
            args,
            &first.root,
            first.blt_dir.as_deref(),
            &loop_name,
            self_path,
        );
    }
    let issue = match contract_role::reload(&first, id) {
        Ok(issue) => issue,
        Err(code) => return Ok(code),
    };
    role_lead(&issue, &loop_name, self_path)
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn slug_folds_latin_letters_with_marks() {
        assert_eq!(
            slug("kolumna heksów w rozwiniętym wierszu"),
            "kolumna-heksow-w-rozwinietym-wierszu"
        );
        for (small, capital, base) in [
            ('ą', 'Ą', "a"),
            ('ć', 'Ć', "c"),
            ('ę', 'Ę', "e"),
            ('ł', 'Ł', "l"),
            ('ń', 'Ń', "n"),
            ('ó', 'Ó', "o"),
            ('ś', 'Ś', "s"),
            ('ź', 'Ź', "z"),
            ('ż', 'Ż', "z"),
        ] {
            assert_eq!(slug(&small.to_string()), base, "{small}");
            assert_eq!(slug(&capital.to_string()), base, "{capital}");
        }
        assert_eq!(
            slug("Große Straße für Mädchen"),
            "grosse-strasse-fur-madchen"
        );
        assert_eq!(
            slug("Élève à l'école, leçon déjà rêvée"),
            "eleve-a-l-ecole-lecon-deja-revee"
        );
        assert_eq!(slug("Le cœur d'œuvre"), "le-coeur-d-oeuvre");
        assert_eq!(slug("e\u{301}"), "e");
    }

    #[test]
    fn slug_keeps_non_latin_letters_as_before() {
        assert_eq!(slug("Привет, мир"), "");
        assert_eq!(slug("日本語のタイトル"), "");
        assert_eq!(slug("Привет 123"), "123");
    }
}
