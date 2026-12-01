use crate::check;
use crate::commands::{self, ArgSpec, ArgType, Arity, CommandSpec};
use crate::config;
use crate::store::{self, Recovery};
use crate::text::TextKind;
use std::path::Path;

pub const SHELLS: &[&str] = &["bash", "zsh", "fish", "powershell"];

const GLOBAL_OPTIONS: &[&str] = &["--json", "--help", "-h", "--version"];
const HELP_OPTIONS: &[&str] = &["--help", "-h"];

pub fn script(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(BASH),
        "zsh" => Some(ZSH),
        "fish" => Some(FISH),
        "powershell" => Some(POWERSHELL),
        _ => None,
    }
}

const BASH: &str = r#"_blt() {
    local IFS=$' \t\n'
    local out line
    out=$(command blt __complete "$((COMP_CWORD - 1))" "${COMP_WORDS[@]:1}" 2>/dev/null)
    COMPREPLY=()
    while IFS= read -r line; do
        [ -n "$line" ] && COMPREPLY+=("$line")
    done <<< "$out"
}
complete -F _blt blt
"#;

const ZSH: &str = r#"#compdef blt
_blt() {
    local -a candidates
    candidates=(${(f)"$(command blt __complete "$((CURRENT - 2))" "${(@)words[2,-1]}" 2>/dev/null)"})
    compadd -a candidates
}
if (( ! $+functions[compdef] )); then
    autoload -Uz compinit && compinit
fi
compdef _blt blt
"#;

const FISH: &str = r#"function __blt_complete
    set -l tokens (commandline -opc)
    set -e tokens[1]
    set -l current (commandline -ct)
    command blt __complete (count $tokens) $tokens "$current" 2>/dev/null
end
complete -c blt -f -a '(__blt_complete)'
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -Native -CommandName blt -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $prior = @($commandAst.CommandElements | Select-Object -Skip 1 |
        Where-Object { $_.Extent.EndOffset -lt $cursorPosition } |
        ForEach-Object { $_.Extent.Text })
    & blt __complete $prior.Count @prior $wordToComplete 2>$null | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
    }
}
"#;

enum Slot {
    Nothing,
    Commands,
    HelpTopics,
    GlobalOptions,
    Options(&'static CommandSpec),
    Value(&'static ArgSpec),
}

pub fn candidates(args: &[String], cwd: &Path) -> String {
    let Some((index, words)) = args.split_first() else {
        return String::new();
    };
    let Ok(index) = index.parse::<usize>() else {
        return String::new();
    };
    let prior = &words[..index.min(words.len())];
    let current = words.get(index).map_or("", String::as_str);
    let values: Vec<String> = match slot(prior, current) {
        Slot::Nothing => Vec::new(),
        Slot::Commands => commands::command_names()
            .chain(["help"])
            .map(str::to_string)
            .collect(),
        Slot::HelpTopics => commands::command_names().map(str::to_string).collect(),
        Slot::GlobalOptions => GLOBAL_OPTIONS.iter().map(|o| o.to_string()).collect(),
        Slot::Options(spec) => commands::option_table(spec)
            .0
            .iter()
            .map(|(option, _, _)| *option)
            .chain(HELP_OPTIONS.iter().copied())
            .map(str::to_string)
            .collect(),
        Slot::Value(arg) => match arg.kind {
            ArgType::Enum(values) => values.iter().map(|v| v.to_string()).collect(),
            ArgType::Text(TextKind::Id) | ArgType::TextList(TextKind::Id) => issue_ids(cwd),
            _ => Vec::new(),
        },
    };
    values
        .into_iter()
        .filter(|value| value.starts_with(current))
        .map(|value| format!("{value}\n"))
        .collect()
}

fn slot(prior: &[String], current: &str) -> Slot {
    let mut i = 0;
    let command = loop {
        let Some(word) = prior.get(i) else {
            return if current.starts_with('-') {
                Slot::GlobalOptions
            } else {
                Slot::Commands
            };
        };
        match word.as_str() {
            "--json" => i += 1,
            "--" => {
                i += 1;
                match prior.get(i) {
                    Some(word) => break word.as_str(),
                    None => return Slot::Commands,
                }
            }
            "help" => {
                return if prior.len() == i + 1 {
                    Slot::HelpTopics
                } else {
                    Slot::Nothing
                };
            }
            _ => break word.as_str(),
        }
    };
    let Some(spec) = commands::command_for_name(command) else {
        return Slot::Nothing;
    };
    command_slot(spec, &prior[i + 1..], current)
}

fn command_slot(spec: &'static CommandSpec, prior: &[String], current: &str) -> Slot {
    let (table, _) = commands::option_table(spec);
    let positional: Vec<&'static ArgSpec> = spec.args.iter().filter(|a| a.positional).collect();
    let option_arg = |canon: &str| spec.args.iter().find(|a| a.name == canon);
    let is_option = |word: &str| word.len() > 1 && word.starts_with('-');
    let mut taken = 0usize;
    let mut literal = false;
    let mut pending: Option<(&'static ArgSpec, Arity, usize)> = None;
    for word in prior {
        if literal {
            taken += 1;
            continue;
        }
        if let Some((arg, arity, values)) = pending {
            match arity {
                Arity::One => {
                    pending = None;
                    continue;
                }
                Arity::Many if values == 0 || (word != "--" && !is_option(word)) => {
                    pending = Some((arg, arity, values + 1));
                    continue;
                }
                _ => pending = None,
            }
        }
        if word == "--" {
            literal = true;
            continue;
        }
        if is_option(word) {
            if HELP_OPTIONS.contains(&word.as_str()) {
                return Slot::Nothing;
            }
            pending = table
                .iter()
                .find(|(option, _, _)| *option == word.as_str())
                .and_then(|(_, arity, canon)| match arity {
                    Arity::Switch => None,
                    _ => option_arg(canon).map(|arg| (arg, *arity, 0)),
                });
            continue;
        }
        taken += 1;
    }
    if let Some((arg, arity, values)) = pending {
        let more_options = matches!(arity, Arity::Many) && values > 0 && current.starts_with('-');
        if !more_options {
            return Slot::Value(arg);
        }
    }
    if !literal && current.starts_with('-') {
        return Slot::Options(spec);
    }
    match positional.get(taken) {
        Some(arg) => Slot::Value(arg),
        None => Slot::Nothing,
    }
}

fn issue_ids(cwd: &Path) -> Vec<String> {
    let Ok(billet) = store::discover(cwd) else {
        return Vec::new();
    };
    let Ok(config) = config::load(&billet) else {
        return Vec::new();
    };
    let read = store::with_read(&billet, Recovery::ReportOnly, || {
        let snapshot = check::scan(&billet);
        let names = snapshot.names(&config.prefix);
        let mut ids: Vec<(Vec<u64>, String)> = snapshot
            .records
            .iter()
            .map(|record| names.name(&record.issue.id))
            .map(|name| (order(&name, &config.prefix), name))
            .collect();
        ids.sort();
        ids.dedup();
        ids.into_iter().map(|(_, name)| name).collect()
    });
    read.unwrap_or_default()
}

fn order(name: &str, prefix: &str) -> Vec<u64> {
    name.strip_prefix(prefix)
        .unwrap_or(name)
        .split('.')
        .map(|part| part.parse().unwrap_or(u64::MAX))
        .collect()
}
