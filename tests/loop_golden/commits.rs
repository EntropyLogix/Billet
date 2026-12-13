use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;

#[derive(Default)]
pub struct CommitNames {
    by_id: BTreeMap<String, String>,
    by_name: BTreeMap<String, String>,
}

pub fn full_id(id: &str) -> bool {
    (id.len() == 40 || id.len() == 64)
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

impl CommitNames {
    pub fn pin(&mut self, id: &str, name: &str) -> Result<(), String> {
        if !full_id(id) {
            return Err(format!("pin {name}: bad commit id {id:?}"));
        }
        match self.by_name.get(name) {
            Some(other) if other != id => {
                return Err(format!("pin {name}: name already names {other}"));
            }
            Some(_) => return Ok(()),
            None => {}
        }
        self.by_name.insert(name.to_string(), id.to_string());
        self.by_id
            .entry(id.to_string())
            .or_insert_with(|| name.to_string());
        Ok(())
    }

    pub fn token(&self, short_or_full: &str) -> Result<String, String> {
        let found: Vec<&String> = self
            .by_id
            .keys()
            .filter(|id| id.starts_with(short_or_full))
            .collect();
        match found.len() {
            0 => Err(format!("no name for commit {short_or_full}")),
            1 => Ok(self.by_id[found[0]].clone()),
            _ => Err(format!("ambiguous commit {short_or_full}")),
        }
    }

    pub fn contains(&self, id: &str) -> bool {
        self.by_id.contains_key(id)
    }

    pub fn by_name(&self, name: &str) -> Option<&str> {
        self.by_name.get(name).map(String::as_str)
    }

    fn name(&mut self, id: &str, name: &str, call: usize) -> Result<(), String> {
        if self.contains(id) {
            return Ok(());
        }
        match self.by_name.get(name) {
            None => {}
            Some(other) if other == id => return Ok(()),
            Some(_) => {
                let retry = format!("call{call}:{name}");
                match self.by_name.get(&retry) {
                    None => return self.name(id, &retry, call),
                    Some(other) if other == id => return Ok(()),
                    Some(_) => return Err(format!("commit name {name:?} and {retry:?} are taken")),
                }
            }
        }
        self.by_name.insert(name.to_string(), id.to_string());
        self.by_id.insert(id.to_string(), name.to_string());
        Ok(())
    }
}

fn ref_rank(name: &str) -> u8 {
    if name.starts_with("refs/heads/") {
        0
    } else if name.starts_with("refs/remotes/") {
        1
    } else if name.starts_with("refs/tags/") {
        2
    } else {
        3
    }
}

fn parse_refs(text: &str) -> Vec<(String, String)> {
    let mut raw = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 5 {
            continue;
        }
        let (name, id, kind, peeled, peeled_kind) =
            (fields[0], fields[1], fields[2], fields[3], fields[4]);
        let id = if peeled_kind == "commit" {
            peeled
        } else if kind == "commit" {
            id
        } else {
            continue;
        };
        raw.push((ref_rank(name), name.to_string(), id.to_string()));
    }
    raw.sort();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (_, name, id) in raw {
        let short = name
            .strip_prefix("refs/heads/")
            .or_else(|| name.strip_prefix("refs/remotes/"))
            .or_else(|| name.strip_prefix("refs/tags/"))
            .unwrap_or(&name)
            .to_string();
        if seen.insert((short.clone(), id.clone())) {
            out.push((short, id));
        }
    }
    out
}

pub fn scan_git(
    dir: &Path,
    alias: Option<&str>,
    names: &mut CommitNames,
    call: usize,
    run: &mut dyn FnMut(&[&str]) -> Result<String, String>,
) -> Result<(), String> {
    run(&["rev-parse", "--git-dir"]).map_err(|_| {
        format!(
            "repo {}: not a git repository",
            alias
                .map(str::to_string)
                .unwrap_or_else(|| dir.display().to_string())
        )
    })?;
    let text = run(&[
        "for-each-ref",
        "--format=%(refname)%09%(objectname)%09%(objecttype)%09%(*objectname)%09%(*objecttype)",
        "refs/heads",
        "refs/remotes",
        "refs/tags",
    ])?;
    let mut refs = parse_refs(&text);
    if run(&["symbolic-ref", "-q", "HEAD"]).is_err()
        && let Ok(head) = run(&["rev-parse", "HEAD"])
    {
        let head = head.trim().to_string();
        if full_id(&head) && !refs.contains(&("HEAD".into(), head.clone())) {
            refs.push(("HEAD".into(), head));
        }
    }
    let qualify = |name: &str| match alias {
        Some(alias) => format!("{alias}/{name}"),
        None => name.to_string(),
    };
    let mut queue: VecDeque<(String, usize, String)> = VecDeque::new();
    for (name, id) in refs {
        let name = qualify(&name);
        names.name(&id, &name, call)?;
        queue.push_back((names.by_id[&id].clone(), 0, id));
    }
    let mut parents: HashMap<String, Vec<String>> = HashMap::new();
    let roots: Vec<String> = queue.iter().map(|(_, _, id)| id.clone()).collect();
    if !roots.is_empty() {
        let mut args = vec!["rev-list", "--parents"];
        args.extend(roots.iter().map(String::as_str));
        for line in run(&args)?.lines() {
            let mut ids = line.split(' ');
            if let Some(id) = ids.next() {
                parents.insert(id.to_string(), ids.map(str::to_string).collect());
            }
        }
    }
    let mut seen = HashSet::new();
    while let Some((base, depth, id)) = queue.pop_front() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let Some(list) = parents.get(&id) else {
            continue;
        };
        for (i, parent) in list.iter().enumerate() {
            let (anchor, offset) = if i == 0 {
                (base.clone(), depth + 1)
            } else {
                let here = if depth == 0 {
                    base.clone()
                } else {
                    format!("{base}~{depth}")
                };
                (format!("{here}^{}", i + 1), 0)
            };
            let candidate = if offset == 0 {
                anchor.clone()
            } else {
                format!("{anchor}~{offset}")
            };
            names.name(parent, &candidate, call)?;
            if names.by_id[parent] == candidate {
                queue.push_back((anchor, offset, parent.clone()));
            } else {
                queue.push_back((names.by_id[parent].clone(), 0, parent.clone()));
            }
        }
    }
    Ok(())
}
