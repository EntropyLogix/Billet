#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    Design,
    Arch,
    Dev,
    Audit,
    Close,
    Accept,
    Contribute,
    Sync,
    Receive,
    Work,
    Answer,
    Archive,
    Config,
    Status,
    Stats,
    Report,
    Navigate,
    Flow,
    Fingerprint,
    Invoke,
    Session,
    Engine,
}

pub struct Command {
    pub path: &'static [&'static str],
    pub usage: &'static str,
    pub handler: Option<Handler>,
}

macro_rules! navigate_usage {
    () => {
        "usage: blt-loop navigate, or blt-loop navigate cruise [ID...] [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--parallel N] [--rounds N] [--allow-peak] [--wait [--wake MINUTES|off]] | blt-loop navigate cruise stop [ID...] | make | place DIR | commit | chapter NAME TEXT | use CHAPTER | topic [CHAPTER.]TOPIC [TEXT] | decide [CHAPTER.]TOPIC TEXT [--replaces N] | open [CHAPTER.]TOPIC TEXT | done [CHAPTER.]THREAD | show [CHAPTER.]TOPIC [--history] | show chapter CHAPTER [--history] | find TEXT [--full] | find -- TEXT [--full] | brainstorm [--history] | brainstorm [CHAPTER.]TOPIC [--save] | show brainstorm [CHAPTER.]TOPIC [DATE] | close brainstorm [CHAPTER.]TOPIC SUMMARY | reopen brainstorm [CHAPTER.]TOPIC [DATE] | remove brainstorm [CHAPTER.]TOPIC [DATE] | close chapter CHAPTER SUMMARY | close topic [CHAPTER.]TOPIC SUMMARY | close decision [CHAPTER.]TOPIC N | close thread [CHAPTER.]THREAD [RESULT] | reopen chapter CHAPTER | reopen topic [CHAPTER.]TOPIC | reopen decision [CHAPTER.]TOPIC N | reopen thread [CHAPTER.]THREAD | remove chapter CHAPTER | remove topic [CHAPTER.]TOPIC | remove decision [CHAPTER.]TOPIC N | remove thread [CHAPTER.]THREAD | move chapter FROM TO | move FROM.TOPIC TO | move decision [FROM.]TOPIC N [TO.]TOPIC | move thread [CHAPTER.]THREAD [CHAPTER.]TOPIC | rename chapter CHAPTER NEW | rename topic [CHAPTER.]TOPIC NEW | load [--full] [--today | --days N | --day YYYY-MM-DD | --all] | load --list | compact [YYYY-MM-DD] [--draft | --write | --drop] | shared DIR | shared --no | channel | channel DIR | channel --no | listen start|always | talk ask|free | say [--wake NAME[,NAME...]|all] [--] TEXT | inbox [--wait]"
    };
}

pub const NAVIGATE_USAGE: &str = navigate_usage!();

pub const COMMANDS: &[Command] = &[
    Command {
        path: &["dev"],
        usage: "usage: blt-loop dev ID",
        handler: Some(Handler::Dev),
    },
    Command {
        path: &["audit"],
        usage: "usage: blt-loop audit ID... or blt-loop audit ID [--extra [N]] or blt-loop audit ID --gate",
        handler: Some(Handler::Audit),
    },
    Command {
        path: &["design"],
        usage: "usage: blt-loop design ID",
        handler: Some(Handler::Design),
    },
    Command {
        path: &["arch"],
        usage: "usage: blt-loop arch ID",
        handler: Some(Handler::Arch),
    },
    Command {
        path: &["close"],
        usage: "usage: blt-loop close ID...",
        handler: Some(Handler::Close),
    },
    Command {
        path: &["accept"],
        usage: "usage: blt-loop accept ID --reason TEXT [--no-audit] [--by navigator]",
        handler: Some(Handler::Accept),
    },
    Command {
        path: &["contribute"],
        usage: "usage: blt-loop contribute ID [--force]",
        handler: Some(Handler::Contribute),
    },
    Command {
        path: &["sync"],
        usage: "usage: blt-loop sync",
        handler: Some(Handler::Sync),
    },
    Command {
        path: &["receive"],
        usage: "usage: blt-loop receive [N] [--no-audit|--audit-only]",
        handler: Some(Handler::Receive),
    },
    Command {
        path: &["work"],
        usage: "usage: blt-loop work ID [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--rounds N]",
        handler: Some(Handler::Work),
    },
    Command {
        path: &["answer"],
        usage: "usage: blt-loop answer ID ANSWER [KEY=VALUE...] --reason TEXT",
        handler: Some(Handler::Answer),
    },
    Command {
        path: &["archive"],
        usage: "usage: blt-loop archive ID... or blt-loop archive --finish ID...",
        handler: Some(Handler::Archive),
    },
    Command {
        path: &["config"],
        usage: "usage: blt-loop config [--show]",
        handler: Some(Handler::Config),
    },
    Command {
        path: &["status"],
        usage: "usage: blt-loop status [ID [ROUND]]",
        handler: Some(Handler::Status),
    },
    Command {
        path: &["stats"],
        usage: "usage: blt-loop stats [--by agent|role|issue] [--json]",
        handler: Some(Handler::Stats),
    },
    Command {
        path: &["report"],
        usage: "usage: blt-loop report ID",
        handler: Some(Handler::Report),
    },
    Command {
        path: &["navigate"],
        usage: navigate_usage!(),
        handler: Some(Handler::Navigate),
    },
    Command {
        path: &["flow"],
        usage: "usage: blt-loop flow",
        handler: Some(Handler::Flow),
    },
    Command {
        path: &["fingerprint"],
        usage: "usage: blt-loop fingerprint",
        handler: Some(Handler::Fingerprint),
    },
    Command {
        path: &["invoke"],
        usage: "usage: blt-loop invoke",
        handler: Some(Handler::Invoke),
    },
    Command {
        path: &["session"],
        usage: "usage: blt-loop session start|one|wait|answer|stop|probe ...",
        handler: Some(Handler::Session),
    },
    Command {
        path: &["_engine"],
        usage: "usage: blt-loop _engine work ID | blt-loop _engine cruise",
        handler: Some(Handler::Engine),
    },
    Command {
        path: &["navigate", "cruise"],
        usage: "usage: blt-loop navigate cruise [ID...] [--profile NAME] [--role ROLE=NAME[,NAME...]]... [--parallel N] [--rounds N] [--allow-peak] [--wait [--wake MINUTES|off]]",
        handler: None,
    },
    Command {
        path: &["navigate", "cruise", "stop"],
        usage: "usage: blt-loop navigate cruise stop [ID...]",
        handler: None,
    },
    Command {
        path: &["navigate", "make"],
        usage: "usage: blt-loop navigate make",
        handler: None,
    },
    Command {
        path: &["navigate", "place"],
        usage: "usage: blt-loop navigate place DIR",
        handler: None,
    },
    Command {
        path: &["navigate", "shared"],
        usage: "usage: blt-loop navigate shared DIR | blt-loop navigate shared --no",
        handler: None,
    },
    Command {
        path: &["navigate", "channel"],
        usage: "usage: blt-loop navigate channel | blt-loop navigate channel DIR | blt-loop navigate channel --no",
        handler: None,
    },
    Command {
        path: &["navigate", "listen"],
        usage: "usage: blt-loop navigate listen start|always",
        handler: None,
    },
    Command {
        path: &["navigate", "talk"],
        usage: "usage: blt-loop navigate talk ask|free",
        handler: None,
    },
    Command {
        path: &["navigate", "say"],
        usage: "usage: blt-loop navigate say [--wake NAME[,NAME...]|all] [--] TEXT",
        handler: None,
    },
    Command {
        path: &["navigate", "inbox"],
        usage: "usage: blt-loop navigate inbox [--wait]",
        handler: None,
    },
    Command {
        path: &["navigate", "commit"],
        usage: "usage: blt-loop navigate commit",
        handler: None,
    },
    Command {
        path: &["navigate", "chapter"],
        usage: "usage: blt-loop navigate chapter NAME TEXT",
        handler: None,
    },
    Command {
        path: &["navigate", "use"],
        usage: "usage: blt-loop navigate use CHAPTER",
        handler: None,
    },
    Command {
        path: &["navigate", "topic"],
        usage: "usage: blt-loop navigate topic [CHAPTER.]TOPIC [TEXT]",
        handler: None,
    },
    Command {
        path: &["navigate", "decide"],
        usage: "usage: blt-loop navigate decide [CHAPTER.]TOPIC TEXT [--replaces N]",
        handler: None,
    },
    Command {
        path: &["navigate", "open"],
        usage: "usage: blt-loop navigate open [CHAPTER.]TOPIC TEXT",
        handler: None,
    },
    Command {
        path: &["navigate", "done"],
        usage: "usage: blt-loop navigate done [CHAPTER.]THREAD",
        handler: None,
    },
    Command {
        path: &["navigate", "show"],
        usage: "usage: blt-loop navigate show [CHAPTER.]TOPIC [--history] | blt-loop navigate show chapter CHAPTER [--history]",
        handler: None,
    },
    Command {
        path: &["navigate", "show", "chapter"],
        usage: "usage: blt-loop navigate show chapter CHAPTER [--history]",
        handler: None,
    },
    Command {
        path: &["navigate", "find"],
        usage: "usage: blt-loop navigate find TEXT [--full] | blt-loop navigate find -- TEXT [--full]",
        handler: None,
    },
    Command {
        path: &["navigate", "brainstorm"],
        usage: "usage: blt-loop navigate brainstorm [--history] | blt-loop navigate brainstorm [CHAPTER.]TOPIC [--save]",
        handler: None,
    },
    Command {
        path: &["navigate", "show", "brainstorm"],
        usage: "usage: blt-loop navigate show brainstorm [CHAPTER.]TOPIC [DATE]",
        handler: None,
    },
    Command {
        path: &["navigate", "close", "brainstorm"],
        usage: "usage: blt-loop navigate close brainstorm [CHAPTER.]TOPIC SUMMARY",
        handler: None,
    },
    Command {
        path: &["navigate", "reopen", "brainstorm"],
        usage: "usage: blt-loop navigate reopen brainstorm [CHAPTER.]TOPIC [DATE]",
        handler: None,
    },
    Command {
        path: &["navigate", "remove", "brainstorm"],
        usage: "usage: blt-loop navigate remove brainstorm [CHAPTER.]TOPIC [DATE]",
        handler: None,
    },
    Command {
        path: &["navigate", "close"],
        usage: "usage: blt-loop navigate close chapter CHAPTER SUMMARY | blt-loop navigate close topic [CHAPTER.]TOPIC SUMMARY | blt-loop navigate close decision [CHAPTER.]TOPIC N | blt-loop navigate close thread [CHAPTER.]THREAD [RESULT]",
        handler: None,
    },
    Command {
        path: &["navigate", "close", "chapter"],
        usage: "usage: blt-loop navigate close chapter CHAPTER SUMMARY",
        handler: None,
    },
    Command {
        path: &["navigate", "close", "topic"],
        usage: "usage: blt-loop navigate close topic [CHAPTER.]TOPIC SUMMARY",
        handler: None,
    },
    Command {
        path: &["navigate", "close", "decision"],
        usage: "usage: blt-loop navigate close decision [CHAPTER.]TOPIC N",
        handler: None,
    },
    Command {
        path: &["navigate", "close", "thread"],
        usage: "usage: blt-loop navigate close thread [CHAPTER.]THREAD [RESULT]",
        handler: None,
    },
    Command {
        path: &["navigate", "reopen"],
        usage: "usage: blt-loop navigate reopen chapter CHAPTER | blt-loop navigate reopen topic [CHAPTER.]TOPIC | blt-loop navigate reopen decision [CHAPTER.]TOPIC N | blt-loop navigate reopen thread [CHAPTER.]THREAD",
        handler: None,
    },
    Command {
        path: &["navigate", "reopen", "chapter"],
        usage: "usage: blt-loop navigate reopen chapter CHAPTER",
        handler: None,
    },
    Command {
        path: &["navigate", "reopen", "topic"],
        usage: "usage: blt-loop navigate reopen topic [CHAPTER.]TOPIC",
        handler: None,
    },
    Command {
        path: &["navigate", "reopen", "decision"],
        usage: "usage: blt-loop navigate reopen decision [CHAPTER.]TOPIC N",
        handler: None,
    },
    Command {
        path: &["navigate", "reopen", "thread"],
        usage: "usage: blt-loop navigate reopen thread [CHAPTER.]THREAD",
        handler: None,
    },
    Command {
        path: &["navigate", "remove"],
        usage: "usage: blt-loop navigate remove chapter CHAPTER | blt-loop navigate remove topic [CHAPTER.]TOPIC | blt-loop navigate remove decision [CHAPTER.]TOPIC N | blt-loop navigate remove thread [CHAPTER.]THREAD",
        handler: None,
    },
    Command {
        path: &["navigate", "remove", "chapter"],
        usage: "usage: blt-loop navigate remove chapter CHAPTER",
        handler: None,
    },
    Command {
        path: &["navigate", "remove", "topic"],
        usage: "usage: blt-loop navigate remove topic [CHAPTER.]TOPIC",
        handler: None,
    },
    Command {
        path: &["navigate", "remove", "decision"],
        usage: "usage: blt-loop navigate remove decision [CHAPTER.]TOPIC N",
        handler: None,
    },
    Command {
        path: &["navigate", "remove", "thread"],
        usage: "usage: blt-loop navigate remove thread [CHAPTER.]THREAD",
        handler: None,
    },
    Command {
        path: &["navigate", "move", "chapter"],
        usage: "usage: blt-loop navigate move chapter FROM TO",
        handler: None,
    },
    Command {
        path: &["navigate", "move"],
        usage: "usage: blt-loop navigate move chapter FROM TO | blt-loop navigate move FROM.TOPIC TO | blt-loop navigate move decision [FROM.]TOPIC N [TO.]TOPIC | blt-loop navigate move thread [CHAPTER.]THREAD [CHAPTER.]TOPIC",
        handler: None,
    },
    Command {
        path: &["navigate", "move", "decision"],
        usage: "usage: blt-loop navigate move decision [FROM.]TOPIC N [TO.]TOPIC",
        handler: None,
    },
    Command {
        path: &["navigate", "move", "thread"],
        usage: "usage: blt-loop navigate move thread [CHAPTER.]THREAD [CHAPTER.]TOPIC",
        handler: None,
    },
    Command {
        path: &["navigate", "rename"],
        usage: "usage: blt-loop navigate rename chapter CHAPTER NEW | blt-loop navigate rename topic [CHAPTER.]TOPIC NEW",
        handler: None,
    },
    Command {
        path: &["navigate", "rename", "chapter"],
        usage: "usage: blt-loop navigate rename chapter CHAPTER NEW",
        handler: None,
    },
    Command {
        path: &["navigate", "rename", "topic"],
        usage: "usage: blt-loop navigate rename topic [CHAPTER.]TOPIC NEW",
        handler: None,
    },
    Command {
        path: &["navigate", "load"],
        usage: "usage: blt-loop navigate load [--full] [--today | --days N | --day YYYY-MM-DD | --all] | blt-loop navigate load --list\nload writes the day files again from the transcripts of all navigator sessions of the project, puts the talk of the chosen days in one file, and names that file to read. No option: all days. A day with a compact file is read through it; --full reads the day files. --list: each day with its size, and its compact size; adds no session and loads nothing. A session that is the navigator of another project is not added here.",
        handler: None,
    },
    Command {
        path: &["navigate", "compact"],
        usage: "usage: blt-loop navigate compact [YYYY-MM-DD] [--draft | --write | --drop]\ncompact leads a talk with the person to make a short form of the talk of one day (no day: today). No option: the role text, the draft table and the files to read. --draft: reads the whole draft on stdin, checks it and keeps it. --write: writes the compact file from the draft. --drop: removes the draft.",
        handler: None,
    },
    Command {
        path: &["hook", "compact"],
        usage: "usage: blt-loop hook compact\nClaude Code runs it as a SessionStart hook. It reads the hook input on stdin. After a compaction of a navigator session, it prints the last talk with the person and the command to load the talk: --days 1 when the newest day is 60 KB or more, else --days 2. Else it prints nothing. It writes no file.",
        handler: None,
    },
    Command {
        path: &["session", "start"],
        usage: "usage: blt-loop session start ID ROLE [--extra N] [--gate]",
        handler: None,
    },
    Command {
        path: &["session", "one"],
        usage: "usage: blt-loop session one ID ROLE [--extra [N]] [--gate] [--profile NAME] [--role ROLE=NAME[,NAME...]]...",
        handler: None,
    },
    Command {
        path: &["session", "wait"],
        usage: "usage: blt-loop session wait ID [--timeout SECONDS]",
        handler: None,
    },
    Command {
        path: &["session", "answer"],
        usage: "usage: blt-loop session answer ID QUESTION-FILE (the answer on standard input)",
        handler: None,
    },
    Command {
        path: &["session", "stop"],
        usage: "usage: blt-loop session stop ID",
        handler: None,
    },
    Command {
        path: &["session", "probe"],
        usage: "usage: blt-loop session probe AGENT MODEL EFFORT",
        handler: None,
    },
    Command {
        path: &["session", "_run"],
        usage: "usage: blt-loop session _run DIR MODE",
        handler: None,
    },
    Command {
        path: &["session", "_commit"],
        usage: "usage: blt-loop session _commit ID [PATH]",
        handler: None,
    },
];

fn segment_eq(path: &[&str], args: &[&[u8]]) -> bool {
    path.iter()
        .zip(args)
        .all(|(segment, arg)| segment.as_bytes() == *arg)
}

fn find_usage(args: &[&[u8]], len: usize) -> Option<&'static str> {
    COMMANDS
        .iter()
        .find(|command| command.path.len() == len && segment_eq(command.path, &args[..len]))
        .map(|command| command.usage)
}

pub fn top_level(name: &[u8]) -> Option<&'static Command> {
    COMMANDS.iter().find(|command| {
        command.path.len() == 1 && command.handler.is_some() && command.path[0].as_bytes() == name
    })
}

pub fn navigate_command(name: &[u8]) -> bool {
    COMMANDS.iter().any(|command| {
        command.path.len() >= 2
            && command.path[0] == "navigate"
            && command.path[1].as_bytes() == name
    })
}

pub fn session_form(name: &[u8]) -> bool {
    COMMANDS.iter().any(|command| {
        command.path.len() == 2
            && command.path[0] == "session"
            && command.path[1].as_bytes() == name
    })
}

pub fn wants_help(args: &[&[u8]]) -> bool {
    for arg in args {
        if *arg == b"--" {
            return false;
        }
        if *arg == b"-h" || *arg == b"--help" {
            return true;
        }
    }
    false
}

pub fn usage_for_hook() -> &'static str {
    COMMANDS
        .iter()
        .find(|command| command.path == ["hook", "compact"])
        .map_or("usage: blt-loop hook compact", |command| command.usage)
}

pub fn usage_for(args: &[&[u8]]) -> Option<&'static str> {
    let first = *args.first()?;
    top_level(first)?;
    let second = args.get(1).copied();
    let third = args.get(2).copied();
    let depth = if first == b"navigate" {
        match second {
            None => 1,
            Some(value) if value == b"cruise" => {
                if third == Some(b"stop") {
                    3
                } else {
                    2
                }
            }
            Some(value) if value == b"show" => {
                if third.is_some_and(|name| name == b"chapter" || name == b"brainstorm") {
                    3
                } else {
                    2
                }
            }
            Some(value) if value == b"close" || value == b"reopen" || value == b"remove" => {
                if third.is_some_and(|name| {
                    name == b"chapter"
                        || name == b"topic"
                        || name == b"decision"
                        || name == b"thread"
                        || name == b"brainstorm"
                }) {
                    3
                } else {
                    2
                }
            }
            Some(value) if value == b"move" => {
                if third.is_some_and(|name| {
                    name == b"chapter" || name == b"decision" || name == b"thread"
                }) {
                    3
                } else {
                    2
                }
            }
            Some(value) if value == b"rename" => {
                if third.is_some_and(|name| name == b"chapter" || name == b"topic") {
                    3
                } else {
                    2
                }
            }
            Some(_) => 2,
        }
    } else if first == b"session" {
        if second.is_some_and(|name| {
            name == b"start"
                || name == b"one"
                || name == b"wait"
                || name == b"answer"
                || name == b"stop"
                || name == b"probe"
                || name == b"_run"
                || name == b"_commit"
        }) {
            2
        } else {
            1
        }
    } else {
        1
    };
    for len in (1..=depth).rev() {
        if let Some(usage) = find_usage(args, len) {
            return Some(usage);
        }
    }
    None
}
