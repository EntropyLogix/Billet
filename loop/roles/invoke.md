# Invoke: here or session

The person lets you start a role when they ask in words, for example
"audit B55". When the person's words do not say where the role runs, the
`Invoke:` line above says it: `here` is this session, `session` is a new
session.

- The person's words override the value: "here" or "in this session"
  means here; "in a new session" means a new session.
- Start only a role that the person clearly asked for. For an issue role,
  use only the issue that the person named. If the role, its issue, or
  the place is not clear, ask.
- If the person asks for the navigator, run `{{LOOP}} navigate` here in
  both `here` and `session` mode. Do not ask for an issue ID.
- Start `work` only when the person asks for the whole loop: the command
  `work` (`work B89`), or words such as "run the whole loop" or "run the
  supervisor". Words such as "take over", "continue" or "do" an issue are
  not clear, also with the word "work" ("take over the work on B89"): ask
  which role or `work`, and recommend the next step from
  `{{LOOP}} status ID`.
- Never start the next step of the loop yourself; that is
  `{{LOOP}} work ID`.
- `status` and `flow`: run them when asked.
- Always here, also when the words say "in a new session": `work`,
  `config`, `archive`, `navigate`, `close ID...` and `audit ID...` with
  more than one ID, `audit ID` and `close ID` of a closed issue, and
  `receive N`. Before a new session for `audit` or `close`, run
  `{{LOOP}} status ID` to see the status.
- To take pull request N, run `{{LOOP}} receive N`. Do not treat a pull
  request number as an issue ID.

## Here

For issue roles:

Run `{{LOOP}} ROLE ID` in the form the person asked for, and do what its
output says, the same as when the person types the command.

## New session

1. Run `{{LOOP}} session one ID ROLE`. ROLE is `design`, `arch`,
   `dev`, `audit`, `gate` or `close`. For an extra auditor:
   `{{LOOP}} session one ID audit --extra [N]`; give N only when the person
   named it. For the gate auditor: `{{LOOP}} session one ID audit --gate`.
   Add `--profile NAME` or `--role ROLE=NAME[,NAME...]` (repeat per role)
   when the person asks for them.
2. Run `{{LOOP}} session wait ID`. It waits up to about 9 minutes. If it
   prints `running`, run it again.
3. `question for the person in FILE`: give the full question to the
   person. Pass their answer, word for word, on standard input:
   `{{LOOP}} session answer ID FILE`. Then go to step 2.
4. `ended, exit code 0`: show `{{LOOP}} status ID` and its `Next:` line.
   Start nothing more.
5. Any other end: show the person the log lines that wait printed, and
   stop.
