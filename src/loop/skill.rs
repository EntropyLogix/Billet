use crate::paths;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;

const ALIAS_DESCRIPTION: &str =
    "description: \"Billet review loop alias: a call of /blt-loop with the same arguments.\"";
const ALIAS_READ: &str = "Read `../blt-loop/SKILL.md` and follow it.";

const CLAUDE_BUILTINS: &[&str] = &[
    "access",
    "add-dir",
    "advisor",
    "agents",
    "allowed-tools",
    "android",
    "app",
    "artifact-capabilities",
    "artifact-diagramming",
    "artifacts",
    "auto-mode-setup",
    "autocompact",
    "autofix-pr",
    "background",
    "bashes",
    "batch",
    "bg",
    "branch",
    "btw",
    "buddy",
    "bug",
    "cd",
    "changelog",
    "checkpoint",
    "checkup",
    "chrome",
    "claude-api",
    "claude-approvals",
    "claude-in-chrome",
    "clear",
    "code-review",
    "color",
    "compact",
    "config",
    "context",
    "continue",
    "copy",
    "cost",
    "dataviz",
    "debug",
    "deep-research",
    "design",
    "design-login",
    "design-sync",
    "desktop",
    "diff",
    "doctor",
    "effort",
    "eval-builder",
    "exit",
    "export",
    "fast",
    "feedback",
    "fewer-permission-prompts",
    "focus",
    "fork",
    "goal",
    "heapdump",
    "help",
    "hooks",
    "ide",
    "import",
    "init",
    "insights",
    "install-github-app",
    "install-slack-app",
    "ios",
    "keybindings",
    "list-agents",
    "login",
    "logout",
    "loop",
    "mcp",
    "memory",
    "mobile",
    "model",
    "motion",
    "new",
    "output-style",
    "passes",
    "peers",
    "permissions",
    "plan",
    "plugin",
    "plugin-authoring",
    "powerup",
    "pr-comments",
    "privacy-settings",
    "proactive",
    "quit",
    "radio",
    "rate-limit-options",
    "rc",
    "recap",
    "release-notes",
    "reload-plugins",
    "reload-skills",
    "remote-control",
    "remote-env",
    "rename",
    "reset",
    "restart",
    "resume",
    "review",
    "rewind",
    "routines",
    "run",
    "run-skill-generator",
    "sandbox",
    "schedule",
    "scroll-speed",
    "security-review",
    "settings",
    "setup-bedrock",
    "setup-vertex",
    "share",
    "ship",
    "simplify",
    "skill-doctor",
    "skills",
    "slides",
    "stats",
    "status",
    "statusline",
    "steward",
    "stickers",
    "stop",
    "subtask",
    "tags",
    "tasks",
    "team-onboarding",
    "teleport",
    "terminal-setup",
    "theme",
    "todos",
    "tp",
    "tui",
    "ultraplan",
    "ultrareview",
    "undo",
    "update",
    "update-config",
    "upgrade",
    "usage",
    "usage-credits",
    "verify",
    "vim",
    "voice",
    "web-setup",
    "whiteboard",
    "workflow-authoring",
    "workflows",
    "worktree",
];

const CODEX_BUILTINS: &[&str] = &[
    "agents",
    "approvals",
    "clear",
    "compact",
    "diff",
    "exit",
    "feedback",
    "help",
    "init",
    "login",
    "logout",
    "mcp",
    "mention",
    "model",
    "new",
    "plan",
    "quit",
    "resume",
    "review",
    "skills",
    "status",
    "undo",
];

const DEVIN_BUILTINS: &[&str] = &[
    "accept-edits",
    "add-dir",
    "archive",
    "ask",
    "autonomous",
    "btw",
    "bug",
    "bypass",
    "clear",
    "cloud",
    "code",
    "compact",
    "confetti",
    "config",
    "context",
    "continue",
    "copy",
    "dangerous",
    "debug",
    "exit",
    "export",
    "fast",
    "feedback",
    "fork",
    "fusion",
    "goal",
    "handoff",
    "help",
    "hooks",
    "login",
    "login-status",
    "logout",
    "ls",
    "mcp",
    "mode",
    "model",
    "mouse",
    "new",
    "normal",
    "open",
    "org",
    "pickup",
    "plan",
    "platform",
    "quit",
    "recap",
    "remove-dir",
    "rename",
    "rename-session",
    "repo",
    "resume",
    "revert",
    "rm-session",
    "session-stats",
    "share",
    "shortcuts",
    "smart",
    "ssh",
    "stats",
    "steps",
    "theme",
    "title",
    "undo-add-dir",
    "update",
    "upgrade",
    "usage",
    "vim",
    "workspace",
    "workspaces",
    "yolo",
    "list-sessions",
];

const ANTIGRAVITY_BUILTINS: &[&str] = &[
    "agents",
    "clear",
    "compact",
    "config",
    "context",
    "debug",
    "exit",
    "help",
    "memory",
    "mcp",
    "model",
    "modes",
    "permissions",
    "plan",
    "quit",
    "resume",
    "rewind",
    "status",
    "threads",
    "tools",
    "workflows",
];

const OPENCODE_BUILTINS: &[&str] = &[
    "acp",
    "agent",
    "api",
    "auth",
    "compact",
    "config",
    "continue",
    "debug",
    "editor",
    "exit",
    "help",
    "init",
    "mcp",
    "mini",
    "models",
    "new",
    "pair",
    "plugin",
    "redo",
    "run",
    "serve",
    "service",
    "session",
    "sessions",
    "share",
    "stats",
    "themes",
    "timeline",
    "undo",
    "uninstall",
    "unshare",
    "update",
    "upgrade",
];

#[derive(Clone, Copy, Default)]
struct Agents {
    claude: bool,
    codex: bool,
    agy: bool,
    opencode: bool,
    pi: bool,
}

impl Agents {
    fn all() -> Self {
        Self {
            claude: true,
            codex: true,
            agy: true,
            opencode: true,
            pi: true,
        }
    }

    fn parse(text: &str) -> Self {
        if text.split(',').any(|part| part == "all") {
            return Self::all();
        }
        let mut agents = Self::default();
        for part in text.split(',') {
            match part {
                "claude" => agents.claude = true,
                "codex" => agents.codex = true,
                "agy" => agents.agy = true,
                "opencode" => agents.opencode = true,
                "pi" => agents.pi = true,
                _ => {}
            }
        }
        agents
    }
}

#[derive(Default)]
struct Displays {
    claude: Option<OsString>,
    codex: Option<OsString>,
    agy_cli: Option<OsString>,
    agy_config: Option<OsString>,
    opencode: Option<OsString>,
    pi: Option<OsString>,
}

struct Options {
    home: PathBuf,
    claude_config: Option<PathBuf>,
    xdg_config: Option<PathBuf>,
    pi_agent: Option<PathBuf>,
    agents: Agents,
    alias: Option<OsString>,
    next: Option<String>,
    source: Option<PathBuf>,
    binary: Option<PathBuf>,
    binary_name: Option<String>,
    version: Option<String>,
    source_installer: Option<String>,
    bin_dir: Option<PathBuf>,
    displays: Displays,
}

impl Options {
    fn new() -> Self {
        Self {
            home: PathBuf::new(),
            claude_config: None,
            xdg_config: None,
            pi_agent: None,
            agents: Agents::all(),
            alias: None,
            next: None,
            source: None,
            binary: None,
            binary_name: None,
            version: None,
            source_installer: None,
            bin_dir: None,
            displays: Displays::default(),
        }
    }
}

fn option_value(arg: &OsStr, name: &str) -> Option<OsString> {
    let bytes = arg.as_encoded_bytes();
    let prefix = format!("--{name}=");
    let rest = bytes.strip_prefix(prefix.as_bytes())?;
    Some(crate::os_from_bytes(rest))
}

fn parse(args: &[OsString]) -> Option<(OsString, Options)> {
    let (mode, rest) = args.split_first()?;
    let mut opts = Options::new();
    for arg in rest {
        if let Some(value) = option_value(arg, "home") {
            opts.home = PathBuf::from(value);
        } else if let Some(value) = option_value(arg, "claude-config-dir") {
            opts.claude_config = (!value.is_empty()).then(|| PathBuf::from(value));
        } else if let Some(value) = option_value(arg, "xdg-config-home") {
            opts.xdg_config = (!value.is_empty()).then(|| PathBuf::from(value));
        } else if let Some(value) = option_value(arg, "pi-agent-dir") {
            opts.pi_agent = (!value.is_empty()).then(|| PathBuf::from(value));
        } else if let Some(value) = option_value(arg, "agents") {
            opts.agents = Agents::parse(&value.to_string_lossy());
        } else if let Some(value) = option_value(arg, "alias") {
            opts.alias = Some(value);
        } else if let Some(value) = option_value(arg, "alias-file") {
            let bytes = fs::read(PathBuf::from(value)).ok()?;
            opts.alias = Some(crate::os_from_bytes(&bytes));
        } else if let Some(value) = option_value(arg, "next") {
            opts.next = Some(value.to_string_lossy().into_owned());
        } else if let Some(value) = option_value(arg, "source") {
            opts.source = Some(PathBuf::from(value));
        } else if let Some(value) = option_value(arg, "binary") {
            opts.binary = Some(PathBuf::from(value));
        } else if let Some(value) = option_value(arg, "binary-name") {
            opts.binary_name = Some(value.to_string_lossy().into_owned());
        } else if let Some(value) = option_value(arg, "version") {
            opts.version = Some(value.to_string_lossy().into_owned());
        } else if let Some(value) = option_value(arg, "source-installer") {
            opts.source_installer = Some(value.to_string_lossy().into_owned());
        } else if let Some(value) = option_value(arg, "bin-dir") {
            opts.bin_dir = Some(PathBuf::from(value));
        } else if let Some(value) = option_value(arg, "display-claude") {
            opts.displays.claude = Some(value);
        } else if let Some(value) = option_value(arg, "display-codex") {
            opts.displays.codex = Some(value);
        } else if let Some(value) = option_value(arg, "display-antigravity-cli") {
            opts.displays.agy_cli = Some(value);
        } else if let Some(value) = option_value(arg, "display-antigravity-config") {
            opts.displays.agy_config = Some(value);
        } else if let Some(value) = option_value(arg, "display-opencode") {
            opts.displays.opencode = Some(value);
        } else {
            opts.displays.pi = Some(option_value(arg, "display-pi")?);
        }
    }
    if opts.home.as_os_str().is_empty() {
        return None;
    }
    Some((mode.clone(), opts))
}

fn emit_line(text: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(text.as_bytes())?;
    out.write_all(b"\n")
}

fn claude_skills(opts: &Options) -> PathBuf {
    opts.claude_config
        .clone()
        .unwrap_or_else(|| opts.home.join(".claude"))
        .join("skills")
}

fn codex_skills(opts: &Options) -> PathBuf {
    opts.home.join(".agents/skills")
}

fn agy_cli_skills(opts: &Options) -> PathBuf {
    opts.home.join(".gemini/antigravity-cli/skills")
}

fn agy_config_skills(opts: &Options) -> PathBuf {
    opts.home.join(".gemini/config/skills")
}

fn opencode_skills(opts: &Options) -> PathBuf {
    opts.xdg_config
        .clone()
        .unwrap_or_else(|| opts.home.join(".config"))
        .join("opencode/skills")
}

fn expand_home(path: &Path, home: &Path) -> PathBuf {
    let bytes = crate::path_bytes(path);
    if bytes.as_ref() == b"~" {
        return home.to_path_buf();
    }
    let rest = bytes.strip_prefix(b"~/").or_else(|| {
        if cfg!(windows) {
            bytes.strip_prefix(b"~\\")
        } else {
            None
        }
    });
    let Some(rest) = rest else {
        return path.to_path_buf();
    };
    let mut out = crate::path_bytes(home).into_owned();
    if !out.ends_with(b"/") {
        out.push(b'/');
    }
    out.extend_from_slice(rest);
    PathBuf::from(crate::os_from_bytes(&out))
}

fn pi_skills(opts: &Options) -> PathBuf {
    let base = match &opts.pi_agent {
        Some(path) => expand_home(path, &opts.home),
        None => opts.home.join(".pi/agent"),
    };
    let base = if base.is_absolute() {
        base
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&base))
            .unwrap_or(base)
    };
    base.join("skills")
}

fn valid_alias_name(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    if bytes.first() == Some(&b'-') || bytes.last() == Some(&b'-') {
        return false;
    }
    let mut previous_hyphen = false;
    for &byte in bytes {
        if byte == b'-' {
            if previous_hyphen {
                return false;
            }
            previous_hyphen = true;
        } else {
            if !(byte.is_ascii_lowercase() || byte.is_ascii_digit()) {
                return false;
            }
            previous_hyphen = false;
        }
    }
    true
}

fn is_our_alias(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if !meta.file_type().is_dir() {
        return false;
    }
    let skill = path.join("SKILL.md");
    if !fs::metadata(&skill).is_ok_and(|meta| meta.is_file()) {
        return false;
    }
    let Ok(bytes) = fs::read(&skill) else {
        return false;
    };
    let text = String::from_utf8_lossy(&bytes);
    if !text.split('\n').any(|line| line == ALIAS_DESCRIPTION) {
        return false;
    }
    if !text.split('\n').any(|line| line == ALIAS_READ) {
        return false;
    }
    let Some(name) = text
        .split('\n')
        .find_map(|line| line.strip_prefix("name: "))
    else {
        return false;
    };
    let Some(base) = path.file_name() else {
        return false;
    };
    base.to_str() == Some(name)
}

fn is_our_link(link: &Path) -> bool {
    let Ok(target) = fs::read_link(link) else {
        return false;
    };
    let text = target.to_string_lossy();
    text.ends_with("/skills/blt-loop/bin/loop") || text.ends_with("/skills/blt-loop/bin/loop.exe")
}

fn make_symlink(target: &Path, link: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, link)
    }
}

fn path_conflicts(path: &Path) -> bool {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(_) => true,
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return true;
            }
            if meta.file_type().is_dir() {
                match fs::symlink_metadata(path.join("SKILL.md")) {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => return false,
                    _ => return !is_our_alias(path),
                }
            }
            true
        }
    }
}

fn skill_file_name(dir: &Path) -> Option<String> {
    let bytes = fs::read(dir.join("SKILL.md")).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    plain_skill_name(&text)
}

fn plain_skill_name(text: &str) -> Option<String> {
    let mut lines = text
        .lines()
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    if lines.next()? != "---" {
        return None;
    }
    for line in lines {
        if line == "---" {
            break;
        }
        let Some(rest) = line.strip_prefix("name:") else {
            continue;
        };
        if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
            continue;
        }
        let value = rest.trim();
        let value = if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            &value[1..value.len() - 1]
        } else {
            value
        };
        let value = value.trim();
        return (!value.is_empty()).then(|| value.to_string());
    }
    None
}

fn skill_name_conflict(dir: &Path, alias: &str) -> Option<PathBuf> {
    let Ok(listed) = sorted_entries(dir) else {
        return None;
    };
    for (name, path) in listed {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_dir() || is_our_alias(&path) {
            continue;
        }
        if !path.join("SKILL.md").is_file() {
            continue;
        }
        if name.to_str() == Some(alias) || skill_file_name(&path).as_deref() == Some(alias) {
            return Some(path);
        }
    }
    None
}

fn validate_alias(opts: &Options) -> Result<(), String> {
    let Some(alias) = opts.alias.as_deref() else {
        return Ok(());
    };
    let bytes = alias.as_encoded_bytes();
    if !valid_alias_name(bytes) {
        return Err(
            "it is not a valid skill name; use lowercase letters, numbers, and single hyphens"
                .into(),
        );
    }
    if bytes == b"blt-loop" {
        return Err("it is the name of the blt-loop skill".into());
    }
    let Ok(name) = std::str::from_utf8(bytes) else {
        return Err(
            "it is not a valid skill name; use lowercase letters, numbers, and single hyphens"
                .into(),
        );
    };
    if opts.agents.claude && CLAUDE_BUILTINS.contains(&name) {
        return Err("it is a built-in command of Claude Code".into());
    }
    if opts.agents.codex {
        let codex = CODEX_BUILTINS.contains(&name);
        let devin = DEVIN_BUILTINS.contains(&name);
        if codex || devin {
            return Err(match (codex, devin) {
                (true, true) => "it is a built-in command of Codex or Devin",
                (true, false) => "it is a built-in command of Codex",
                (false, true) => "it is a built-in command of Devin",
                (false, false) => unreachable!(),
            }
            .into());
        }
    }
    if opts.agents.agy && ANTIGRAVITY_BUILTINS.contains(&name) {
        return Err("it is a built-in command of Google Antigravity".into());
    }
    if opts.agents.opencode && OPENCODE_BUILTINS.contains(&name) {
        return Err("it is a built-in command of OpenCode".into());
    }
    for entry in entries(opts) {
        let path = entry.root.join(alias);
        if path_conflicts(&path) {
            return Err(format!("it is another installed skill: {}", path.display()));
        }
        if let Some(path) = skill_name_conflict(&entry.root, name) {
            return Err(format!("it is another installed skill: {}", path.display()));
        }
    }
    Ok(())
}

fn alias_refusal(opts: &Options, reason: &str) -> io::Result<u8> {
    let alias = opts
        .alias
        .as_deref()
        .map(|alias| alias.to_string_lossy().into_owned())
        .unwrap_or_default();
    emit_line(&format!("refusing alias \"{alias}\": {reason}"))?;
    if let Some(next) = &opts.next {
        emit_line(&format!("Next: {next}"))?;
    }
    Ok(1)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OldSkill {
    None,
    Symlink,
    Dir,
}

#[derive(Clone)]
struct Entry {
    root: PathBuf,
    skill: PathBuf,
    display: &'static str,
}

fn entries(opts: &Options) -> Vec<Entry> {
    let mut list = Vec::new();
    if opts.agents.claude {
        let root = claude_skills(opts);
        list.push(Entry {
            skill: root.join("blt-loop"),
            root,
            display: "Claude Code",
        });
    }
    if opts.agents.codex {
        let root = codex_skills(opts);
        list.push(Entry {
            skill: root.join("blt-loop"),
            root,
            display: "Codex and Devin",
        });
    }
    if opts.agents.agy {
        let root = agy_cli_skills(opts);
        list.push(Entry {
            skill: root.join("blt-loop"),
            root,
            display: "Google Antigravity CLI",
        });
        let root = agy_config_skills(opts);
        list.push(Entry {
            skill: root.join("blt-loop"),
            root,
            display: "Antigravity 2.0",
        });
    }
    if opts.agents.opencode {
        let root = opencode_skills(opts);
        let skill = root.join("blt-loop");
        let shared = opts.home.join(".claude/skills/blt-loop/SKILL.md").is_file()
            || opts.home.join(".agents/skills/blt-loop/SKILL.md").is_file();
        if fs::symlink_metadata(&skill).is_ok() || !shared {
            list.push(Entry {
                skill,
                root,
                display: "OpenCode",
            });
        }
    }
    if opts.agents.pi {
        let root = pi_skills(opts);
        let skill = root.join("blt-loop");
        let shared = opts.home.join(".agents/skills/blt-loop/SKILL.md").is_file();
        if fs::symlink_metadata(&skill).is_ok() || !shared {
            list.push(Entry {
                skill,
                root,
                display: "Pi",
            });
        }
    }
    list
}

fn display_text(path: &Path) -> String {
    let text = path.to_string_lossy();
    #[cfg(windows)]
    {
        text.replace('\\', "/")
    }
    #[cfg(not(windows))]
    {
        text.into_owned()
    }
}

fn default_display(path: &Path, home: &Path) -> OsString {
    let path_text = display_text(path);
    let home_text = display_text(home);
    if path_text.len() > home_text.len()
        && path_text.as_bytes().starts_with(home_text.as_bytes())
        && path_text.as_bytes()[home_text.len()] == b'/'
    {
        return format!("~{}", &path_text[home_text.len()..]).into();
    }
    path_text.into()
}

fn display_bytes(value: Option<&OsString>, path: &Path, home: &Path) -> Vec<u8> {
    match value {
        Some(value) => value.as_encoded_bytes().to_vec(),
        None => default_display(path, home).as_encoded_bytes().to_vec(),
    }
}

fn replace_bytes(data: Vec<u8>, from: &[u8], to: &[u8]) -> Vec<u8> {
    if from.is_empty() || !data.windows(from.len()).any(|window| window == from) {
        return data;
    }
    let mut out = Vec::with_capacity(data.len());
    let mut index = 0;
    while index < data.len() {
        if data[index..].starts_with(from) {
            out.extend_from_slice(to);
            index += from.len();
        } else {
            out.push(data[index]);
            index += 1;
        }
    }
    out
}

fn allowed_tools(skill: &[u8]) -> Option<Vec<u8>> {
    for line in skill.split(|byte| *byte == b'\n') {
        if let Some(rest) = line.strip_prefix(b"allowed-tools: ") {
            if rest.iter().any(|byte| !byte.is_ascii_whitespace()) {
                return Some(line.to_vec());
            }
            return None;
        }
    }
    None
}

struct Source {
    skill: Vec<u8>,
    readme: Vec<u8>,
    openai: Vec<u8>,
    allowed_tools: Vec<u8>,
    binary: PathBuf,
    binary_name: String,
    version: String,
    source_installer: String,
}

fn load_source(opts: &Options) -> Result<Source, String> {
    let Some(source) = opts.source.as_deref() else {
        return Err("no source directory given".into());
    };
    let skill_path = source.join("SKILL.md");
    let skill = fs::read(&skill_path).map_err(|error| {
        format!(
            "cannot read source SKILL.md {}: {error}",
            skill_path.display()
        )
    })?;
    if skill.iter().all(|byte| byte.is_ascii_whitespace()) {
        return Err(format!(
            "source SKILL.md is empty: {}",
            skill_path.display()
        ));
    }
    let readme_path = source.join("README.md");
    let readme = fs::read(&readme_path).map_err(|error| {
        format!(
            "cannot read source README.md {}: {error}",
            readme_path.display()
        )
    })?;
    let openai_path = source.join("agents/openai.yaml");
    let openai = fs::read(&openai_path).map_err(|error| {
        format!(
            "cannot read source agents/openai.yaml {}: {error}",
            openai_path.display()
        )
    })?;
    let Some(binary) = opts.binary.clone() else {
        return Err("no blt-loop binary given".into());
    };
    let meta = fs::metadata(&binary)
        .map_err(|error| format!("cannot read blt-loop binary {}: {error}", binary.display()))?;
    if !meta.is_file() {
        return Err(format!(
            "blt-loop binary is not a file: {}",
            binary.display()
        ));
    }
    File::open(&binary)
        .map_err(|error| format!("cannot read blt-loop binary {}: {error}", binary.display()))?;
    let mut transformed = skill;
    transformed = replace_bytes(
        transformed,
        b"~/.claude/skills/blt-loop",
        &display_bytes(
            opts.displays.claude.as_ref(),
            &claude_skills(opts).join("blt-loop"),
            &opts.home,
        ),
    );
    transformed = replace_bytes(
        transformed,
        b"~/.agents/skills/blt-loop",
        &display_bytes(
            opts.displays.codex.as_ref(),
            &codex_skills(opts).join("blt-loop"),
            &opts.home,
        ),
    );
    transformed = replace_bytes(
        transformed,
        b"~/.gemini/antigravity-cli/skills/blt-loop",
        &display_bytes(
            opts.displays.agy_cli.as_ref(),
            &agy_cli_skills(opts).join("blt-loop"),
            &opts.home,
        ),
    );
    transformed = replace_bytes(
        transformed,
        b"~/.gemini/config/skills/blt-loop",
        &display_bytes(
            opts.displays.agy_config.as_ref(),
            &agy_config_skills(opts).join("blt-loop"),
            &opts.home,
        ),
    );
    transformed = replace_bytes(
        transformed,
        b"~/.config/opencode/skills/blt-loop",
        &display_bytes(
            opts.displays.opencode.as_ref(),
            &opencode_skills(opts).join("blt-loop"),
            &opts.home,
        ),
    );
    transformed = replace_bytes(
        transformed,
        b"~/.pi/agent/skills/blt-loop",
        &display_bytes(
            opts.displays.pi.as_ref(),
            &pi_skills(opts).join("blt-loop"),
            &opts.home,
        ),
    );
    let Some(allowed) = allowed_tools(&transformed) else {
        return Err(format!(
            "source SKILL.md has no allowed-tools line: {}",
            skill_path.display()
        ));
    };
    let binary_name = opts
        .binary_name
        .clone()
        .filter(|name| !name.is_empty())
        .or_else(|| {
            binary
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "loop".into());
    let version = opts
        .version
        .clone()
        .filter(|version| !version.is_empty())
        .unwrap_or_else(|| "unknown".into());
    let source_installer = opts
        .source_installer
        .clone()
        .unwrap_or_else(|| display_text(&source.join("install.sh")));
    Ok(Source {
        skill: transformed,
        readme,
        openai,
        allowed_tools: allowed,
        binary,
        binary_name,
        version,
        source_installer,
    })
}

fn alias_content(name: &OsStr, allowed: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"---\nname: ");
    out.extend_from_slice(name.as_encoded_bytes());
    out.push(b'\n');
    out.extend_from_slice(ALIAS_DESCRIPTION.as_bytes());
    out.push(b'\n');
    out.extend_from_slice(allowed);
    out.extend_from_slice(
        b"\n---\n\nA call of the alias is a call of `/blt-loop` with the same arguments.\n",
    );
    out.extend_from_slice(ALIAS_READ.as_bytes());
    out.extend_from_slice(
        b"\n\nArguments: $ARGUMENTS\nIf that shows a placeholder, use the text after the skill's command in the\nperson's message.\n",
    );
    out
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_: &Path, _: u32) -> io::Result<()> {
    Ok(())
}

fn write_file(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    fs::write(path, bytes)?;
    set_mode(path, mode)
}

fn inspect_skill(target: &Path, source: &Path) -> Result<OldSkill, String> {
    match fs::symlink_metadata(target) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(OldSkill::None),
        Err(error) => Err(format!("cannot check {}: {error}", target.display())),
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Ok(OldSkill::Symlink);
            }
            if meta.file_type().is_dir() {
                let target_canon = paths::canonical(target)
                    .map_err(|error| format!("cannot check {}: {error}", target.display()))?;
                let source_canon = paths::canonical(source)
                    .map_err(|error| format!("cannot check {}: {error}", source.display()))?;
                if target_canon == source_canon {
                    return Err(format!(
                        "refusing to remove {}: it is the source checkout",
                        target.display()
                    ));
                }
                if !(target.join("bin/loop").is_file() || target.join("bin/loop.exe").is_file()) {
                    return Err(format!(
                        "refusing to remove {}: it is not a blt-loop skill",
                        target.display()
                    ));
                }
                return Ok(OldSkill::Dir);
            }
            Err(format!(
                "refusing to remove {}: it is not a blt-loop skill",
                target.display()
            ))
        }
    }
}

fn sorted_entries(dir: &Path) -> io::Result<Vec<(OsString, PathBuf)>> {
    let mut entries: Vec<_> = fs::read_dir(dir)?
        .map(|entry| {
            let entry = entry?;
            Ok((entry.file_name(), entry.path()))
        })
        .collect::<io::Result<Vec<_>>>()?;
    entries.sort_by(|left, right| left.0.as_encoded_bytes().cmp(right.0.as_encoded_bytes()));
    Ok(entries)
}

struct Scan {
    old_aliases: Vec<(String, PathBuf)>,
    refresh: Vec<PathBuf>,
}

fn scan_aliases(opts: &Options, entry: &Entry) -> Result<Scan, String> {
    let mut scan = Scan {
        old_aliases: Vec::new(),
        refresh: Vec::new(),
    };
    if !entry.root.exists() {
        return Ok(scan);
    }
    let meta = fs::metadata(&entry.root)
        .map_err(|error| format!("cannot read {}: {error}", entry.root.display()))?;
    if !meta.is_dir() {
        return Err(format!("{} is not a skill directory", entry.root.display()));
    }
    let listed = sorted_entries(&entry.root)
        .map_err(|error| format!("cannot read {}: {error}", entry.root.display()))?;
    if let Some(alias) = opts.alias.as_deref() {
        for (name, path) in listed {
            let bytes = name.as_encoded_bytes();
            if bytes == b"blt-loop" || bytes == alias.as_encoded_bytes() {
                continue;
            }
            if is_our_alias(&path) {
                scan.old_aliases
                    .push((name.to_string_lossy().into_owned(), path));
            }
        }
    } else {
        for (name, path) in listed {
            if name.as_encoded_bytes() == b"blt-loop" {
                continue;
            }
            if is_our_alias(&path) {
                scan.refresh.push(path);
            }
        }
    }
    Ok(scan)
}

struct AliasSetPlan {
    name: OsString,
    target: PathBuf,
    staged: PathBuf,
}

struct RefreshPlan {
    target: PathBuf,
    staged: PathBuf,
}

struct RootPlan {
    entry: Entry,
    old_skill: OldSkill,
    staged_skill: PathBuf,
    alias_sets: Vec<AliasSetPlan>,
    refresh: Vec<RefreshPlan>,
    old_aliases: Vec<(String, PathBuf)>,
}

enum Undo {
    RemoveNewSkill(PathBuf),
    RestoreSkill { target: PathBuf, backup: PathBuf },
    RemoveNewAliasFile(PathBuf),
    RemoveNewAliasDir { dir: PathBuf, file: PathBuf },
    RestoreAliasFile { file: PathBuf, backup: PathBuf },
    RestoreOldAliasFile { file: PathBuf, backup: PathBuf },
    RemoveNewLink(PathBuf),
    RestoreLink { link: PathBuf, backup: PathBuf },
}

#[derive(Debug)]
enum CommitError {
    LateConflict(PathBuf),
    Io(io::Error),
}

impl From<io::Error> for CommitError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Default)]
struct Tx {
    created_dirs: Vec<PathBuf>,
    temps: Vec<PathBuf>,
    cleanup_files: Vec<PathBuf>,
    cleanup_old_skills: Vec<PathBuf>,
    cleanup_old_aliases: Vec<(PathBuf, PathBuf)>,
    undo: Vec<Undo>,
    messages: Vec<String>,
    counter: u64,
}

impl Tx {
    fn ensure_dir(&mut self, path: &Path) -> io::Result<()> {
        let mut missing = Vec::new();
        let mut current = Some(path);
        while let Some(dir) = current {
            match fs::metadata(dir) {
                Ok(meta) if meta.is_dir() => break,
                Ok(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        format!("{} is not a directory", dir.display()),
                    ));
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    missing.push(dir.to_path_buf());
                    current = dir.parent();
                }
                Err(error) => return Err(error),
            }
        }
        for dir in missing.into_iter().rev() {
            match fs::create_dir(&dir) {
                Ok(()) => self.created_dirs.push(dir),
                Err(error)
                    if error.kind() == io::ErrorKind::AlreadyExists
                        && fs::metadata(&dir).is_ok_and(|meta| meta.is_dir()) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn unique(&mut self, parent: &Path, prefix: &str) -> PathBuf {
        loop {
            let number = self.counter;
            self.counter += 1;
            let candidate = parent.join(format!("{prefix}-{}-{number}", process::id()));
            if fs::symlink_metadata(&candidate).is_err() {
                return candidate;
            }
        }
    }

    fn create_stage(&mut self, root: &Path) -> io::Result<PathBuf> {
        self.ensure_dir(root)?;
        loop {
            let number = self.counter;
            self.counter += 1;
            let path = root.join(format!(".blt-loop-stage-{}-{number}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => {
                    self.temps.push(path.clone());
                    return Ok(path);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
    }

    fn stage_skill(&mut self, root: &Path, source: &Source) -> io::Result<(PathBuf, PathBuf)> {
        let stage = self.create_stage(root)?;
        let skill = stage.join("skill");
        fs::create_dir(&skill)?;
        fs::create_dir(skill.join("bin"))?;
        fs::create_dir(skill.join("agents"))?;
        let binary = skill.join("bin").join(&source.binary_name);
        fs::copy(&source.binary, &binary)?;
        set_mode(&binary, 0o755)?;
        write_file(&skill.join("agents/openai.yaml"), &source.openai, 0o644)?;
        write_file(&skill.join("README.md"), &source.readme, 0o644)?;
        write_file(
            &skill.join("VERSION"),
            format!("{}\n", source.version).as_bytes(),
            0o644,
        )?;
        write_file(
            &skill.join("SOURCE"),
            format!("{}\n", source.source_installer).as_bytes(),
            0o644,
        )?;
        write_file(&skill.join("SKILL.md"), &source.skill, 0o644)?;
        Ok((stage, skill))
    }

    fn commit_skill(
        &mut self,
        target: &Path,
        old: OldSkill,
        staged: &Path,
    ) -> Result<(), CommitError> {
        match old {
            OldSkill::None => {
                if fs::symlink_metadata(target).is_ok() {
                    return Err(CommitError::Io(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        format!("{} appeared during install", target.display()),
                    )));
                }
                fs::rename(staged, target)?;
                self.undo.push(Undo::RemoveNewSkill(target.to_path_buf()));
            }
            OldSkill::Symlink | OldSkill::Dir => {
                let parent = target.parent().ok_or_else(|| {
                    CommitError::Io(io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("{} has no parent directory", target.display()),
                    ))
                })?;
                let backup = self.unique(parent, ".blt-loop-old");
                fs::rename(target, &backup)?;
                match fs::rename(staged, target) {
                    Ok(()) => {
                        self.undo.push(Undo::RestoreSkill {
                            target: target.to_path_buf(),
                            backup: backup.clone(),
                        });
                        self.cleanup_old_skills.push(backup);
                    }
                    Err(error) => {
                        let _ = fs::rename(&backup, target);
                        return Err(CommitError::Io(error));
                    }
                }
            }
        }
        Ok(())
    }

    fn replace_alias_file(&mut self, dir: &Path, staged: &Path) -> Result<(), CommitError> {
        let file = dir.join("SKILL.md");
        let backup = self.unique(dir, ".blt-loop-alias-old");
        fs::rename(&file, &backup)?;
        match fs::rename(staged, &file) {
            Ok(()) => {
                self.undo.push(Undo::RestoreAliasFile {
                    file,
                    backup: backup.clone(),
                });
                self.cleanup_files.push(backup);
            }
            Err(error) => {
                let _ = fs::rename(&backup, &file);
                return Err(CommitError::Io(error));
            }
        }
        Ok(())
    }

    fn write_alias_into_existing(&mut self, dir: &Path, staged: &Path) -> Result<(), CommitError> {
        let file = dir.join("SKILL.md");
        if fs::symlink_metadata(&file).is_ok() {
            return Err(CommitError::LateConflict(dir.to_path_buf()));
        }
        fs::rename(staged, &file)?;
        self.undo.push(Undo::RemoveNewAliasFile(file));
        Ok(())
    }

    fn commit_alias_set(&mut self, plan: &AliasSetPlan) -> Result<(), CommitError> {
        match fs::symlink_metadata(&plan.target) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match fs::create_dir(&plan.target) {
                    Ok(()) => {
                        let file = plan.target.join("SKILL.md");
                        match fs::rename(&plan.staged, &file) {
                            Ok(()) => {
                                self.undo.push(Undo::RemoveNewAliasDir {
                                    dir: plan.target.clone(),
                                    file,
                                });
                            }
                            Err(error) => {
                                let _ = fs::remove_dir(&plan.target);
                                return Err(CommitError::Io(error));
                            }
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                        if path_conflicts(&plan.target) {
                            return Err(CommitError::LateConflict(plan.target.clone()));
                        }
                        self.write_alias_into_existing(&plan.target, &plan.staged)?;
                    }
                    Err(error) => return Err(CommitError::Io(error)),
                }
            }
            Ok(meta) => {
                if is_our_alias(&plan.target) {
                    self.replace_alias_file(&plan.target, &plan.staged)?;
                } else if meta.file_type().is_dir()
                    && fs::symlink_metadata(plan.target.join("SKILL.md")).is_err()
                {
                    self.write_alias_into_existing(&plan.target, &plan.staged)?;
                } else {
                    return Err(CommitError::LateConflict(plan.target.clone()));
                }
            }
            Err(error) => return Err(CommitError::Io(error)),
        }
        Ok(())
    }

    fn commit_alias_refresh(&mut self, plan: &RefreshPlan) -> Result<(), CommitError> {
        if !is_our_alias(&plan.target) {
            return Ok(());
        }
        self.replace_alias_file(&plan.target, &plan.staged)
    }

    fn commit_old_alias(&mut self, path: &Path) -> Result<bool, CommitError> {
        if !is_our_alias(path) {
            return Ok(false);
        }
        let file = path.join("SKILL.md");
        let backup = self.unique(path, ".blt-loop-alias-old");
        fs::rename(&file, &backup)?;
        self.undo.push(Undo::RestoreOldAliasFile {
            file,
            backup: backup.clone(),
        });
        self.cleanup_old_aliases.push((backup, path.to_path_buf()));
        Ok(true)
    }

    fn commit_link(&mut self, opts: &Options) -> Result<(), CommitError> {
        let Some(bin_dir) = opts.bin_dir.as_deref() else {
            return Ok(());
        };
        let link = bin_dir.join("blt-loop");
        let old_exists = match fs::symlink_metadata(&link) {
            Ok(meta) => {
                if !meta.file_type().is_symlink() || !is_our_link(&link) {
                    return Err(CommitError::Io(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        format!(
                            "refusing to replace {}: it is not a blt-loop link",
                            link.display()
                        ),
                    )));
                }
                true
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => return Err(CommitError::Io(error)),
        };
        let mut target = None;
        for root in [
            claude_skills(opts),
            codex_skills(opts),
            agy_cli_skills(opts),
            agy_config_skills(opts),
            opencode_skills(opts),
            pi_skills(opts),
        ] {
            let skill = root.join("blt-loop");
            for candidate in [skill.join("bin/loop.exe"), skill.join("bin/loop")] {
                if candidate.is_file() {
                    target = Some(candidate);
                    break;
                }
            }
            if target.is_some() {
                break;
            }
        }
        let Some(target) = target else {
            if old_exists {
                let backup = self.unique(bin_dir, ".blt-loop-link-old");
                fs::rename(&link, &backup)?;
                self.undo.push(Undo::RestoreLink {
                    link: link.clone(),
                    backup: backup.clone(),
                });
                self.cleanup_files.push(backup);
                self.messages
                    .push(format!("removed the blt-loop command: {}", link.display()));
            }
            return Ok(());
        };
        self.ensure_dir(bin_dir)?;
        let temp = self.unique(bin_dir, ".blt-loop-link");
        make_symlink(&target, &temp)?;
        if old_exists {
            let backup = self.unique(bin_dir, ".blt-loop-link-old");
            if let Err(error) = fs::rename(&link, &backup) {
                let _ = fs::remove_file(&temp);
                return Err(CommitError::Io(error));
            }
            match fs::rename(&temp, &link) {
                Ok(()) => {
                    self.undo.push(Undo::RestoreLink {
                        link: link.clone(),
                        backup: backup.clone(),
                    });
                    self.cleanup_files.push(backup);
                }
                Err(error) => {
                    let _ = fs::rename(&backup, &link);
                    let _ = fs::remove_file(&temp);
                    return Err(CommitError::Io(error));
                }
            }
        } else if let Err(error) = fs::rename(&temp, &link) {
            let _ = fs::remove_file(&temp);
            return Err(CommitError::Io(error));
        } else {
            self.undo.push(Undo::RemoveNewLink(link.clone()));
        }
        self.messages.push(format!(
            "installed the blt-loop command: {}",
            link.display()
        ));
        let path = std::env::var_os("PATH").unwrap_or_default();
        if !std::env::split_paths(&path).any(|entry| entry == bin_dir) {
            self.messages.push(format!(
                "add {} to PATH so that blt-loop runs as a command",
                bin_dir.display()
            ));
        }
        Ok(())
    }

    fn rollback(&mut self) {
        self.messages.clear();
        while let Some(undo) = self.undo.pop() {
            match undo {
                Undo::RemoveNewSkill(target) => {
                    let _ = fs::remove_dir_all(&target);
                }
                Undo::RestoreSkill { target, backup } => {
                    let _ = fs::remove_dir_all(&target);
                    let _ = fs::rename(&backup, &target);
                }
                Undo::RemoveNewAliasFile(file) => {
                    let _ = fs::remove_file(&file);
                }
                Undo::RemoveNewAliasDir { dir, file } => {
                    let _ = fs::remove_file(&file);
                    let _ = fs::remove_dir(&dir);
                }
                Undo::RestoreAliasFile { file, backup } => {
                    let _ = fs::remove_file(&file);
                    let _ = fs::rename(&backup, &file);
                }
                Undo::RestoreOldAliasFile { file, backup } => {
                    let _ = fs::rename(&backup, &file);
                }
                Undo::RemoveNewLink(link) => {
                    let _ = fs::remove_file(&link);
                }
                Undo::RestoreLink { link, backup } => {
                    let _ = fs::remove_file(&link);
                    let _ = fs::rename(&backup, &link);
                }
            }
        }
        for temp in &self.temps {
            let _ = fs::remove_dir_all(temp);
        }
        for dir in self.created_dirs.iter().rev() {
            let _ = fs::remove_dir(dir);
        }
    }

    fn finalize(&mut self) {
        for temp in &self.temps {
            let _ = fs::remove_dir_all(temp);
        }
        for backup in &self.cleanup_old_skills {
            match fs::symlink_metadata(backup) {
                Ok(meta) if meta.file_type().is_dir() => {
                    let _ = fs::remove_dir_all(backup);
                }
                Ok(_) => {
                    let _ = fs::remove_file(backup);
                }
                Err(_) => {}
            }
        }
        for file in &self.cleanup_files {
            let _ = fs::remove_file(file);
        }
        for (backup, dir) in &self.cleanup_old_aliases {
            let _ = fs::remove_file(backup);
            let _ = fs::remove_dir(dir);
        }
    }
}

fn commit_failure(opts: &Options, error: CommitError) -> io::Result<u8> {
    match error {
        CommitError::LateConflict(path) => {
            let reason = format!("it is another installed skill: {}", path.display());
            alias_refusal(opts, &reason)
        }
        CommitError::Io(error) => {
            emit_line(&format!("refusing to install blt-loop: {error}"))?;
            Ok(1)
        }
    }
}

fn check(opts: &Options) -> io::Result<u8> {
    if opts.alias.is_some() {
        match validate_alias(opts) {
            Ok(()) => Ok(0),
            Err(reason) => alias_refusal(opts, &reason),
        }
    } else {
        Ok(0)
    }
}

fn install(opts: &Options) -> io::Result<u8> {
    let source = match load_source(opts) {
        Ok(source) => source,
        Err(reason) => {
            emit_line(&format!("refusing to install blt-loop: {reason}"))?;
            return Ok(1);
        }
    };
    if opts.alias.is_some()
        && let Err(reason) = validate_alias(opts)
    {
        return alias_refusal(opts, &reason);
    }
    let entries = entries(opts);
    let Some(source_dir) = opts.source.as_deref() else {
        emit_line("refusing to install blt-loop: no source directory given")?;
        return Ok(1);
    };
    let mut old_skills = Vec::new();
    for entry in &entries {
        match inspect_skill(&entry.skill, source_dir) {
            Ok(old) => old_skills.push(old),
            Err(reason) => {
                emit_line(&format!("refusing to install blt-loop: {reason}"))?;
                return Ok(1);
            }
        }
    }
    let mut scans = Vec::new();
    for entry in &entries {
        match scan_aliases(opts, entry) {
            Ok(scan) => scans.push(scan),
            Err(reason) => {
                emit_line(&format!("refusing to install blt-loop: {reason}"))?;
                return Ok(1);
            }
        }
    }
    let mut tx = Tx::default();
    let mut plans = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let (stage, staged_skill) = match tx.stage_skill(&entry.root, &source) {
            Ok(paths) => paths,
            Err(error) => {
                tx.rollback();
                emit_line(&format!(
                    "refusing to install blt-loop: cannot write new files: {error}"
                ))?;
                return Ok(1);
            }
        };
        let mut alias_sets = Vec::new();
        let mut refresh = Vec::new();
        if let Some(alias) = opts.alias.as_deref() {
            let content = alias_content(alias, &source.allowed_tools);
            let staged = stage.join("alias");
            if let Err(error) = write_file(&staged, &content, 0o644) {
                tx.rollback();
                emit_line(&format!(
                    "refusing to install blt-loop: cannot write new alias: {error}"
                ))?;
                return Ok(1);
            }
            alias_sets.push(AliasSetPlan {
                name: alias.to_os_string(),
                target: entry.root.join(alias),
                staged,
            });
        } else {
            for (number, target) in scans[index].refresh.iter().enumerate() {
                let Some(name) = target.file_name() else {
                    continue;
                };
                let content = alias_content(name, &source.allowed_tools);
                let staged = stage.join(format!("refresh-{number}"));
                if let Err(error) = write_file(&staged, &content, 0o644) {
                    tx.rollback();
                    emit_line(&format!(
                        "refusing to install blt-loop: cannot write new alias: {error}"
                    ))?;
                    return Ok(1);
                }
                refresh.push(RefreshPlan {
                    target: target.clone(),
                    staged,
                });
            }
        }
        let scan = &scans[index];
        plans.push(RootPlan {
            entry: entry.clone(),
            old_skill: old_skills[index],
            staged_skill,
            alias_sets,
            refresh,
            old_aliases: scan.old_aliases.clone(),
        });
    }
    if let Err(error) = commit_plans(&mut tx, &plans).and_then(|()| tx.commit_link(opts)) {
        tx.rollback();
        return commit_failure(opts, error);
    }
    tx.finalize();
    for message in &tx.messages {
        emit_line(message)?;
    }
    if opts.agents.claude
        && let Some(message) = add_compact_hook(opts)
    {
        emit_line(&message)?;
    }
    Ok(0)
}

const COMPACT_HOOK: billet::HookSpec = billet::HookSpec {
    command: "blt-loop hook compact",
    timeout: 10,
    matcher: Some("compact"),
};

fn claude_settings(opts: &Options) -> PathBuf {
    opts.claude_config
        .clone()
        .unwrap_or_else(|| opts.home.join(".claude"))
        .join("settings.json")
}

fn add_compact_hook(opts: &Options) -> Option<String> {
    let path = claude_settings(opts);
    let kept = |reason: &str| {
        Some(format!(
            "compact hook not added to {}: {reason}; the file stays as it is",
            path.display()
        ))
    };
    let text = match fs::read(&path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => return kept("not UTF-8"),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return kept(&error.to_string()),
    };
    let new = match billet::session_start_update(&text, &COMPACT_HOOK) {
        Ok(Some(new)) => new,
        Ok(None) => return None,
        Err(reason) => return kept(&reason),
    };
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return kept(&error.to_string());
    }
    match billet::store::atomic_write(&path, new.as_bytes()) {
        Ok(()) => Some(format!("added compact hook to {}", path.display())),
        Err(reason) => kept(&reason),
    }
}

fn commit_plans(tx: &mut Tx, plans: &[RootPlan]) -> Result<(), CommitError> {
    for plan in plans {
        tx.commit_skill(&plan.entry.skill, plan.old_skill, &plan.staged_skill)?;
        tx.messages.push(format!(
            "installed blt-loop for {}: {}",
            plan.entry.display,
            plan.entry.skill.display()
        ));
        for set in &plan.alias_sets {
            tx.commit_alias_set(set)?;
            for (name, path) in &plan.old_aliases {
                if tx.commit_old_alias(path)? {
                    tx.messages.push(format!(
                        "removed old alias {name} for {}: {}",
                        plan.entry.display,
                        path.display()
                    ));
                }
            }
            tx.messages.push(format!(
                "installed alias {} for {}: {}",
                set.name.to_string_lossy(),
                plan.entry.display,
                set.target.display()
            ));
        }
        for refresh in &plan.refresh {
            tx.commit_alias_refresh(refresh)?;
        }
    }
    Ok(())
}

fn remove_aliases(cfg: &Options) -> io::Result<u8> {
    for entry in entries(cfg) {
        if !entry.root.is_dir() {
            continue;
        }
        let listed = match sorted_entries(&entry.root) {
            Ok(listed) => listed,
            Err(error) => {
                emit_line(&format!("cannot read {}: {error}", entry.root.display()))?;
                return Ok(1);
            }
        };
        for (name, path) in listed {
            if name.as_encoded_bytes() == b"blt-loop" || !is_our_alias(&path) {
                continue;
            }
            let file = path.join("SKILL.md");
            if let Err(error) = fs::remove_file(&file)
                && error.kind() != io::ErrorKind::NotFound
            {
                emit_line(&format!("cannot remove alias {}: {error}", path.display()))?;
                return Ok(1);
            }
            let _ = fs::remove_dir(&path);
            emit_line(&format!(
                "removed alias {} for {}: {}",
                name.to_string_lossy(),
                entry.display,
                path.display()
            ))?;
        }
    }
    Ok(0)
}

enum Removal {
    None,
    Symlink,
    Dir,
    Skip,
}

fn inspect_removal(target: &Path, source: &Path) -> Result<Removal, String> {
    match fs::symlink_metadata(target) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Removal::None),
        Err(error) => Err(format!("cannot check {}: {error}", target.display())),
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Ok(Removal::Symlink);
            }
            if meta.file_type().is_dir() {
                let target_canon = paths::canonical(target)
                    .map_err(|error| format!("cannot check {}: {error}", target.display()))?;
                let source_canon = paths::canonical(source)
                    .map_err(|error| format!("cannot check {}: {error}", source.display()))?;
                if target_canon == source_canon {
                    return Err(format!(
                        "refusing to remove {}: it is the source checkout",
                        target.display()
                    ));
                }
                if !(target.join("bin/loop").is_file() || target.join("bin/loop.exe").is_file()) {
                    return Err(format!(
                        "refusing to remove {}: it is not a blt-loop skill",
                        target.display()
                    ));
                }
                return Ok(Removal::Dir);
            }
            Ok(Removal::Skip)
        }
    }
}

fn uninstall(cfg: &Options) -> io::Result<u8> {
    if cfg.alias.is_some()
        && let Err(reason) = validate_alias(cfg)
    {
        return alias_refusal(cfg, &reason);
    }
    let entries = entries(cfg);
    let source = cfg.source.clone().unwrap_or_else(|| PathBuf::from("."));
    let mut removals = Vec::new();
    for entry in &entries {
        match inspect_removal(&entry.skill, &source) {
            Ok(removal) => removals.push(removal),
            Err(reason) => {
                emit_line(&reason)?;
                return Ok(1);
            }
        }
    }
    for (index, entry) in entries.iter().enumerate() {
        match removals[index] {
            Removal::Symlink => {
                if let Err(error) = fs::remove_file(&entry.skill)
                    && error.kind() != io::ErrorKind::NotFound
                {
                    emit_line(&format!("cannot remove {}: {error}", entry.skill.display()))?;
                    return Ok(1);
                }
            }
            Removal::Dir => {
                if let Err(error) = fs::remove_dir_all(&entry.skill)
                    && error.kind() != io::ErrorKind::NotFound
                {
                    emit_line(&format!("cannot remove {}: {error}", entry.skill.display()))?;
                    return Ok(1);
                }
            }
            Removal::None | Removal::Skip => {}
        }
        emit_line(&format!(
            "removed blt-loop for {}: {}",
            entry.display,
            entry.skill.display()
        ))?;
        if !entry.root.is_dir() {
            continue;
        }
        let listed = match sorted_entries(&entry.root) {
            Ok(listed) => listed,
            Err(error) => {
                emit_line(&format!("cannot read {}: {error}", entry.root.display()))?;
                return Ok(1);
            }
        };
        for (name, path) in listed {
            if name.as_encoded_bytes() == b"blt-loop" || !is_our_alias(&path) {
                continue;
            }
            let file = path.join("SKILL.md");
            if let Err(error) = fs::remove_file(&file)
                && error.kind() != io::ErrorKind::NotFound
            {
                emit_line(&format!("cannot remove alias {}: {error}", path.display()))?;
                return Ok(1);
            }
            let _ = fs::remove_dir(&path);
            emit_line(&format!(
                "removed alias {} for {}: {}",
                name.to_string_lossy(),
                entry.display,
                path.display()
            ))?;
        }
    }
    Ok(0)
}

pub(crate) fn run(args: &[OsString]) -> io::Result<u8> {
    let Some((mode, opts)) = parse(args) else {
        return Ok(2);
    };
    match mode.as_encoded_bytes() {
        b"check" => check(&opts),
        b"install" => install(&opts),
        b"remove-alias" => remove_aliases(&opts),
        b"uninstall" => uninstall(&opts),
        _ => Ok(2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    struct TestDir(PathBuf);

    impl Drop for TestDir {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
    }

    fn test_dir(name: &str) -> TestDir {
        let base = env::temp_dir().join("billet-loop-skill-tests");
        fs::create_dir_all(&base).unwrap();
        loop {
            let number = N.fetch_add(1, Ordering::SeqCst);
            let path = base.join(format!("{name}-{}-{number}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return TestDir(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create {}: {error}", path.display()),
            }
        }
    }

    fn fixture(root: &Path, alias: &str) -> (Options, Source) {
        let loop_dir = root.join("source/loop");
        fs::create_dir_all(loop_dir.join("agents")).unwrap();
        let bin_dir = loop_dir.join("bin");
        fs::create_dir_all(&bin_dir).unwrap();
        let binary = bin_dir.join("loop");
        fs::write(&binary, b"binary").unwrap();
        let skill = "---\nname: blt-loop\nallowed-tools: Bash(blt-loop:*)\n---\n";
        fs::write(loop_dir.join("SKILL.md"), skill).unwrap();
        fs::write(loop_dir.join("README.md"), "readme\n").unwrap();
        fs::write(loop_dir.join("agents/openai.yaml"), "openai\n").unwrap();
        let mut opts = Options::new();
        opts.home = root.join("home");
        opts.agents = Agents::all();
        opts.source = Some(loop_dir);
        opts.binary = Some(binary);
        opts.binary_name = Some("loop".into());
        opts.version = Some("1.0.0".into());
        opts.alias = Some(alias.into());
        opts.next = Some("loop/install.sh --alias NAME".into());
        let source = load_source(&opts).unwrap();
        (opts, source)
    }

    fn prepare(opts: &Options, source: &Source, tx: &mut Tx) -> Vec<RootPlan> {
        let entries = entries(opts);
        let mut old_skills = Vec::new();
        let mut scans = Vec::new();
        for entry in &entries {
            old_skills.push(inspect_skill(&entry.skill, opts.source.as_ref().unwrap()).unwrap());
            scans.push(scan_aliases(opts, entry).unwrap());
        }
        let mut plans = Vec::new();
        for (index, entry) in entries.iter().enumerate() {
            let (stage, staged_skill) = tx.stage_skill(&entry.root, source).unwrap();
            let alias = opts.alias.as_deref().unwrap();
            let staged = stage.join("alias");
            write_file(&staged, &alias_content(alias, &source.allowed_tools), 0o644).unwrap();
            plans.push(RootPlan {
                entry: entry.clone(),
                old_skill: old_skills[index],
                staged_skill,
                alias_sets: vec![AliasSetPlan {
                    name: alias.to_os_string(),
                    target: entry.root.join(alias),
                    staged,
                }],
                refresh: Vec::new(),
                old_aliases: scans[index].old_aliases.clone(),
            });
        }
        plans
    }

    #[test]
    fn valid_alias_names_match_the_installer_rule() {
        assert!(valid_alias_name(b"bl"));
        assert!(valid_alias_name(b"a-1"));
        assert!(!valid_alias_name(b""));
        assert!(!valid_alias_name(b"Bad"));
        assert!(!valid_alias_name(b"-bl"));
        assert!(!valid_alias_name(b"bl-"));
        assert!(!valid_alias_name(b"a--b"));
        assert!(!valid_alias_name(b"bl_x"));
        assert!(!valid_alias_name(b"a.b"));
        assert!(!valid_alias_name(&[b'a'; 65]));
    }

    #[test]
    fn a_late_conflict_restores_earlier_roots_and_keeps_the_foreign_file() {
        let dir = test_dir("late-conflict");
        let (mut opts, mut source) = fixture(&dir.0, "bl");
        let mut tx = Tx::default();
        let plans = prepare(&opts, &source, &mut tx);
        commit_plans(&mut tx, &plans).unwrap();
        tx.finalize();
        let old_skill = fs::read(opts.home.join(".claude/skills/blt-loop/SKILL.md")).unwrap();
        let old_alias = fs::read(opts.home.join(".claude/skills/bl/SKILL.md")).unwrap();
        opts.alias = Some("short".into());
        source = load_source(&opts).unwrap();
        let mut tx = Tx::default();
        let plans = prepare(&opts, &source, &mut tx);
        let foreign = opts.home.join(".agents/skills/short");
        fs::create_dir_all(&foreign).unwrap();
        fs::write(foreign.join("SKILL.md"), "foreign\n").unwrap();
        let error = commit_plans(&mut tx, &plans).unwrap_err();
        assert!(matches!(error, CommitError::LateConflict(_)));
        tx.rollback();
        assert_eq!(
            fs::read(opts.home.join(".claude/skills/blt-loop/SKILL.md")).unwrap(),
            old_skill
        );
        assert_eq!(
            fs::read(opts.home.join(".claude/skills/bl/SKILL.md")).unwrap(),
            old_alias
        );
        assert!(!opts.home.join(".claude/skills/short").exists());
        assert_eq!(
            fs::read_to_string(foreign.join("SKILL.md")).unwrap(),
            "foreign\n"
        );
        assert!(opts.home.join(".agents/skills/blt-loop/SKILL.md").is_file());
        assert_eq!(
            fs::read(opts.home.join(".agents/skills/bl/SKILL.md")).unwrap(),
            old_alias
        );
    }
}
