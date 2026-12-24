pub(crate) mod process;
mod worker;

use crate::issue::{self, Issue, value};
use crate::session_state::{self, SessionState, StartBlock, record_session, set_value};
use crate::{close, config, contract_role, os_from_bytes, path_bytes, review_role, status, text};
use std::collections::BTreeSet;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub(crate) struct Run<'a> {
    pub issue: Issue,
    state: std::cell::OnceCell<SessionState>,
    pub loop_name: Vec<u8>,
    pub self_path: &'a Path,
}

impl<'a> Run<'a> {
    pub(crate) fn load(id: &OsStr, here: &Path, self_path: &'a Path) -> Result<Run<'a>, u8> {
        let issue = issue::load(id, here)?;
        Ok(Run {
            issue,
            state: std::cell::OnceCell::new(),
            loop_name: issue::loop_name(self_path),
            self_path,
        })
    }

    pub(crate) fn from_issue(issue: Issue, self_path: &'a Path) -> Run<'a> {
        Run {
            issue,
            state: std::cell::OnceCell::new(),
            loop_name: issue::loop_name(self_path),
            self_path,
        }
    }

    pub(crate) fn state(&self) -> &SessionState {
        self.state.get_or_init(|| SessionState::new(&self.issue))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Setting {
    pub agent: String,
    pub model: String,
    pub effort: String,
    pub peak: Option<crate::peak::Peak>,
}

struct EngineMeta {
    entry: usize,
    notes_before: usize,
}

struct RoleCall {
    key: String,
    round: String,
    number: String,
    call: String,
    report: Option<String>,
    setting: Setting,
    meta: Option<EngineMeta>,
}

pub(crate) struct Roles {
    pub table: Vec<u8>,
    pub sources: config::RoleSources,
    pub chosen: String,
    pub why: String,
    pub profile_local: bool,
    pub file: Vec<u8>,
    pub rounds: Option<String>,
    pub parallel: Option<String>,
    pub sessions: Option<String>,
}

pub(crate) enum Form {
    Work,
    One,
    Cruise,
}

static START_REASON: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn note_start_reason(text: &str) {
    if let Ok(mut reason) = START_REASON.lock()
        && reason.is_none()
    {
        *reason = Some(text.to_string());
    }
}

pub(crate) fn take_start_reason() -> Option<String> {
    START_REASON
        .lock()
        .ok()
        .and_then(|mut reason| reason.take())
}

fn deny(message: &[u8], lines: &[Vec<u8>]) -> u8 {
    note_start_reason(String::from_utf8_lossy(message).trim_end());
    close::refuse_lines(message, lines)
}

fn refuse_next(run: &Run, message: &[u8]) -> u8 {
    let step = status::next_step(&run.issue, &run.loop_name);
    if step == b"none" {
        deny(message, &[])
    } else {
        deny(message, &[[b"Next: ".as_slice(), &step].concat()])
    }
}

pub(crate) fn wait_or_stop(run: &Run) -> Vec<u8> {
    let mut line = b"Next: wait for it with ".to_vec();
    line.extend_from_slice(&run.loop_name);
    line.extend_from_slice(b" session wait ");
    line.extend_from_slice(run.issue.id.as_bytes());
    line.extend_from_slice(b", or stop it with ");
    line.extend_from_slice(&run.loop_name);
    line.extend_from_slice(b" session stop ");
    line.extend_from_slice(run.issue.id.as_bytes());
    line
}

fn need_run(run: &Run) -> Result<(), u8> {
    if run.state().run_state() != "running" {
        let mut next = b"Next: the person runs ".to_vec();
        next.extend_from_slice(&run.loop_name);
        next.extend_from_slice(b" work ");
        next.extend_from_slice(run.issue.id.as_bytes());
        return Err(deny(
            format!("{} has no running supervisor run.", run.issue.id).as_bytes(),
            &[next],
        ));
    }
    if run.state().run_kind() == "one" {
        return Err(deny(
            format!(
                "{} has a run of one role, not a supervisor run; session start starts no role in it.",
                run.issue.id
            )
            .as_bytes(),
            &[wait_or_stop(run)],
        ));
    }
    if run.state().run_value("engine").as_deref() == Some("1") {
        let mut next = b"Next: ".to_vec();
        next.extend_from_slice(&run.loop_name);
        next.extend_from_slice(b" session wait ");
        next.extend_from_slice(run.issue.id.as_bytes());
        return Err(deny(
            format!(
                "{} is held by a running run; the run starts its roles.",
                run.issue.id
            )
            .as_bytes(),
            &[next],
        ));
    }
    Ok(())
}

pub(crate) fn own_agent() -> String {
    if env::var_os("DEVIN_TRACEPARENT").is_some_and(|v| !v.is_empty())
        || env::var_os("AI_AGENT").is_some_and(|v| v.as_encoded_bytes().starts_with(b"devin"))
    {
        "devin".to_string()
    } else if env::var_os("AI_AGENT").as_deref() == Some(OsStr::new("pi")) {
        "pi".to_string()
    } else if env::var_os("CLAUDECODE").as_deref() == Some(OsStr::new("1")) {
        "claude".to_string()
    } else if env::var_os("CODEX_THREAD_ID").is_some_and(|v| !v.is_empty()) {
        "codex".to_string()
    } else if env::var_os("ANTIGRAVITY_AGENT").as_deref() == Some(OsStr::new("1")) {
        "agy".to_string()
    } else if env::var_os("OPENCODE_SESSION_ID").is_some_and(|v| !v.is_empty())
        || env::var_os("OPENCODE").as_deref() == Some(OsStr::new("1"))
    {
        "opencode".to_string()
    } else if env::var_os("PI_CODING_AGENT").as_deref() == Some(OsStr::new("true")) {
        "pi".to_string()
    } else {
        String::new()
    }
}

pub(crate) fn default_in_supervisor(sup: &crate::json::J, agent: &str) -> Option<(String, String)> {
    let d = sup.get("default")?;
    if let Some(name) = d.str() {
        return Some((name.to_string(), "default".to_string()));
    }
    if !agent.is_empty()
        && let Some(name) = d.get(agent).and_then(crate::json::J::str)
    {
        return Some((name.to_string(), format!("default for {agent}")));
    }
    if let Some(name) = d.get("*").and_then(crate::json::J::str) {
        return Some((name.to_string(), "default for *".to_string()));
    }
    None
}

pub(crate) const ROLE_ORDER: [&str; 7] = [
    "designer",
    "architect",
    "dev",
    "gate",
    "audit",
    "lead",
    "closer",
];

pub(crate) fn role_rank(role: &str) -> usize {
    ROLE_ORDER
        .iter()
        .position(|item| *item == role)
        .unwrap_or(ROLE_ORDER.len())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Choice {
    pub profile: Option<String>,
    pub roles: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RoleOption {
    pub role: String,
    pub names: Vec<String>,
}

fn quoted(text: &str) -> String {
    crate::json::J::Str(text.to_string()).tojson()
}

pub(crate) fn parse_role_option(text: &str, seen: &[RoleOption]) -> Result<RoleOption, String> {
    let Some((role, value)) = text.split_once('=') else {
        return Err(format!("--role: no \"=\" in {}", quoted(text)));
    };
    if !ROLE_ORDER.contains(&role) {
        return Err(format!(
            "--role: unknown role {}; use designer, architect, dev, gate, audit, lead or closer",
            quoted(role)
        ));
    }
    if seen.iter().any(|item| item.role == role) {
        return Err(format!("--role: role {role} is given two times"));
    }
    let names: Vec<String> = value.split(',').map(str::to_string).collect();
    if names.iter().any(|name| name.is_empty()) {
        return Err(format!("--role: empty agent name for {role}"));
    }
    if names.iter().any(|name| name == "none")
        && !(role == "gate" && names.len() == 1 && names[0] == "none")
    {
        return Err("--role: none works only as gate=none".to_string());
    }
    for (index, name) in names.iter().enumerate() {
        if names[..index].contains(name) {
            return Err(format!(
                "--role: agent name {} is given two times in {role}",
                quoted(name)
            ));
        }
    }
    Ok(RoleOption {
        role: role.to_string(),
        names,
    })
}

pub(crate) fn sorted_options(options: &[RoleOption]) -> Vec<RoleOption> {
    let mut out = options.to_vec();
    out.sort_by_key(|item| role_rank(&item.role));
    out
}

pub(crate) fn roles_line(options: &[RoleOption]) -> String {
    sorted_options(options)
        .iter()
        .map(|item| format!("{}={}", item.role, item.names.join(",")))
        .collect::<Vec<_>>()
        .join("; ")
}

pub(crate) fn append_choice(table: &[u8], choice: &Choice) -> Vec<u8> {
    let mut out = table.to_vec();
    if !out.is_empty() && out.last() != Some(&b'\n') {
        out.push(b'\n');
    }
    if let Some(profile) = &choice.profile {
        out.extend_from_slice(b"# choice profile ");
        out.extend_from_slice(session_state::encode_profile_name(profile).as_bytes());
        out.push(b'\n');
    }
    for role in ROLE_ORDER {
        if let Some((_, names)) = choice.roles.iter().find(|(item, _)| item == role) {
            out.extend_from_slice(b"# choice role ");
            out.extend_from_slice(role.as_bytes());
            out.push(b' ');
            out.extend_from_slice(names.join(",").as_bytes());
            out.push(b'\n');
        }
    }
    out
}

pub(crate) fn choice_from_bytes(bytes: &[u8]) -> Choice {
    let mut choice = Choice::default();
    for line in text::lines(session_state::role_table_part(bytes)) {
        if let Some(rest) = line.strip_prefix(b"# choice profile ") {
            choice.profile = Some(session_state::decode_profile_name(
                &String::from_utf8_lossy(rest),
            ));
        } else if let Some(rest) = line.strip_prefix(b"# choice role ") {
            let text = String::from_utf8_lossy(rest).into_owned();
            if let Some((role, names)) = text.split_once(' ') {
                let names: Vec<String> = names.split(',').map(str::to_string).collect();
                if let Some(entry) = choice.roles.iter_mut().find(|(item, _)| item == role) {
                    entry.1 = names;
                } else {
                    choice.roles.push((role.to_string(), names));
                }
            }
        }
    }
    choice.roles.sort_by_key(|(role, _)| role_rank(role));
    choice
}

pub(crate) fn choice_suffix(choice: &Choice) -> String {
    let mut parts = Vec::new();
    if let Some(profile) = &choice.profile {
        parts.push(format!("profile {profile}"));
    }
    for role in ROLE_ORDER {
        if let Some((_, names)) = choice.roles.iter().find(|(item, _)| item == role) {
            parts.push(format!("{role}={}", names.join(",")));
        }
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("; {}", parts.join("; "))
    }
}

pub(crate) fn apply_options_to_choice(
    mut choice: Choice,
    options: &[RoleOption],
    reset_roles: bool,
) -> Choice {
    if reset_roles {
        choice.roles.clear();
    }
    for option in options {
        if let Some(entry) = choice
            .roles
            .iter_mut()
            .find(|(role, _)| role == &option.role)
        {
            entry.1 = option.names.clone();
        } else {
            choice
                .roles
                .push((option.role.clone(), option.names.clone()));
        }
    }
    choice.roles.sort_by_key(|(role, _)| role_rank(role));
    choice
}

fn named_entry<'a>(
    named: &'a [(String, crate::json::J, bool)],
    name: &str,
) -> Option<(&'a crate::json::J, bool)> {
    named
        .iter()
        .find(|(known, _, _)| known == name)
        .map(|(_, entry, is_local)| (entry, *is_local))
}

pub(crate) struct ProfileParts {
    pub table: String,
    pub sources: config::RoleSources,
    pub rounds: Option<String>,
    pub sessions: Option<String>,
}

pub(crate) fn profile_parts_in(
    files: &config::LoopFiles,
    name: &str,
) -> Option<(ProfileParts, bool)> {
    let (item, is_local) = files.find_profile(name)?;
    let named = files.merged_agents_with_source();
    let (table, sources, _) = config::profile_table_with(&named, item, is_local);
    let rounds = item
        .get("rounds")
        .and_then(crate::json::J::num)
        .map(|n| format!("{}", n.floor()));
    let sessions = item.get("sessions").map(crate::json::J::tojson);
    Some((
        ProfileParts {
            table,
            sources,
            rounds,
            sessions,
        },
        is_local,
    ))
}

pub(crate) fn table_agents(table: &str) -> BTreeSet<String> {
    let mut agents = BTreeSet::new();
    for line in String::from_utf8_lossy(session_state::role_table_part(table.as_bytes())).lines() {
        if line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let _ = fields.next();
        if let Some(agent) = fields.next()
            && !agent.is_empty()
        {
            agents.insert(agent.to_string());
        }
    }
    agents
}

fn role_key_for_option(role: &str) -> String {
    if role == "audit" {
        "audit-2".to_string()
    } else {
        role.to_string()
    }
}

pub(crate) fn table_map(table: &str) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut map: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    let table = String::from_utf8_lossy(session_state::role_table_part(table.as_bytes()));
    for line in table.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let key = line.split('\t').next().unwrap_or_default().to_string();
        map.entry(key).or_default().push(line.to_string());
    }
    map
}

pub(crate) fn valid_role_table(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(session_state::role_table_part(bytes)) else {
        return false;
    };
    let mut found = BTreeSet::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 4 {
            return false;
        }
        let key = fields[0];
        let known = matches!(
            key,
            "designer" | "architect" | "dev" | "gate" | "lead" | "closer"
        ) || key
            .strip_prefix("audit-")
            .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()));
        if !known || fields[1].is_empty() {
            return false;
        }
        found.insert(key);
    }
    ["designer", "architect", "dev", "lead", "closer"]
        .iter()
        .all(|role| found.contains(role))
}

fn role_key_order(key: &str) -> (u32, u32) {
    match key {
        "designer" => (0, 0),
        "architect" => (1, 0),
        "dev" => (2, 0),
        "gate" => (3, 0),
        "lead" => (4, 0),
        "closer" => (6, 0),
        other => {
            if let Some(rest) = other.strip_prefix("audit-")
                && let Ok(n) = rest.parse::<u32>()
            {
                return (5, n);
            }
            (7, 0)
        }
    }
}

pub(crate) fn build_table(map: &std::collections::BTreeMap<String, Vec<String>>) -> String {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_by_key(|key| role_key_order(key));
    let mut out = String::new();
    for key in keys {
        if let Some(lines) = map.get(key) {
            for line in lines {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

pub(crate) fn resolve_role_options(
    base_table: &str,
    sources: &mut config::RoleSources,
    options: &[RoleOption],
    named: &[(String, crate::json::J, bool)],
    no_agents_message: &[u8],
    loop_name: &[u8],
) -> Result<String, (Vec<u8>, Vec<Vec<u8>>)> {
    if options.is_empty() {
        return Ok(base_table.to_string());
    }
    for option in options {
        if option.role == "gate" && option.names == ["none"] {
            continue;
        }
        for name in &option.names {
            if named_entry(named, name).is_none() {
                if named.is_empty() {
                    let mut next = b"Next: the person runs ".to_vec();
                    next.extend_from_slice(loop_name);
                    next.extend_from_slice(b" config");
                    return Err((no_agents_message.to_vec(), vec![next]));
                }
                let names: Vec<&str> = named.iter().map(|(known, _, _)| known.as_str()).collect();
                let message = format!(
                    "--role: no agent named {}; names: {}",
                    quoted(name),
                    names.join(", ")
                )
                .into_bytes();
                return Err((message, Vec::new()));
            }
        }
    }
    let mut map = table_map(base_table);
    for option in options {
        if option.role == "gate" && option.names == ["none"] {
            map.remove("gate");
            sources.remove_role("gate");
            continue;
        }
        let key = role_key_for_option(&option.role);
        if option.role == "audit" {
            map.retain(|existing, _| !existing.starts_with("audit-"));
            sources.remove_prefix("audit-");
        } else {
            sources.remove_role(&key);
        }
        let mut rows = Vec::new();
        for name in &option.names {
            if let Some((entry, entry_local)) = named_entry(named, name) {
                let (mut more, more_sources, _) =
                    config::entry_rows(&key, entry, entry_local, named);
                rows.append(&mut more);
                sources.extend(&more_sources);
            }
        }
        if rows.is_empty() {
            map.remove(&key);
        } else {
            map.insert(key, rows);
        }
    }
    Ok(build_table(&map))
}

pub(crate) fn choose_roles(
    run: &Run,
    files: &config::LoopFiles,
    profile: Option<&str>,
    role_options: &[RoleOption],
    extra_next: &[u8],
    form: Form,
) -> Result<Roles, u8> {
    let mut roles = Roles {
        table: Vec::new(),
        sources: config::RoleSources::default(),
        chosen: String::new(),
        why: String::new(),
        profile_local: false,
        file: files.global.path.clone(),
        rounds: None,
        parallel: None,
        sessions: None,
    };
    if let Some((message, lines)) = files.problems_refusal(&run.loop_name) {
        return Err(deny(&message, &lines));
    }
    let has_supervisor = files.has_supervisor();
    if !files.any_present() || !has_supervisor {
        if profile.is_some() {
            let (message, lines) = files.no_supervisor_for_profile(&run.loop_name);
            return Err(deny(&message, &lines));
        }
        let needs_names = role_options
            .iter()
            .any(|option| !(option.role == "gate" && option.names == ["none"]));
        if needs_names {
            let mut next = b"Next: the person runs ".to_vec();
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" config");
            return Err(deny(&files.no_agents_message(), &[next]));
        }
        let agent = own_agent();
        if agent.is_empty() {
            let mut message = if files.any_present() {
                let mut out = b"the loop file ".to_vec();
                out.extend_from_slice(files.either_path_text().as_bytes());
                out.extend_from_slice(b" has no \"supervisor\" key,".as_slice());
                out
            } else {
                let mut out = b"there is no loop file (".to_vec();
                out.extend_from_slice(&files.global.path);
                out.extend_from_slice(b"),".as_slice());
                out
            };
            message.extend_from_slice(b" and blt-loop cannot tell which agent runs this session.");
            let mut next = b"Next: the person runs ".to_vec();
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" config to choose the agent and model of each role");
            return Err(deny(&message, &[next]));
        }
        let mut agents = BTreeSet::new();
        agents.insert(agent.clone());
        let problems = config::agent_problems(&agents, &run.issue.root);
        if !problems.is_empty() {
            let mut lines: Vec<Vec<u8>> =
                text::lines(&problems).map(|line| line.to_vec()).collect();
            lines.push(extra_next.to_vec());
            return Err(deny(
                b"the agent of this session cannot run the roles:",
                &lines,
            ));
        }
        let mut table = String::new();
        for role in ["designer", "architect", "dev", "lead", "audit-2", "closer"] {
            table.push_str(&format!("{role}\t{agent}\t\t\n"));
        }
        let choice = apply_options_to_choice(Choice::default(), role_options, true);
        roles.table = append_choice(table.as_bytes(), &choice);
        return Ok(roles);
    }
    let (name, why, is_local) = match profile {
        Some(name) => match files.find_profile(name) {
            Some((_, is_local)) => (name.to_string(), "--profile".to_string(), is_local),
            None => {
                let (message, lines) = files.missing_profile_refusal(name, &run.loop_name);
                return Err(deny(&message, &lines));
            }
        },
        None => {
            let agent = own_agent();
            let resolved = files.resolve_default(&agent);
            let Some((name, why, is_local)) = resolved else {
                let (who, next_part) = if agent.is_empty() {
                    (
                        "an agent that blt-loop cannot tell".to_string(),
                        "to add a \"*\" entry".to_string(),
                    )
                } else {
                    let part = match form {
                        Form::One => "to map the agent to a profile or to add a \"*\" entry",
                        Form::Work => "to map the agent to a profile",
                        Form::Cruise => "to map the agent to a profile or to add a \"*\" entry",
                    };
                    (format!("the agent {agent}"), part.to_string())
                };
                let mut next = b"Next: the person runs ".to_vec();
                next.extend_from_slice(&run.loop_name);
                next.extend_from_slice(b" config ");
                next.extend_from_slice(next_part.as_bytes());
                if let Form::Work = form {
                    next.extend_from_slice(b", or runs ");
                    next.extend_from_slice(&run.loop_name);
                    next.extend_from_slice(b" work ");
                    next.extend_from_slice(run.issue.id.as_bytes());
                    next.extend_from_slice(b" --profile NAME");
                }
                let message = files.no_default_message(&who).into_bytes();
                return Err(deny(&message, &[next]));
            };
            (name, why, is_local)
        }
    };
    let named = files.merged_agents_with_source();
    let item = files.find_profile(&name).map(|(item, _)| item);
    let (base_table, mut sources, _) = match item {
        Some(item) => config::profile_table_with(&named, item, is_local),
        None => (
            String::new(),
            config::RoleSources::default(),
            BTreeSet::new(),
        ),
    };
    let no_agents_message = files.no_agents_message();
    let table = match resolve_role_options(
        &base_table,
        &mut sources,
        role_options,
        &named,
        &no_agents_message,
        &run.loop_name,
    ) {
        Ok(table) => table,
        Err((message, lines)) => return Err(deny(&message, &lines)),
    };
    let default_name = files
        .resolve_default(&own_agent())
        .map(|(name, _, local)| (name, local));
    let mut choice = Choice::default();
    if let Some(name) = profile
        && default_name.as_ref().map(|(n, l)| (n.as_str(), *l)) != Some((name, is_local))
    {
        choice.profile = Some(name.to_string());
    }
    let choice = apply_options_to_choice(choice, role_options, true);
    let profile_path = files.profile_file_path(is_local);
    roles.table = append_choice(table.as_bytes(), &choice);
    roles.sources = sources;
    roles.chosen = name;
    roles.why = why;
    roles.profile_local = is_local;
    roles.file = profile_path.to_vec();
    roles.rounds = item
        .and_then(|item| item.get("rounds"))
        .and_then(crate::json::J::num)
        .map(|n| format!("{}", n.floor()));
    roles.parallel = item
        .and_then(|item| item.get("parallel"))
        .and_then(crate::json::J::num)
        .map(|n| format!("{}", n.floor()));
    roles.sessions = item
        .and_then(|item| item.get("sessions"))
        .map(crate::json::J::tojson);
    let agents = table_agents(&table);
    if let Some((message, lines)) = config::agent_problems_refusal(
        &agents,
        &roles.sources,
        &files.local.path,
        &files.global.path,
        &run.issue.root,
        &run.loop_name,
    ) {
        return Err(deny(&message, &lines));
    }
    Ok(roles)
}

pub(crate) fn new_run(run: &Run, roles: &Roles, kind: &str, limit: &str) -> io::Result<()> {
    let audits = if kind == "work" {
        limit.to_string()
    } else {
        run.state().run_limit().to_string()
    };
    let state = run.state();
    fs::create_dir_all(&state.dir)?;
    let mut aside = vec![state.dir.join("sessions")];
    if kind != "one" {
        for name in [
            "stop",
            "stop-event",
            "stop-shown",
            "stop-shown.guard",
            "answer",
            "engine",
            "events",
            "events.offset",
            "events.guard",
            "end",
            "driver.pid",
            "driver.lock",
            "reported",
            "statsline",
            "stopped",
        ] {
            aside.push(state.dir.join(name));
        }
    }
    let mut settings = Vec::new();
    session_state::put_setting(&mut settings, "state", "running");
    session_state::put_setting(&mut settings, "kind", kind);
    if kind != "one" && env::var_os("BLT_LOOP_INTERNAL").as_deref() != Some(OsStr::new("1")) {
        session_state::put_setting(&mut settings, "engine", "1");
    }
    session_state::put_setting(&mut settings, "profile", &roles.chosen);
    session_state::put_setting(&mut settings, "why", &roles.why);
    if roles.profile_local {
        session_state::put_setting(&mut settings, "profile_local", "1");
    }
    if let Some(encoded) = roles.sources.encode(roles.profile_local) {
        session_state::put_setting(&mut settings, "sources", &encoded);
    }
    session_state::put_setting(&mut settings, "file", &String::from_utf8_lossy(&roles.file));
    session_state::put_setting(&mut settings, "limit", limit);
    session_state::put_setting(&mut settings, "base", &run.issue.rounds.to_string());
    session_state::put_setting(&mut settings, "audits", &audits);
    session_state::put_setting(&mut settings, "started", &billet::clock::now_iso());
    if let Some(sessions) = &roles.sessions {
        session_state::put_setting(&mut settings, "sessions", sessions);
    }
    let combined = session_state::build_combined(&roles.table, &settings);
    let writes = session_state::state_write_plan(state, &combined);
    let moved = session_state::publish_writes(&writes, &aside)?;
    session_state::drop_aside(&moved);
    Ok(())
}

fn table_setting(table: &[u8], role: &str) -> Option<Setting> {
    for line in text::lines(table) {
        let mut fields = line.split(|b| *b == b'\t');
        if fields.next() == Some(role.as_bytes()) {
            let agent = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
            let model = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
            let effort = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
            let peak = String::from_utf8_lossy(fields.next().unwrap_or_default()).into_owned();
            return Some(Setting {
                agent,
                model,
                effort,
                peak: if peak.is_empty() {
                    None
                } else {
                    crate::peak::Peak::parse(&peak)
                },
            });
        }
    }
    None
}

fn recorded_failure(issue: &Issue, role: &str, round: &str) -> bool {
    issue
        .sessions()
        .iter()
        .rfind(|row| {
            row.get("role").and_then(|v| v.as_str()) == Some(role)
                && row.get("round").and_then(|v| v.as_str()) == Some(round)
        })
        .is_some_and(|row| {
            let exit = match row.get("exit") {
                Some(serde_json::Value::String(text)) => text.clone(),
                Some(serde_json::Value::Number(n)) => n.to_string(),
                _ => String::new(),
            };
            !exit.is_empty() && exit != "0" && exit.bytes().all(|b| b.is_ascii_digit())
        })
}

fn free_auditor(issue: &Issue, round: &str) -> String {
    let mut n = 2u32;
    while issue
        .path(&format!("review/round-{round}/audit-{n}.md"))
        .exists()
        && !recorded_failure(issue, &format!("audit-{n}"), round)
    {
        n += 1;
    }
    n.to_string()
}

fn extra_number(number: &OsStr, usage: &[u8]) -> Result<(), u8> {
    let text = number.as_encoded_bytes();
    let bad = text.is_empty()
        || text == b"1"
        || text.starts_with(b"0")
        || !text.iter().all(|b| b.is_ascii_digit());
    if bad {
        return Err(deny(
            usage,
            &[b"Extra auditors are numbered from 2.".to_vec()],
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SessionRole {
    Design,
    Arch,
    Dev,
    Audit,
    Gate,
    Close,
}

impl SessionRole {
    const ALL: [Self; 6] = [
        Self::Design,
        Self::Arch,
        Self::Dev,
        Self::Audit,
        Self::Gate,
        Self::Close,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Design => "design",
            Self::Arch => "arch",
            Self::Dev => "dev",
            Self::Audit => "audit",
            Self::Gate => "gate",
            Self::Close => "close",
        }
    }

    fn parse(role: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.name() == role)
    }

    fn unknown_message(role: &str) -> String {
        let names: Vec<&str> = Self::ALL.iter().map(|item| item.name()).collect();
        match names.split_last() {
            Some((last, head)) if !head.is_empty() => {
                format!(
                    "unknown role \"{role}\"; use {}, or {last}",
                    head.join(", ")
                )
            }
            Some((only, _)) => format!("unknown role \"{role}\"; use {only}"),
            None => format!("unknown role \"{role}\""),
        }
    }
}

fn role_checks(
    run: &mut Run,
    form: &str,
    role: &str,
    extra: bool,
    gate: bool,
    number: Option<&OsStr>,
    table: &[u8],
) -> Result<RoleCall, u8> {
    let id = run.issue.id.clone();
    let Some(parsed) = SessionRole::parse(role) else {
        return Err(refuse_next(
            run,
            SessionRole::unknown_message(role).as_bytes(),
        ));
    };
    let gate = gate || parsed == SessionRole::Gate;
    let mut number = number.map(|n| String::from_utf8_lossy(n.as_encoded_bytes()).into_owned());
    let (key, round, call) = match parsed {
        SessionRole::Design | SessionRole::Arch => {
            let key = if parsed == SessionRole::Design {
                "designer".to_string()
            } else {
                "architect".to_string()
            };
            let gate_role = if parsed == SessionRole::Design {
                contract_role::Role::Design
            } else {
                contract_role::Role::Arch
            };
            if let Some((message, next)) =
                contract_role::gate(&run.issue, gate_role, &run.loop_name)
            {
                return Err(crate::refuse(&message, next.as_deref()).unwrap_or(2));
            }
            (
                key,
                format!("{:02}", run.issue.rounds),
                format!("{} {id}", parsed.name()),
            )
        }
        SessionRole::Dev => {
            if !matches!(run.issue.status.as_str(), "open" | "claimed") {
                return Err(refuse_next(
                    run,
                    format!(
                        "{id} is {}: the developer works on an open or claimed issue.",
                        run.issue.status
                    )
                    .as_bytes(),
                ));
            }
            if form == "start" {
                let limit = run
                    .state()
                    .run_value("limit")
                    .and_then(|text| text.parse::<i64>().ok())
                    .unwrap_or(i64::MAX);
                if run
                    .state()
                    .run_rounds(&run.issue)
                    .is_some_and(|rounds| rounds >= limit)
                {
                    run.state()
                        .set_run_value("state", "stopped")
                        .map_err(|_| 2u8)?;
                    let mut next = b"Next: show ".to_vec();
                    next.extend_from_slice(&run.loop_name);
                    next.extend_from_slice(b" status ");
                    next.extend_from_slice(id.as_bytes());
                    next.extend_from_slice(
                        b" to the person and ask what to do; a new run starts with ",
                    );
                    next.extend_from_slice(&run.loop_name);
                    next.extend_from_slice(b" work ");
                    next.extend_from_slice(id.as_bytes());
                    return Err(deny(
                        format!(
                            "the run of {id} reached its limit of {} review rounds; the run is stopped.",
                            run.state().run_value("limit").unwrap_or_default()
                        )
                        .as_bytes(),
                        &[next],
                    ));
                }
            }
            (
                "dev".to_string(),
                format!("{:02}", run.issue.rounds + 1),
                format!("dev {id}"),
            )
        }
        SessionRole::Audit | SessionRole::Gate => {
            let round = format!("{:02}", run.issue.rounds);
            if gate {
                if run.issue.status != "review" {
                    let message = match run.issue.status.as_str() {
                        "open" => {
                            format!("{id} is open: start the developer handoff before audit.")
                        }
                        "claimed" => {
                            format!("{id} is claimed: complete the developer handoff before audit.")
                        }
                        status => {
                            format!(
                                "{id} is {status}: the gate auditor can audit only an issue in review."
                            )
                        }
                    };
                    return Err(refuse_next(run, message.as_bytes()));
                }
                let dir_rel = format!("{}/review/round-{round}", run.issue.docs);
                let dir = run.issue.path(&format!("review/round-{round}"));
                if let Some((name, _)) = status::audit_reports(&dir)
                    .into_iter()
                    .find(|(name, _)| name != "gate")
                {
                    let rel = format!("{dir_rel}/audit-{name}.md");
                    let message = format!(
                        "round {round} already has the audit report {rel}; the gate audit is the first audit of a round."
                    );
                    let next = status::next_step(&run.issue, &run.loop_name);
                    return Err(crate::refuse(message.as_bytes(), Some(&next)).unwrap_or(2));
                }
                ("gate".to_string(), round, format!("audit {id} --gate"))
            } else if run.issue.status != "review" {
                if extra {
                    return Err(refuse_next(
                        run,
                        format!(
                            "{id} is {}: an extra auditor works on an issue in review.",
                            run.issue.status
                        )
                        .as_bytes(),
                    ));
                }
                match (run.issue.status.as_str(), run.issue.assignee.as_str()) {
                    ("proposed", _)
                    | ("open", _)
                    | ("claimed", "designer")
                    | ("claimed", "architect")
                    | ("claimed", "contract-auditor") => {
                        if let Some((message, next)) = contract_role::gate(
                            &run.issue,
                            contract_role::Role::Audit,
                            &run.loop_name,
                        ) {
                            return Err(crate::refuse(&message, next.as_deref()).unwrap_or(2));
                        }
                    }
                    ("claimed", _) => {
                        return Err(refuse_next(
                            run,
                            format!(
                                "{id} is claimed: complete the developer handoff before audit."
                            )
                            .as_bytes(),
                        ));
                    }
                    _ => {
                        return Err(refuse_next(
                            run,
                            format!(
                                "{id} is {}: an issue is audited while it is in review.",
                                run.issue.status
                            )
                            .as_bytes(),
                        ));
                    }
                }
                ("contract-audit".to_string(), round, format!("audit {id}"))
            } else {
                if let Some(rel) = status::gate_accepted(&run.issue, run.issue.rounds) {
                    let (message, next) =
                        status::gate_accepted_refusal(&run.issue, &rel, &run.loop_name);
                    return Err(crate::refuse(&message, Some(&next)).unwrap_or(2));
                }
                if extra {
                    if number.is_none() {
                        number = Some(free_auditor(&run.issue, &round));
                    }
                    let n = number.clone().unwrap_or_default();
                    (
                        format!("audit-{n}"),
                        round,
                        format!("audit {id} --extra {n}"),
                    )
                } else {
                    ("lead".to_string(), round, format!("audit {id}"))
                }
            }
        }
        SessionRole::Close => {
            let pending_finish = run.issue.status == "closed"
                && status::close_finish_pending(&run.issue, &run.loop_name);
            if run.issue.status != "review" && !pending_finish {
                return Err(refuse_next(
                    run,
                    format!(
                        "{id} is {}: the closer works on an issue in review.",
                        run.issue.status
                    )
                    .as_bytes(),
                ));
            }
            (
                "closer".to_string(),
                format!("{:02}", run.issue.rounds),
                format!("close {id}"),
            )
        }
    };
    let lookup = if key == "contract-audit" {
        "lead"
    } else {
        key.as_str()
    };
    let setting = table_setting(table, lookup);
    let Some(setting) = setting else {
        if lookup == "gate" {
            let mut next = b"Next: the person runs ".to_vec();
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" config to add a \"gate\" role");
            return Err(deny(
                format!("the profile of {id} has no \"gate\" role.").as_bytes(),
                &[next],
            ));
        }
        let count = text::lines(table)
            .filter(|line| line.starts_with(b"audit-"))
            .count();
        return Err(refuse_next(
            run,
            format!(
                "the run of {id} has no extra auditor {}: it has {count}, numbered from 2.",
                number.clone().unwrap_or_default()
            )
            .as_bytes(),
        ));
    };
    let report = number
        .as_ref()
        .filter(|n| !n.is_empty())
        .map(|n| format!("{}/review/round-{round}/audit-{n}.md", run.issue.docs));
    Ok(RoleCall {
        key,
        round,
        number: number.clone().unwrap_or_default(),
        call,
        report,
        setting,
        meta: None,
    })
}

fn prepare_dev(run: &mut Run, key: &str, prepare_run: Option<&str>) -> Result<(), u8> {
    if key != "dev" {
        return Ok(());
    }
    let lock = if let Some(parent) = run.state().dir.parent() {
        let _ = fs::create_dir_all(parent);
        let path = parent.join("dev-prepare.lock");
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .ok()
            .inspect(|file| {
                let _ = file.lock();
            })
    } else {
        None
    };
    crate::engine::pause_at_gate("BLT_LOOP_TEST_DEV_PREPARE_GATE");
    let program = crate::start_path().map_err(|_| 2u8)?;
    if let Err(reason) = process::check_program(&program) {
        return Err(refuse_next(run, reason.as_bytes()));
    }
    let program_path = program.clone();
    let mut cmd = std::process::Command::new(program);
    cmd.arg("dev")
        .arg(&run.issue.id)
        .current_dir(crate::paths::plain(&run.issue.root).as_ref())
        .env("BLT_LOOP_INTERNAL", "1")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    cmd.env_remove("BLT_LOOP_PREPARE_RUN_ID");
    if let Some(run_id) = prepare_run.filter(|run_id| !run_id.is_empty()) {
        cmd.env("BLT_LOOP_PREPARE_RUN_ID", run_id);
    }
    if let Some(dir) = &run.issue.blt_dir {
        cmd.env("BLT_DIR", os_from_bytes(dir));
    }
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(error) => {
            note_start_reason(&format!(
                "cannot start {}: {error}",
                String::from_utf8_lossy(&path_bytes(&program_path))
            ));
            return Err(2);
        }
    };
    let mut captured = Vec::new();
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_end(&mut captured);
    }
    let ok = child.wait().map(|status| status.success()).unwrap_or(false);
    drop(lock);
    if !ok {
        let lines: Vec<Vec<u8>> = text::lines(&captured).map(|line| line.to_vec()).collect();
        if let Some(first) = lines
            .iter()
            .find_map(|line| line.strip_prefix(b"blt-loop: "))
        {
            note_start_reason(String::from_utf8_lossy(first).trim_end());
        }
        return Err(deny(
            b"blt-loop could not prepare the developer session:",
            &lines,
        ));
    }
    run.issue = contract_role::reload(&run.issue, OsStr::new(&run.issue.id))?;
    Ok(())
}

pub(crate) struct EngineRole {
    pub round: String,
    pub agent: String,
}

pub(crate) struct PreparedEngineRole {
    role_call: RoleCall,
}

pub(crate) fn prepare_engine_role(
    run: &mut Run,
    role_key: &str,
    setting: Setting,
    entry: usize,
    notes_before: usize,
    extra_number: Option<&str>,
    prepare_run: Option<&str>,
) -> io::Result<Result<PreparedEngineRole, u8>> {
    let (command_role, extra, gate, number) = match role_key {
        "designer" => ("design", false, false, None),
        "architect" => ("arch", false, false, None),
        "contract-audit" => ("audit", false, false, None),
        "dev" => ("dev", false, false, None),
        "gate" => ("audit", false, true, None),
        "lead" => ("audit", false, false, None),
        "closer" => ("close", false, false, None),
        key if key.starts_with("audit-") => ("audit", true, false, extra_number),
        _ => {
            let message = format!("unknown engine role \"{role_key}\"");
            return Ok(Err(refuse_next(run, message.as_bytes())));
        }
    };
    let lookup = match role_key {
        "contract-audit" | "lead" => "lead",
        other => other,
    };
    let table = format!(
        "{lookup}\t{}\t{}\t{}\n",
        setting.agent, setting.model, setting.effort
    );
    let number_os = number.map(OsString::from);
    let mut role_call = match role_checks(
        run,
        "engine",
        command_role,
        extra,
        gate,
        number_os.as_deref(),
        table.as_bytes(),
    ) {
        Ok(call) => call,
        Err(code) => return Ok(Err(code)),
    };
    role_call.meta = Some(EngineMeta {
        entry,
        notes_before,
    });
    if let Err(code) = prepare_dev(run, &role_call.key, prepare_run) {
        return Ok(Err(code));
    }
    Ok(Ok(PreparedEngineRole { role_call }))
}

pub(crate) fn launch_engine_role(
    run: &Run,
    prepared: &PreparedEngineRole,
) -> io::Result<Result<EngineRole, u8>> {
    let launched = match launch_session(run, &prepared.role_call) {
        Ok(Ok(launched)) => launched,
        Ok(Err(code)) => return Ok(Err(code)),
        Err(error) => {
            let shown = crate::start_path()
                .map(|path| String::from_utf8_lossy(&path_bytes(&path)).into_owned())
                .unwrap_or_default();
            note_start_reason(&format!("cannot start {shown}: {error}"));
            return Err(error);
        }
    };
    let _ = launched.dir;
    Ok(Ok(EngineRole {
        round: prepared.role_call.round.clone(),
        agent: prepared.role_call.setting.agent.clone(),
    }))
}

fn question_file_taken(run: &Run, name: &str) -> bool {
    let Ok(list) = fs::read_dir(run.issue.path("questions")) else {
        return false;
    };
    let prefix = format!("{name}-");
    list.filter_map(|entry| entry.ok()).any(|entry| {
        let file = entry.file_name();
        let bytes = file.as_encoded_bytes();
        bytes.starts_with(prefix.as_bytes()) && bytes.ends_with(b".md")
    })
}

fn new_session_dir(run: &Run) -> io::Result<PathBuf> {
    let sessions = run.state().dir.join("sessions");
    fs::create_dir_all(&sessions)?;
    for n in 1..=999u32 {
        let name = format!("{n:02}");
        if question_file_taken(run, &name) {
            continue;
        }
        let dir = sessions.join(&name);
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    let mut message = b"cannot make a session directory in ".to_vec();
    message.extend_from_slice(&path_bytes(&sessions));
    let _ = deny(&message, &[]);
    Err(io::Error::other("no session directory left"))
}

fn info_field(out: &mut Vec<u8>, key: &str, value_bytes: &[u8]) {
    out.extend_from_slice(key.as_bytes());
    out.push(b'=');
    out.extend_from_slice(value_bytes);
    out.push(b'\n');
}

fn described(setting: &Setting) -> String {
    format!(
        "{}, {}, {}",
        setting.agent,
        if setting.model.is_empty() {
            "default model"
        } else {
            &setting.model
        },
        if setting.effort.is_empty() {
            "default effort"
        } else {
            &setting.effort
        }
    )
}

const AUDIT_TEMPLATE: &str = include_str!("../../loop/templates/audit.md");
const SUPERVISED_TEMPLATE: &str = include_str!("../../loop/roles/supervised.md");

struct LaunchedSession {
    dir: PathBuf,
    question: String,
    pid: u32,
}

fn key_writes_extra(key: &str) -> bool {
    matches!(key, "dev" | "closer")
}

fn writes_extra(role: &RoleCall) -> bool {
    key_writes_extra(&role.key)
}

fn launch_session(run: &Run, role: &RoleCall) -> io::Result<Result<LaunchedSession, u8>> {
    if let Some(code) = crate::write_dirs::refuse(&run.issue.root) {
        return Ok(Err(code));
    }
    if let Some(report) = &role.report {
        let path = run.issue.root.join(report);
        if !path.exists() {
            fs::create_dir_all(run.issue.path(&format!("review/round-{}", role.round)))?;
            let mut file = fs::File::create(&path)?;
            text::write_rendered(
                &mut file,
                AUDIT_TEMPLATE,
                &[
                    (b"AUDITOR".as_slice(), role.number.as_bytes()),
                    (b"ROUND".as_slice(), role.round.as_bytes()),
                    (b"ID".as_slice(), run.issue.id.as_bytes()),
                ],
            )?;
        }
    }
    let mut worktree = run.issue.root.clone();
    if let Some((kept, _, _)) = review_role::kept_place(&run.issue) {
        let candidate = run.issue.root.join(os_from_bytes(&kept));
        if candidate.is_dir() {
            worktree = candidate;
        }
    }
    let dir = new_session_dir(run)?;
    let sequence = dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let question = format!("{}/questions/{sequence}-{}.md", run.issue.docs, role.key);
    if let Err(error) = write_supervised_file(run, &dir, &question) {
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    let session_lock = match session_state::lock_session_live(&dir) {
        Ok(lock) => lock,
        Err(error) => {
            let _ = fs::remove_dir_all(&dir);
            return Err(error);
        }
    };
    let result = launch_session_at(run, role, &dir, &worktree, &question);
    let failed = !matches!(result, Ok(Ok(_)));
    let info = dir.join("info");
    let info_present = info.is_file();
    if failed && info_present {
        if let Some(tmp) = value(&info, "tmp").filter(|tmp| !tmp.is_empty()) {
            let _ = fs::remove_dir_all(os_from_bytes(tmp.as_bytes()));
        }
        let _ = session_state::write_exit_atomic(&dir, b"1\n");
        let _ = set_value(&info, "ended", &billet::clock::now_iso());
        let _ = record_session(&run.issue.root, &run.issue.docs, &dir, Some("1"));
    }
    drop(session_lock);
    if failed && !info_present {
        let _ = fs::remove_dir_all(&dir);
    }
    result
}

fn write_supervised_file(run: &Run, dir: &Path, question: &str) -> io::Result<()> {
    let mut supervised = fs::File::create(dir.join("supervised"))?;
    text::write_rendered(
        &mut supervised,
        SUPERVISED_TEMPLATE,
        &[
            (b"DOCUMENT".as_slice(), question.as_bytes()),
            (b"ID".as_slice(), run.issue.id.as_bytes()),
            (b"BLT".as_slice(), &issue::blt_command(&run.issue)),
            (
                b"LOOP".as_slice(),
                &text::render_loop_name(
                    run.self_path,
                    &run.loop_name,
                    run.issue.blt_dir.as_deref(),
                ),
            ),
        ],
    )
}

fn launch_session_at(
    run: &Run,
    role: &RoleCall,
    dir: &Path,
    worktree: &Path,
    question: &str,
) -> io::Result<Result<LaunchedSession, u8>> {
    fs::create_dir_all(run.issue.path("questions"))?;
    let tmp = match process::make_tmp() {
        Ok(tmp) => tmp,
        Err(_) => {
            let code = crate::refuse(b"cannot make a temporary directory", None)?;
            return Ok(Err(code));
        }
    };
    let sid = if matches!(role.setting.agent.as_str(), "claude" | "pi") {
        process::new_uuid()?
    } else {
        String::new()
    };
    let began = billet::clock::now_iso();
    let mut info = Vec::new();
    info_field(&mut info, "id", run.issue.id.as_bytes());
    info_field(&mut info, "root", &path_bytes(&run.issue.root));
    info_field(&mut info, "docs", run.issue.docs.as_bytes());
    info_field(&mut info, "state", &path_bytes(&run.state().dir));
    info_field(&mut info, "role", role.key.as_bytes());
    info_field(&mut info, "round", role.round.as_bytes());
    info_field(&mut info, "auditor", role.number.as_bytes());
    info_field(&mut info, "agent", role.setting.agent.as_bytes());
    info_field(&mut info, "model", role.setting.model.as_bytes());
    info_field(&mut info, "effort", role.setting.effort.as_bytes());
    info_field(&mut info, "sid", sid.as_bytes());
    info_field(&mut info, "question", question.as_bytes());
    info_field(&mut info, "tmp", &path_bytes(&tmp));
    info_field(&mut info, "worktree", &path_bytes(worktree));
    if writes_extra(role) {
        let found = crate::write_dirs::resolve(&run.issue.root, Some(worktree));
        info_field(&mut info, "write", &found.encoded());
    }
    info_field(&mut info, "started", began.as_bytes());
    info_field(&mut info, "part", began.as_bytes());
    if let Some(meta) = &role.meta {
        info_field(&mut info, "entry", meta.entry.to_string().as_bytes());
        info_field(
            &mut info,
            "notes_before",
            meta.notes_before.to_string().as_bytes(),
        );
    }
    info_field(
        &mut info,
        "run",
        run.state()
            .run_value("started")
            .unwrap_or_default()
            .as_bytes(),
    );
    if role.meta.is_some()
        && let Some(run_id) = run.state().run_value("run-id").filter(|id| !id.is_empty())
    {
        info_field(&mut info, "run_id", run_id.as_bytes());
    }
    match role.setting.agent.as_str() {
        "claude" | "agy" => info_field(
            &mut info,
            "call",
            format!("/blt-loop {}", role.call).as_bytes(),
        ),
        "opencode" => info_field(
            &mut info,
            "call",
            format!("@blt-loop {}", role.call).as_bytes(),
        ),
        "pi" => info_field(
            &mut info,
            "call",
            format!("/skill:blt-loop {}", role.call).as_bytes(),
        ),
        "devin" => info_field(
            &mut info,
            "call",
            format!("/agents:blt-loop {}", role.call).as_bytes(),
        ),
        _ => info_field(
            &mut info,
            "call",
            format!("$blt-loop {}", role.call).as_bytes(),
        ),
    }
    fs::write(dir.join("info"), info)?;
    let pid_file = dir.join("pid");
    let pid = process::detach(
        &[
            OsString::from("session"),
            OsString::from("_run"),
            dir.to_path_buf().into_os_string(),
            OsString::from("start"),
        ],
        &run.issue.root,
        &pid_file,
        run.issue.blt_dir.as_deref(),
    )?;
    Ok(Ok(LaunchedSession {
        dir: dir.to_path_buf(),
        question: question.to_string(),
        pid,
    }))
}

fn session_launch(run: &Run, role: &RoleCall) -> io::Result<u8> {
    let own = crate::start_path()?;
    if let Err(reason) = process::check_program(&own) {
        return Ok(refuse_next(run, reason.as_bytes()));
    }
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Step: {}-{} ({})",
        role.round,
        role.key,
        described(&role.setting)
    )?;
    out.flush()?;
    drop(out);
    let launched = match launch_session(run, role)? {
        Ok(launched) => launched,
        Err(code) => return Ok(code),
    };
    let dir = launched.dir;
    let pid = launched.pid;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Started: {}-{} ({}), process group {pid}",
        role.round,
        role.key,
        described(&role.setting)
    )?;
    writeln!(out, "Question file: {}", launched.question)?;
    out.write_all(b"Log: ")?;
    out.write_all(&path_bytes(&dir.join("log")))?;
    out.write_all(b"\n")?;
    if writes_extra(role) && matches!(role.setting.agent.as_str(), "opencode" | "devin" | "pi") {
        let found = crate::write_dirs::resolve(&run.issue.root, None);
        if !found.dirs.is_empty() {
            writeln!(
                out,
                "Write dirs: {} has no option for more directories; {} not given to it",
                role.setting.agent,
                found.shown()
            )?;
        }
    }
    let mut next = Vec::new();
    next.extend_from_slice(&run.loop_name);
    next.extend_from_slice(b" session wait ");
    next.extend_from_slice(run.issue.id.as_bytes());
    out.write_all(b"Next: ")?;
    out.write_all(&next)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(0)
}

enum PickSetting {
    Free(Setting),
    Busy { agent: String, limit: usize },
}

fn lookup_role(key: &str) -> &str {
    if key == "contract-audit" { "lead" } else { key }
}

fn pick_free_setting(
    state: &SessionState,
    limits: &session_state::SessionLimits,
    table: &[u8],
    lookup: &str,
) -> PickSetting {
    let settings = crate::engine::table_settings(table, lookup);
    let mut busy = None;
    for setting in &settings {
        if session_state::agent_has_room(state, limits, &setting.agent) {
            return PickSetting::Free(setting.clone());
        }
        if busy.is_none()
            && let Some(limit) = limits.limit(&setting.agent)
        {
            busy = Some((setting.agent.clone(), limit));
        }
    }
    match busy {
        Some((agent, limit)) => PickSetting::Busy { agent, limit },
        None => PickSetting::Free(settings.first().cloned().unwrap_or(Setting {
            agent: String::new(),
            model: String::new(),
            effort: String::new(),
            peak: None,
        })),
    }
}

fn limit_refusal(agent: &str, limit: usize) -> u8 {
    let message =
        format!("the agent {agent} has no free session: its limit is {limit} in the project.");
    let mut next = b"Next: wait for a session of ".to_vec();
    next.extend_from_slice(agent.as_bytes());
    next.extend_from_slice(b" to end, then run the same command again");
    deny(message.as_bytes(), &[next])
}

fn session_start(rest: &[OsString], here: &Path, self_path: &Path) -> io::Result<u8> {
    let usage = b"usage: blt-loop session start ID ROLE [--extra N] [--gate]";
    let (id, role, extra, gate, number) = match rest {
        [id, role] => (id, role, false, false, None),
        [id, role, flag]
            if role.as_encoded_bytes() == b"audit" && flag.as_encoded_bytes() == b"--gate" =>
        {
            (id, role, false, true, None)
        }
        [id, role, flag, number]
            if role.as_encoded_bytes() == b"audit" && flag.as_encoded_bytes() == b"--extra" =>
        {
            (id, role, true, false, Some(number))
        }
        _ => return Ok(deny(usage, &[])),
    };
    if let Some(number) = number
        && let Err(code) = extra_number(number, usage)
    {
        return Ok(code);
    }
    if !issue::valid_id(id.as_os_str()) {
        return Ok(deny(
            usage,
            &[b"Next: blt-loop session start ID ROLE".to_vec()],
        ));
    }
    let mut run = match Run::load(id.as_os_str(), here, self_path) {
        Ok(run) => run,
        Err(code) => return Ok(code),
    };
    if let Err(code) = need_run(&run) {
        return Ok(code);
    }
    if let Some(code) = crate::write_dirs::refuse(&run.issue.root) {
        return Ok(code);
    }
    let table = run.state().table_bytes();
    let role_text = String::from_utf8_lossy(role.as_encoded_bytes()).into_owned();
    let mut role_call = match role_checks(
        &mut run,
        "start",
        &role_text,
        extra,
        gate,
        number.map(|n| &**n),
        &table,
    ) {
        Ok(call) => call,
        Err(code) => return Ok(code),
    };
    let report_path = role_call
        .report
        .as_ref()
        .map(|report| run.issue.root.join(report));
    match run.state().start_block(
        &run.issue,
        &role_call.round,
        &role_call.key,
        report_path.as_deref(),
    ) {
        Some(StartBlock::Running) => {
            let mut next = b"Next: wait for it with ".to_vec();
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" session wait ");
            next.extend_from_slice(run.issue.id.as_bytes());
            return Ok(deny(
                format!(
                    "a session of {} in round {} of {} is already running.",
                    role_call.key, role_call.round, run.issue.id
                )
                .as_bytes(),
                &[next],
            ));
        }
        Some(StartBlock::ReportExists) => {
            return Ok(refuse_next(
                &run,
                format!(
                    "{} already exists; blt-loop does not start a second auditor {}.",
                    role_call.report.clone().unwrap_or_default(),
                    role_call.number
                )
                .as_bytes(),
            ));
        }
        Some(StartBlock::AlreadyRan) => {
            let mut message = format!(
                "a session of {} in round {} of {} already exists; ",
                role_call.key, role_call.round, run.issue.id
            )
            .into_bytes();
            message.extend_from_slice(&run.loop_name);
            message.extend_from_slice(b" does not start it again.");
            return Ok(refuse_next(&run, &message));
        }
        Some(StartBlock::AuditLimit) => {
            let limit = run.state().contract_audit_limit(&run.issue);
            let blt = issue::blt_command(&run.issue);
            let mut next = b"Next: ask the person: one more audit (".to_vec();
            next.extend_from_slice(&blt);
            next.extend_from_slice(b" note ");
            next.extend_from_slice(run.issue.id.as_bytes());
            next.extend_from_slice(
                b" --by supervisor \"contract audit: one more audit\"), or go to the developer with the open findings as contract notes (",
            );
            next.extend_from_slice(&blt);
            next.extend_from_slice(b" note ");
            next.extend_from_slice(run.issue.id.as_bytes());
            next.extend_from_slice(b" --by supervisor \"contract audit: go to dev\", then ");
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" session start ");
            next.extend_from_slice(run.issue.id.as_bytes());
            next.extend_from_slice(b" dev)");
            return Ok(deny(
                format!(
                    "{} reached the limit of {limit} contract audits; a new audit needs the person's answer.",
                    run.issue.id
                )
                .as_bytes(),
                &[next],
            ));
        }
        None => {}
    }
    if let Err(reason) = process::check_program(self_path) {
        return Ok(refuse_next(&run, reason.as_bytes()));
    }
    let limits = run.state().session_limits();
    if limits.is_empty() {
        if let Err(code) = prepare_dev(&mut run, &role_call.key, None) {
            return Ok(code);
        }
        return session_launch(&run, &role_call);
    }
    let lookup = lookup_role(&role_call.key).to_string();
    loop {
        {
            let _guard = session_state::project_lock(run.state())?;
            match pick_free_setting(run.state(), &limits, &table, &lookup) {
                PickSetting::Free(setting) => role_call.setting = setting,
                PickSetting::Busy { agent, limit } => return Ok(limit_refusal(&agent, limit)),
            }
        }
        if let Err(code) = prepare_dev(&mut run, &role_call.key, None) {
            return Ok(code);
        }
        let _guard = session_state::project_lock(run.state())?;
        if !session_state::agent_has_room(run.state(), &limits, &role_call.setting.agent) {
            continue;
        }
        return session_launch(&run, &role_call);
    }
}

fn session_one(rest: &[OsString], here: &Path, self_path: &Path) -> io::Result<u8> {
    let usage = b"usage: blt-loop session one ID ROLE [--extra [N]] [--gate] [--profile NAME] [--role ROLE=NAME[,NAME...]]...";
    if rest.len() < 2 {
        return Ok(deny(usage, &[]));
    }
    let role = &rest[1];
    let is_audit = role.as_encoded_bytes() == b"audit";
    let mut extra = false;
    let mut gate = false;
    let mut number = None;
    let mut profile: Option<String> = None;
    let mut role_options: Vec<RoleOption> = Vec::new();
    let mut index = 2;
    while index < rest.len() {
        let arg = rest[index].as_encoded_bytes();
        match arg {
            b"--gate" if is_audit && !gate && !extra => {
                gate = true;
                index += 1;
            }
            b"--extra" if is_audit && !extra && !gate => {
                extra = true;
                index += 1;
                if index < rest.len() {
                    let next = rest[index].as_encoded_bytes();
                    if !matches!(next, b"--profile" | b"--role") {
                        if let Err(code) = extra_number(&rest[index], usage) {
                            return Ok(code);
                        }
                        number = Some(&rest[index]);
                        index += 1;
                    }
                }
            }
            b"--profile" => {
                if index + 1 >= rest.len() {
                    return Ok(deny(usage, &[]));
                }
                let value = &rest[index + 1];
                if value.is_empty() {
                    return Ok(deny(usage, &[]));
                }
                profile = Some(String::from_utf8_lossy(value.as_encoded_bytes()).into_owned());
                index += 2;
            }
            b"--role" => {
                if index + 1 >= rest.len() {
                    return Ok(deny(usage, &[]));
                }
                let value =
                    String::from_utf8_lossy(rest[index + 1].as_encoded_bytes()).into_owned();
                match parse_role_option(&value, &role_options) {
                    Ok(option) => role_options.push(option),
                    Err(message) => return Ok(deny(message.as_bytes(), &[])),
                }
                index += 2;
            }
            _ => return Ok(deny(usage, &[])),
        }
    }
    if !issue::valid_id(rest[0].as_os_str()) {
        return Ok(deny(
            usage,
            &[b"Next: blt-loop session one ID ROLE".to_vec()],
        ));
    }
    let mut run = match Run::load(rest[0].as_os_str(), here, self_path) {
        Ok(run) => run,
        Err(code) => return Ok(code),
    };
    let chosen = profile.clone().unwrap_or_default();
    let files = config::read_loop_files(&run.issue.root, run.issue.blt_dir.as_deref(), &chosen);
    if let Some((message, lines)) = files.problems_refusal(&run.loop_name) {
        return Ok(deny(&message, &lines));
    }
    match files.global.invoke_value() {
        Some("here") | Some("session") => {}
        _ => {
            let mut message =
                b"session one needs \"invoke\" set to \"here\" or \"session\" in the loop file "
                    .to_vec();
            message.extend_from_slice(&files.global.path);
            message.extend_from_slice(b"; the value is off.");
            let mut next = b"Next: the person runs ".to_vec();
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" config");
            return Ok(deny(&message, &[next]));
        }
    }
    let roles = match choose_roles(
        &run,
        &files,
        profile.as_deref(),
        &role_options,
        b"Next: install what is missing, then ask for the role again",
        Form::One,
    ) {
        Ok(roles) => roles,
        Err(code) => return Ok(code),
    };
    if run.state().run_state() == "running" {
        return Ok(deny(
            format!(
                "{} has a running run; session one starts no second run.",
                run.issue.id
            )
            .as_bytes(),
            &[wait_or_stop(&run)],
        ));
    }
    let role_text = String::from_utf8_lossy(role.as_encoded_bytes()).into_owned();
    let mut role_call = match role_checks(
        &mut run,
        "one",
        &role_text,
        extra,
        gate,
        number.map(|n| &**n),
        &roles.table,
    ) {
        Ok(call) => call,
        Err(code) => return Ok(code),
    };
    if let Some(report) = &role_call.report
        && run.issue.root.join(report).exists()
        && !recorded_failure(&run.issue, &role_call.key, &role_call.round)
    {
        return Ok(refuse_next(
            &run,
            format!(
                "{report} already exists; blt-loop does not start a second auditor {}.",
                role_call.number
            )
            .as_bytes(),
        ));
    }
    if let Err(reason) = process::check_program(self_path) {
        return Ok(refuse_next(&run, reason.as_bytes()));
    }
    let limits = session_state::SessionLimits::parse(roles.sessions.as_deref().unwrap_or_default());
    if limits.is_empty() {
        if let Err(code) = prepare_dev(&mut run, &role_call.key, None) {
            return Ok(code);
        }
        new_run(&run, &roles, "one", "1")?;
        return match session_launch(&run, &role_call) {
            Ok(0) => Ok(0),
            _ => {
                let _ = run.state().set_run_value("state", "ended");
                Ok(2)
            }
        };
    }
    let lookup = lookup_role(&role_call.key).to_string();
    loop {
        {
            let _guard = session_state::project_lock(run.state())?;
            match pick_free_setting(run.state(), &limits, &roles.table, &lookup) {
                PickSetting::Free(setting) => role_call.setting = setting,
                PickSetting::Busy { agent, limit } => return Ok(limit_refusal(&agent, limit)),
            }
        }
        if let Err(code) = prepare_dev(&mut run, &role_call.key, None) {
            return Ok(code);
        }
        let _guard = session_state::project_lock(run.state())?;
        if !session_state::agent_has_room(run.state(), &limits, &role_call.setting.agent) {
            continue;
        }
        new_run(&run, &roles, "one", "1")?;
        return match session_launch(&run, &role_call) {
            Ok(0) => Ok(0),
            _ => {
                let _ = run.state().set_run_value("state", "ended");
                Ok(2)
            }
        };
    }
}

fn last_lines(data: &[u8], count: usize) -> Vec<Vec<u8>> {
    let all: Vec<Vec<u8>> = text::lines(data).map(|line| line.to_vec()).collect();
    all.into_iter().rev().take(count).rev().collect()
}

enum ReportState {
    News,
    Running,
    Busy,
    Error,
    None,
}

struct ReportResult {
    out: Vec<u8>,
    state: ReportState,
    question: Option<String>,
    failed_start: bool,
}

impl ReportResult {
    fn empty(state: ReportState) -> Self {
        Self {
            out: Vec::new(),
            state,
            question: None,
            failed_start: false,
        }
    }
}

fn session_report(run: &mut Run, dir: &Path) -> ReportResult {
    let _report_lock = match session_state::try_lock_session_report(dir) {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            let name = run.state().session_name(dir);
            return ReportResult {
                out: format!("{name}: report is busy\n").into_bytes(),
                state: ReportState::Busy,
                question: None,
                failed_start: false,
            };
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return ReportResult::empty(ReportState::None);
        }
        Err(error) => {
            let name = run.state().session_name(dir);
            return ReportResult {
                out: format!("{name}: cannot lock report ({error})\n").into_bytes(),
                state: ReportState::Error,
                question: None,
                failed_start: false,
            };
        }
    };
    let live = match session_state::try_lock_session_live_shared(dir) {
        Ok(live) => live,
        Err(_error) if dir.join("exit").is_file() => session_state::LiveLock::Missing,
        Err(error) => {
            let name = run.state().session_name(dir);
            return ReportResult {
                out: format!("{name}: cannot check live lock ({error})\n").into_bytes(),
                state: ReportState::Error,
                question: None,
                failed_start: false,
            };
        }
    };
    let name = run.state().session_name(dir);
    crate::engine::pause_at_gate("BLT_LOOP_TEST_REPORT_GATE");
    let running = matches!(live, session_state::LiveLock::Held)
        || session_state::session_process_running(dir);
    if running {
        return ReportResult {
            out: format!("{name}: running\n").into_bytes(),
            state: ReportState::Running,
            question: None,
            failed_start: false,
        };
    }
    let failed_start = session_state::session_failed_start(dir);
    let report_failed_start = || {
        if !failed_start {
            return ReportResult::empty(ReportState::None);
        }
        let reported = fs::read(dir.join("reported")).unwrap_or_default();
        if String::from_utf8_lossy(&reported).trim_end_matches('\n') == "ended" {
            return ReportResult::empty(ReportState::None);
        }
        let _ = fs::write(dir.join("reported"), b"ended\n");
        ReportResult {
            out: format!("{name}: failed, the session did not start (no pid and no log)\n")
                .into_bytes(),
            state: ReportState::News,
            question: None,
            failed_start: true,
        }
    };
    let exit_file = dir.join("exit");
    if !exit_file.is_file() {
        let exit = if failed_start {
            b"1\n".as_slice()
        } else {
            b"gone\n".as_slice()
        };
        if session_state::write_exit_atomic(dir, exit).is_err()
            || set_value(&dir.join("info"), "ended", &billet::clock::now_iso()).is_err()
            || record_session(&run.issue.root, &run.issue.docs, dir, None).is_err()
        {
            return report_failed_start();
        }
    }
    if !dir.join("reported").exists() && exit_file.is_file() {
        let info = dir.join("info");
        let role = value(&info, "role").unwrap_or_default();
        let round = value(&info, "round").unwrap_or_default();
        crate::stats::sync_issue_role(&run.issue, &role, &round);
    }
    let code = fs::read(&exit_file).unwrap_or_default();
    let code = String::from_utf8_lossy(&code)
        .trim_end_matches('\n')
        .to_string();
    if run.state().question_pending(&run.issue.root, dir) {
        let question = value(&dir.join("info"), "question").unwrap_or_default();
        let data = fs::read(run.issue.root.join(&question)).unwrap_or_default();
        let mark = format!("question {}", session_state::cksum(&data));
        let reported = fs::read(dir.join("reported")).unwrap_or_default();
        if String::from_utf8_lossy(&reported).trim_end_matches('\n') == mark {
            return ReportResult::empty(ReportState::None);
        }
        if fs::write(dir.join("reported"), format!("{mark}\n")).is_err() {
            return ReportResult::empty(ReportState::None);
        }
        return ReportResult {
            out: format!("{name}: question for the person in {question}\n").into_bytes(),
            state: ReportState::News,
            question: Some(question),
            failed_start: false,
        };
    }
    let reported = fs::read(dir.join("reported")).unwrap_or_default();
    if String::from_utf8_lossy(&reported).trim_end_matches('\n') == "ended" {
        return ReportResult::empty(ReportState::None);
    }
    if fs::write(dir.join("reported"), b"ended\n").is_err() {
        return ReportResult::empty(ReportState::None);
    }
    let mut out = Vec::new();
    if failed_start {
        out.extend_from_slice(
            format!("{name}: failed, the session did not start (no pid and no log)\n").as_bytes(),
        );
    } else {
        match code.as_str() {
            "stopped" => {
                out.extend_from_slice(name.as_bytes());
                out.extend_from_slice(b": ended, stopped by ");
                out.extend_from_slice(&run.loop_name);
                out.extend_from_slice(b" session stop\n");
            }
            "gone" => out.extend_from_slice(
                format!("{name}: ended, the process is gone without an exit code\n").as_bytes(),
            ),
            _ => out.extend_from_slice(format!("{name}: ended, exit code {code}\n").as_bytes()),
        }
        if let Ok(result) = fs::read(dir.join("result")) {
            let mut result = result.as_slice();
            while result.last() == Some(&b'\n') {
                result = &result[..result.len() - 1];
            }
            out.extend_from_slice(b"  ");
            out.extend_from_slice(result);
            out.push(b'\n');
        }
        if code != "0" && code != "stopped" {
            out.extend_from_slice(b"  log: ");
            out.extend_from_slice(&path_bytes(&dir.join("log")));
            out.extend_from_slice(b", its end:\n");
            if let Ok(log) = fs::read(dir.join("log")) {
                for line in last_lines(&log, 10) {
                    out.extend_from_slice(b"    ");
                    out.extend_from_slice(&line);
                    out.push(b'\n');
                }
            }
        }
    }
    if value(&dir.join("info"), "role").as_deref() == Some("closer") && code == "0" {
        if let Ok(fresh) = contract_role::reload(&run.issue, OsStr::new(&run.issue.id)) {
            run.issue = fresh;
        }
        if run.issue.status == "closed" && run.state().set_run_value("state", "ended").is_err() {
            return ReportResult {
                out,
                state: ReportState::Error,
                question: None,
                failed_start,
            };
        }
    }
    if run.state().run_kind() == "one"
        && run.state().run_state() == "running"
        && run.state().set_run_value("state", "ended").is_err()
    {
        return ReportResult {
            out,
            state: ReportState::Error,
            question: None,
            failed_start,
        };
    }
    ReportResult {
        out,
        state: ReportState::News,
        question: None,
        failed_start,
    }
}

fn session_wait(rest: &[OsString], here: &Path, self_path: &Path) -> io::Result<u8> {
    let usage = b"usage: blt-loop session wait ID [--timeout SECONDS]";
    let good = rest.len() == 1 || (rest.len() == 3 && rest[1].as_encoded_bytes() == b"--timeout");
    if !good {
        return Ok(deny(usage, &[]));
    }
    let limit_text = session_wait_limit_text(rest.get(2));
    if limit_text.bytes().any(|byte| !byte.is_ascii_digit()) {
        return Ok(deny(usage, &[]));
    }
    let Ok(limit) = limit_text.parse::<u64>() else {
        return Ok(deny(usage, &[]));
    };
    if !issue::valid_id(rest[0].as_os_str()) {
        return Ok(deny(usage, &[b"Next: blt-loop session wait ID".to_vec()]));
    }
    let mut run = match Run::load(rest[0].as_os_str(), here, self_path) {
        Ok(run) => run,
        Err(code) => return Ok(code),
    };
    let signal_mode = config::read_loop_file(&run.issue.root, "").signal_mode();
    let engine =
        run.state().run_value("engine").as_deref() == Some("1") && run.state().run_kind() != "one";
    if engine || crate::engine::work_end_path(run.state()).is_file() {
        return crate::engine::wait_work(&mut run, limit, signal_mode);
    }
    let limit_duration = std::time::Duration::from_secs(limit);
    let started = Instant::now();
    loop {
        let mut news = false;
        let mut running = false;
        let mut busy = false;
        let mut error = false;
        let mut failed_start = false;
        let mut questions = Vec::new();
        let mut lines = Vec::new();
        let mut other_lines = Vec::new();
        for dir in run.state().session_dirs() {
            let report = session_report(&mut run, &dir);
            match report.state {
                ReportState::News => {
                    news = true;
                    if !report.out.is_empty() {
                        lines.extend_from_slice(&report.out);
                    }
                }
                ReportState::Running => {
                    running = true;
                    if !report.out.is_empty() {
                        lines.extend_from_slice(&report.out);
                    }
                }
                ReportState::Busy => {
                    busy = true;
                    if !report.out.is_empty() {
                        other_lines.extend_from_slice(&report.out);
                    }
                }
                ReportState::Error => {
                    error = true;
                    if !report.out.is_empty() {
                        other_lines.extend_from_slice(&report.out);
                    }
                }
                ReportState::None => {}
            }
            failed_start = failed_start || report.failed_start;
            if let Some(question) = report.question {
                questions.push(question);
            }
        }
        if news || error || (!running && !busy) || started.elapsed() >= limit_duration {
            let mut out = io::stdout().lock();
            if lines.is_empty() && other_lines.is_empty() {
                writeln!(
                    out,
                    "No session of {} is running or waiting to be reported.",
                    run.issue.id
                )?;
            } else {
                out.write_all(&lines)?;
                out.write_all(&other_lines)?;
            }
            if failed_start {
                let next = status::next_step(&run.issue, &run.loop_name);
                out.write_all(b"Next: ")?;
                out.write_all(&next)?;
                out.write_all(b"\n")?;
            } else if error {
                let mut next = b"Next: check the session files in ".to_vec();
                next.extend_from_slice(&path_bytes(&run.state().dir.join("sessions")));
                out.write_all(&next)?;
                out.write_all(b"\n")?;
            } else if busy {
                let mut next = b"Next: ".to_vec();
                next.extend_from_slice(&run.loop_name);
                next.extend_from_slice(b" session wait ");
                next.extend_from_slice(run.issue.id.as_bytes());
                out.write_all(&next)?;
                out.write_all(b"\n")?;
            } else if running && !news {
                let mut next = b"Next: ".to_vec();
                next.extend_from_slice(&run.loop_name);
                next.extend_from_slice(b" session wait ");
                next.extend_from_slice(run.issue.id.as_bytes());
                next.extend_from_slice(b" (the sessions still run)");
                out.write_all(&next)?;
                out.write_all(b"\n")?;
            }
            out.flush()?;
            drop(out);
            for question in &questions {
                crate::signal::question(signal_mode, &run.issue.id, question);
            }
            return Ok(0);
        }
        let remaining = limit_duration.saturating_sub(started.elapsed());
        let sleep_for = if busy {
            remaining.min(std::time::Duration::from_millis(50))
        } else {
            remaining.min(std::time::Duration::from_secs(2))
        };
        if !sleep_for.is_zero() {
            std::thread::sleep(sleep_for);
        }
    }
}

fn session_wait_limit_text(value: Option<&OsString>) -> String {
    value
        .map(|arg| String::from_utf8_lossy(arg.as_encoded_bytes()).into_owned())
        .filter(|arg| !arg.is_empty())
        .unwrap_or_else(|| {
            crate::engine::DEFAULT_WAIT_SECONDS_UNDER_TEN_MINUTE_AGENT_FOREGROUND_SHELL_LIMIT
                .to_string()
        })
}

fn session_answer(rest: &[OsString], here: &Path, self_path: &Path) -> io::Result<u8> {
    let usage = b"usage: blt-loop session answer ID QUESTION-FILE (the answer on standard input)";
    if rest.len() != 2 {
        return Ok(deny(usage, &[]));
    }
    if !issue::valid_id(rest[0].as_os_str()) {
        return Ok(deny(
            usage,
            &[b"Next: blt-loop session answer ID QUESTION-FILE".to_vec()],
        ));
    }
    let run = match Run::load(rest[0].as_os_str(), here, self_path) {
        Ok(run) => run,
        Err(code) => return Ok(code),
    };
    let arg = rest[1].as_encoded_bytes();
    let wanted = PathBuf::from(&rest[1])
        .strip_prefix(&run.issue.root)
        .map(|rel| path_bytes(rel).into_owned())
        .unwrap_or_else(|_| arg.to_vec());
    let mut found: Option<PathBuf> = None;
    for dir in run.state().session_dirs() {
        if value(&dir.join("info"), "question")
            .map(|q| q.into_bytes() == wanted)
            .unwrap_or(false)
        {
            found = Some(dir);
        }
    }
    let Some(found) = found else {
        return crate::refuse(
            format!(
                "no session of {} has the question file {}.",
                run.issue.id,
                String::from_utf8_lossy(arg)
            )
            .as_bytes(),
            None,
        );
    };
    let report_lock = match session_state::try_lock_session_report_until(
        &found,
        session_state::REPORT_LOCK_TIMEOUT,
    )? {
        Some(lock) => lock,
        None => {
            let message = format!(
                "the report of {} is busy.",
                run.state().session_name(&found)
            );
            let mut next = run.loop_name.clone();
            next.extend_from_slice(b" session wait ");
            next.extend_from_slice(run.issue.id.as_bytes());
            return crate::refuse(message.as_bytes(), Some(&next));
        }
    };
    let info = found.join("info");
    if run.state().session_running(&found) {
        let mut message = b"the session ".to_vec();
        message.extend_from_slice(run.state().session_name(&found).as_bytes());
        message.extend_from_slice(b" still runs; wait for it with ");
        message.extend_from_slice(&run.loop_name);
        message.extend_from_slice(b" session wait ");
        message.extend_from_slice(run.issue.id.as_bytes());
        return crate::refuse(&message, None);
    }
    if !run.state().question_pending(&run.issue.root, &found) {
        return crate::refuse(
            format!(
                "{} has no question without an answer.",
                String::from_utf8_lossy(&wanted)
            )
            .as_bytes(),
            None,
        );
    }
    let agent = value(&info, "agent").unwrap_or_default();
    let needs_sid = matches!(
        agent.as_str(),
        "codex" | "agy" | "opencode" | "devin" | "pi"
    );
    if needs_sid && value(&info, "sid").unwrap_or_default().is_empty() {
        let source = if agent == "devin" {
            "export file"
        } else {
            "log"
        };
        let message = format!(
            "the {agent} session id of {} is not in its {source}, so blt-loop cannot resume it.",
            run.state().session_name(&found)
        )
        .into_bytes();
        let mut next = b"show the log ".to_vec();
        next.extend_from_slice(&path_bytes(&found.join("log")));
        next.extend_from_slice(b" to the person");
        return crate::refuse(&message, Some(&next));
    }
    let mut answer = Vec::new();
    io::stdin().read_to_end(&mut answer)?;
    while answer.last() == Some(&b'\n') {
        answer.pop();
    }
    if answer.iter().all(|b| matches!(b, b' ' | b'\n' | b'\t')) {
        return crate::refuse(b"the answer on standard input is empty.", None);
    }
    let limits = run.state().session_limits();
    let _guard = if limits.is_empty() {
        None
    } else {
        let guard = session_state::project_lock(run.state())?;
        if !session_state::agent_has_room(run.state(), &limits, &agent) {
            drop(guard);
            let limit = limits.limit(&agent).unwrap_or_default();
            let message = format!(
                "the agent {agent} has no free session: its limit is {limit} in the project."
            );
            let mut next = b"wait for a session of ".to_vec();
            next.extend_from_slice(agent.as_bytes());
            next.extend_from_slice(b" to end, then run the same command again");
            return crate::refuse(message.as_bytes(), Some(&next));
        }
        Some(guard)
    };
    let session_lock = match session_state::lock_session_live(&found) {
        Ok(lock) => lock,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let message = format!(
                "the supervised file of {} is missing, so blt-loop cannot resume it.",
                run.state().session_name(&found)
            );
            let mut next = b"check the session files in ".to_vec();
            next.extend_from_slice(&path_bytes(&run.state().dir.join("sessions")));
            return crate::refuse(message.as_bytes(), Some(&next));
        }
        Err(error) => {
            let message = format!(
                "cannot open the supervised file of {} ({error}), so blt-loop cannot resume it.",
                run.state().session_name(&found)
            );
            let mut next = b"check the session files in ".to_vec();
            next.extend_from_slice(&path_bytes(&run.state().dir.join("sessions")));
            return crate::refuse(message.as_bytes(), Some(&next));
        }
    };
    if session_state::session_process_running(&found) {
        let mut message = b"the session ".to_vec();
        message.extend_from_slice(run.state().session_name(&found).as_bytes());
        message.extend_from_slice(b" still runs; wait for it with ");
        message.extend_from_slice(&run.loop_name);
        message.extend_from_slice(b" session wait ");
        message.extend_from_slice(run.issue.id.as_bytes());
        return crate::refuse(&message, None);
    }
    if !run.state().question_pending(&run.issue.root, &found) {
        return crate::refuse(
            format!(
                "{} has no question without an answer.",
                String::from_utf8_lossy(&wanted)
            )
            .as_bytes(),
            None,
        );
    }
    let question_path = run.issue.root.join(os_from_bytes(&wanted));
    let mut file = fs::OpenOptions::new().append(true).open(&question_path)?;
    file.write_all(b"\n## Answer\n\n")?;
    file.write_all(&answer)?;
    file.write_all(b"\n")?;
    let data = fs::read(&question_path).unwrap_or_default();
    fs::write(
        found.join("answered"),
        format!("{}\n", session_state::cksum(&data)),
    )?;
    let tmp = value(&info, "tmp").unwrap_or_default();
    if !tmp.is_empty() {
        let _ = fs::create_dir_all(os_from_bytes(tmp.as_bytes()));
    }
    for name in ["exit", "reported", "result"] {
        let _ = fs::remove_file(found.join(name));
    }
    let start = (|| -> io::Result<u32> {
        set_value(&info, "ended", "")?;
        set_value(&info, "part", &billet::clock::now_iso())?;
        let pid_file = found.join("pid");
        process::detach(
            &[
                OsString::from("session"),
                OsString::from("_run"),
                found.clone().into_os_string(),
                OsString::from("resume"),
            ],
            &run.issue.root,
            &pid_file,
            run.issue.blt_dir.as_deref(),
        )
    })();
    let pid = match start {
        Ok(pid) => pid,
        Err(error) => {
            let _ = session_state::write_exit_atomic(&found, b"1\n");
            let _ = set_value(&info, "ended", &billet::clock::now_iso());
            let _ = record_session(&run.issue.root, &run.issue.docs, &found, Some("1"));
            return Err(error);
        }
    };
    drop(session_lock);
    drop(report_lock);
    if run.state().run_value("engine").as_deref() == Some("1")
        && let Some(stop) = crate::engine::read_stop(run.state())
        && stop.is_question()
    {
        crate::engine::clear_stop(run.state());
    }
    let setting = Setting {
        agent: agent.clone(),
        model: value(&info, "model").unwrap_or_default(),
        effort: value(&info, "effort").unwrap_or_default(),
        peak: None,
    };
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Resumed: {} ({}), process group {pid}",
        run.state().session_name(&found),
        described(&setting)
    )?;
    out.write_all(b"Next: ")?;
    out.write_all(&run.loop_name)?;
    writeln!(out, " session wait {}", run.issue.id)?;
    out.flush()?;
    Ok(0)
}

fn stop_session_dir(issue: &Issue, dir: &Path) -> io::Result<Option<(String, String)>> {
    if !session_state::session_process_running(dir) {
        return Ok(None);
    }
    let pid_text = match fs::read(dir.join("pid")) {
        Ok(bytes) => String::from_utf8_lossy(&bytes)
            .trim_end_matches('\n')
            .to_string(),
        Err(_) => return Ok(None),
    };
    let Ok(pid) = pid_text.parse::<u32>() else {
        return Ok(None);
    };
    if pid <= 1 {
        return Ok(None);
    }
    process::stop_group(pid);
    if dir.join("exit").is_file() {
        return Ok(None);
    }
    session_state::write_exit_atomic(dir, b"stopped\n")?;
    set_value(&dir.join("info"), "ended", &billet::clock::now_iso())?;
    record_session(&issue.root, &issue.docs, dir, None)?;
    let info = dir.join("info");
    let role = value(&info, "role").unwrap_or_default();
    let round = value(&info, "round").unwrap_or_default();
    crate::stats::sync_issue_role(issue, &role, &round);
    let tmp = value(&info, "tmp").unwrap_or_default();
    if !tmp.is_empty() {
        let _ = fs::remove_dir_all(os_from_bytes(tmp.as_bytes()));
    }
    Ok(Some((role, round)))
}

pub(crate) fn stop_sessions_of(issue: &Issue) -> io::Result<Vec<(String, String)>> {
    let state = SessionState::new(issue);
    let mut stopped = Vec::new();
    for dir in state.session_dirs() {
        let _report_lock = match session_state::try_lock_session_report_until(
            &dir,
            session_state::REPORT_LOCK_TIMEOUT,
        ) {
            Ok(Some(lock)) => lock,
            Ok(None) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let _live_lock = match session_state::try_lock_session_live_shared(&dir) {
            Ok(live) => live,
            Err(_) => continue,
        };
        if let Some(entry) = stop_session_dir(issue, &dir)? {
            stopped.push(entry);
        }
    }
    Ok(stopped)
}

fn session_stop(rest: &[OsString], here: &Path, self_path: &Path) -> io::Result<u8> {
    if rest.len() != 1 {
        return Ok(deny(b"usage: blt-loop session stop ID", &[]));
    }
    if !issue::valid_id(rest[0].as_os_str()) {
        return Ok(deny(
            b"usage: blt-loop session stop ID",
            &[b"Next: blt-loop session stop ID".to_vec()],
        ));
    }
    let mut run = match Run::load(rest[0].as_os_str(), here, self_path) {
        Ok(run) => run,
        Err(code) => return Ok(code),
    };
    let needs_lock =
        run.state().run_value("engine").as_deref() == Some("1") && run.state().run_kind() != "one";
    let _lock = if needs_lock {
        Some(crate::engine::lock_issue(run.state())?)
    } else {
        None
    };
    if needs_lock {
        run.issue = match contract_role::reload(&run.issue, OsStr::new(&run.issue.id)) {
            Ok(issue) => issue,
            Err(code) => return Ok(code),
        };
    }
    let engine_run =
        run.state().run_value("engine").as_deref() == Some("1") && run.state().run_kind() != "one";
    let mut stopped = String::new();
    let mut locked = Vec::new();
    for dir in run.state().session_dirs() {
        match session_state::try_lock_session_report_until(&dir, session_state::REPORT_LOCK_TIMEOUT)
        {
            Ok(Some(lock)) => locked.push((dir, lock)),
            Ok(None) => {
                let message = format!("the report of {} is busy.", run.state().session_name(&dir));
                let mut next = run.loop_name.clone();
                next.extend_from_slice(b" session wait ");
                next.extend_from_slice(run.issue.id.as_bytes());
                return crate::refuse(message.as_bytes(), Some(&next));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
    let mut running = Vec::new();
    let mut idle_locks = Vec::new();
    for (dir, report_lock) in locked {
        let live = match session_state::try_lock_session_live_shared(&dir) {
            Ok(live) => live,
            Err(_error) if dir.join("exit").is_file() => {
                idle_locks.push(report_lock);
                continue;
            }
            Err(error) => {
                let message = format!(
                    "cannot check live lock of {} ({error}).",
                    run.state().session_name(&dir)
                );
                let mut next = b"check the session files in ".to_vec();
                next.extend_from_slice(&path_bytes(&run.state().dir.join("sessions")));
                return crate::refuse(message.as_bytes(), Some(&next));
            }
        };
        let process_running = session_state::session_process_running(&dir);
        if matches!(live, session_state::LiveLock::Held) && !process_running {
            if dir.join("exit").is_file() {
                idle_locks.push(report_lock);
                continue;
            }
            let message = format!(
                "the session {} is still starting and cannot be stopped yet.",
                run.state().session_name(&dir)
            );
            let mut next = b"wait for it with ".to_vec();
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" session wait ");
            next.extend_from_slice(run.issue.id.as_bytes());
            next.extend_from_slice(b", then run ");
            next.extend_from_slice(&run.loop_name);
            next.extend_from_slice(b" session stop ");
            next.extend_from_slice(run.issue.id.as_bytes());
            return crate::refuse(message.as_bytes(), Some(&next));
        }
        if process_running {
            running.push((dir, report_lock, live));
        } else {
            idle_locks.push(report_lock);
        }
    }
    if engine_run && run.state().run_state() == "running" {
        let mut round = String::new();
        for (dir, _, _) in &running {
            let value_round = value(&dir.join("info"), "round").unwrap_or_default();
            if !value_round.is_empty() {
                round = value_round;
            }
        }
        if round.is_empty() {
            round = format!("{:02}", run.issue.rounds);
        }
        let cruise_run_id = if run.state().run_kind() == "cruise" {
            run.state().run_value("run-id")
        } else {
            None
        };
        let info = crate::engine::StoppedInfo {
            kind: "stopped".to_string(),
            round,
            signer: if run.state().run_kind() == "cruise" {
                "navigator".to_string()
            } else {
                "supervisor".to_string()
            },
            answer: String::new(),
            reason: String::new(),
        };
        crate::engine::write_stopped(run.state(), &info)?;
        run.state().set_run_value("state", "stopped")?;
        crate::engine::clear_stop(run.state());
        crate::engine::clear_answer(run.state());
        let _ = crate::engine::progress_set(run.state(), "waiting-close", "");
        if run.state().run_kind() == "cruise" {
            crate::engine::remove_from_cruise_queue(
                &run.issue.root,
                &run.issue.id,
                cruise_run_id.as_deref(),
            )?;
        }
        let _ = crate::close_lock::release_run(&run.issue.root, &run.issue.id);
    }
    for (dir, _report_lock, _live_lock) in &running {
        if stop_session_dir(&run.issue, dir)?.is_some() {
            stopped.push(' ');
            stopped.push_str(&run.state().session_name(dir));
        }
    }
    drop(running);
    drop(idle_locks);
    if !engine_run && !run.state().settings().is_empty() && run.state().run_state() == "running" {
        run.state().set_run_value("state", "stopped")?;
    }
    let mut out = io::stdout().lock();
    if !stopped.is_empty() {
        writeln!(out, "Stopped:{stopped}")?;
    } else {
        writeln!(out, "No session of {} was running.", run.issue.id)?;
    }
    if run.state().run_kind() == "one" {
        writeln!(out, "The run of {} is stopped.", run.issue.id)?;
    } else if engine_run && run.state().run_kind() == "cruise" {
        let loop_cmd = String::from_utf8_lossy(&run.loop_name);
        writeln!(out, "The run of {} is stopped.", run.issue.id)?;
        writeln!(
            out,
            "Next: {loop_cmd} work {}, or {loop_cmd} navigate cruise {}",
            run.issue.id, run.issue.id
        )?;
    } else {
        let mut line = format!(
            "The run of {} is stopped; a new run starts with ",
            run.issue.id
        )
        .into_bytes();
        line.extend_from_slice(&run.loop_name);
        line.extend_from_slice(b" work ");
        line.extend_from_slice(run.issue.id.as_bytes());
        out.write_all(&line)?;
        out.write_all(b"\n")?;
    }
    out.flush()?;
    Ok(0)
}

fn session_probe(rest: &[OsString]) -> io::Result<u8> {
    if rest.len() != 3 {
        return Ok(deny(
            b"usage: blt-loop session probe AGENT MODEL EFFORT",
            &[],
        ));
    }
    let agent = String::from_utf8_lossy(rest[0].as_encoded_bytes()).into_owned();
    let setting = Setting {
        agent: agent.clone(),
        model: String::from_utf8_lossy(rest[1].as_encoded_bytes()).into_owned(),
        effort: String::from_utf8_lossy(rest[2].as_encoded_bytes()).into_owned(),
        peak: None,
    };
    if !matches!(
        agent.as_str(),
        "claude" | "codex" | "agy" | "opencode" | "devin" | "pi"
    ) {
        return crate::refuse(
            format!("unsupported agent \"{agent}\"; use claude, codex, agy, opencode, devin or pi")
                .as_bytes(),
            None,
        );
    }
    let described = described(&setting);
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if crate::on_path(&agent, Some(&cwd)).is_none() {
        println!("probe {described}: failed: {agent} is not on PATH");
        return Ok(1);
    }
    let tmp = match process::make_tmp() {
        Ok(dir) => dir,
        Err(_) => return crate::refuse(b"cannot make a temporary directory", None),
    };
    let sid = if matches!(agent.as_str(), "claude" | "pi") {
        process::new_uuid()?
    } else {
        String::new()
    };
    let dirs = vec![path_bytes(&tmp).into_owned()];
    let prompt =
        b"Run this shell command: printf '%s-%s' blt-loop probe-ok\nThen reply with its output only.";
    let args = process::agent_args(&setting, false, sid.as_bytes(), &dirs, b"", prompt, None);
    let result = process::launch_captured(&args, &tmp, &tmp);
    let _ = fs::remove_dir_all(&tmp);
    let result = result?;
    const OK: &[u8] = b"blt-loop-probe-ok";
    if result.code == 0 && result.output.windows(OK.len()).any(|part| part == OK) {
        println!("probe {described}: ok");
        return Ok(0);
    }
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "probe {described}: failed (exit code {}), the end of its output:",
        result.code
    )?;
    let mut output = result.output.as_slice();
    while output.last() == Some(&b'\n') {
        output = &output[..output.len() - 1];
    }
    if output.is_empty() {
        out.write_all(b"  \n")?;
    } else {
        for line in last_lines(output, 10) {
            out.write_all(b"  ")?;
            out.write_all(&line)?;
            out.write_all(b"\n")?;
        }
    }
    out.flush()?;
    Ok(1)
}

pub(crate) fn run(args: &[OsString], self_path: &Path) -> io::Result<u8> {
    let Some((form, rest)) = args.split_first() else {
        return Ok(deny(
            b"usage: blt-loop session start|one|wait|answer|stop|probe ...",
            &[],
        ));
    };
    let form_bytes = form.as_encoded_bytes();
    if !crate::help::session_form(form_bytes) {
        let mut message = b"unknown session form \"".to_vec();
        message.extend_from_slice(form_bytes);
        message.extend_from_slice(b"\"; use start, one, wait, answer, stop, or probe");
        return crate::refuse(&message, None);
    }
    if matches!(form_bytes, b"start" | b"one")
        && rest.len() >= 2
        && matches!(rest[1].as_encoded_bytes(), b"designer" | b"architect")
    {
        let old = String::from_utf8_lossy(rest[1].as_encoded_bytes()).into_owned();
        let mapped = issue::role_command(&old);
        let mut new_args = vec![form.clone(), rest[0].clone(), OsString::from(mapped)];
        new_args.extend(rest[2..].iter().cloned());
        return crate::renamed(&rest[1], b"session", &new_args, self_path);
    }
    match form_bytes {
        b"probe" => session_probe(rest),
        b"_run" => worker::session_run(rest),
        b"_commit" => close::session_commit(rest, self_path),
        b"start" | b"one" | b"wait" | b"answer" | b"stop" => {
            let here = match issue::working_dir_and_tools() {
                Ok(here) => here,
                Err(code) => return Ok(code),
            };
            match form_bytes {
                b"start" => session_start(rest, &here, self_path),
                b"one" => session_one(rest, &here, self_path),
                b"wait" => session_wait(rest, &here, self_path),
                b"answer" => session_answer(rest, &here, self_path),
                _ => session_stop(rest, &here, self_path),
            }
        }
        _ => {
            let mut message = b"unknown session form \"".to_vec();
            message.extend_from_slice(form_bytes);
            message.extend_from_slice(b"\"; use start, one, wait, answer, stop, or probe");
            crate::refuse(&message, None)
        }
    }
}

#[cfg(test)]
mod wait_tests {
    use super::session_wait_limit_text;

    const EXPECTED_DEFAULT_WAIT_SECONDS: u64 = 9 * 60;

    #[test]
    fn session_wait_uses_the_named_default_when_timeout_is_omitted() {
        assert_eq!(
            session_wait_limit_text(None),
            EXPECTED_DEFAULT_WAIT_SECONDS.to_string()
        );
    }
}

#[cfg(test)]
mod role_tests {
    use super::SessionRole;

    fn extract_session_one_roles(role_text: &str) -> Result<Vec<String>, String> {
        let issues = role_text
            .split("## Issues\n")
            .nth(1)
            .and_then(|rest| rest.split("\n## ").next())
            .ok_or("missing ## Issues section")?;
        let bullet = issues
            .split("\n- ")
            .find_map(|part| {
                let part = part.strip_prefix("- ").unwrap_or(part);
                part.starts_with("`{{LOOP}} session one ").then_some(part)
            })
            .ok_or("missing session one bullet")?;
        let bullet = bullet.split("\n\n").next().unwrap_or(bullet);
        let (_, tail) = bullet
            .split_once("(ROLE: ")
            .ok_or("missing (ROLE: ...) in session one bullet")?;
        let (raw_list, _) = tail
            .split_once(')')
            .ok_or("unclosed (ROLE: ...) in session one bullet")?;
        let mut names = Vec::new();
        for item in raw_list.split(", ") {
            let name = item
                .strip_prefix('`')
                .and_then(|s| s.strip_suffix('`'))
                .ok_or_else(|| format!("role name must be backticked: {item:?}"))?;
            if name.is_empty() || name.contains('`') || name.chars().any(char::is_whitespace) {
                return Err(format!("invalid role name: {name:?}"));
            }
            names.push(name.to_string());
        }
        Ok(names)
    }

    fn check_navigator_session_one_roles(role_text: &str) -> Result<(), String> {
        let listed = extract_session_one_roles(role_text)?;
        let expected: Vec<String> = SessionRole::ALL
            .iter()
            .map(|item| item.name().to_string())
            .collect();
        if listed != expected {
            return Err(format!(
                "navigator session one roles {listed:?} != {expected:?}"
            ));
        }
        Ok(())
    }

    #[test]
    fn navigator_lists_exact_session_one_roles() {
        check_navigator_session_one_roles(crate::navigate::ROLE).unwrap();
        assert_eq!(
            SessionRole::unknown_message("bogus"),
            "unknown role \"bogus\"; use design, arch, dev, audit, gate, or close"
        );
        for (old, new) in [
            (", `gate`, `close`)", ", `close`)"),
            ("`close`)", "`close`, `lead`)"),
            ("`close`)", "`closer`)"),
            (
                " (ROLE: `design`, `arch`, `dev`, `audit`, `gate`, `close`)",
                "",
            ),
        ] {
            let mutant = crate::navigate::ROLE.replacen(old, new, 1);
            assert_ne!(
                mutant,
                crate::navigate::ROLE,
                "mutant did not change text: {old}"
            );
            assert!(
                check_navigator_session_one_roles(&mutant).is_err(),
                "mutant unexpectedly passed: {old} -> {new}"
            );
        }
    }
}

#[cfg(test)]
mod write_dirs_tests {
    use super::key_writes_extra;

    #[test]
    fn only_the_developer_and_the_closer_write_extra_directories() {
        assert!(key_writes_extra("dev"));
        assert!(key_writes_extra("closer"));
        for key in [
            "designer",
            "architect",
            "contract-audit",
            "audit-1",
            "audit-2",
            "lead",
            "gate",
        ] {
            assert!(!key_writes_extra(key), "{key}");
        }
    }
}
