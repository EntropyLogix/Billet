# Invoke: here or session

The person lets you start a role when they ask in words, for example
"audit B55". When the person's words do not say where the role runs, the
`Invoke:` line above says it: `here` is this session, `session` is a new
session.

- The person's words come before the value: "here" or "in this session"
  means here; "in a new session" means a new session.
- Start only a role that the person clearly asked for, and only for the
  issue that the person named. If the role, the issue or the place is not
  clear, ask.
- Never start the next step of the loop yourself; that is
  `{{LOOP}} work ID`.
- `status` and `flow`: run them when asked.
- Always here, also when the words say "in a new session": `work`,
  `config`, `archive`, `close ID...` and `audit ID...` with more than one
  ID, and `audit ID` and `close ID` of a closed issue. Before a new session
  for `audit` or `close`, run `{{LOOP}} status ID` to see the status.
- If blt-loop refuses, give the person its message with its `Next:` line,
  and stop.

## Here

Run `{{LOOP}} ROLE ID` in the form the person asked for, and do what its
output says, the same as when the person types the command.

## New session

1. Run `{{LOOP}} session one ID ROLE`. ROLE is `designer`, `architect`,
   `dev`, `audit` or `close`. For an extra auditor:
   `{{LOOP}} session one ID audit --extra [N]`; give N only when the person
   named it.
2. Run `{{LOOP}} session wait ID`. It waits up to about 9 minutes. If it
   prints `running`, run it again.
3. `question for the person in FILE`: give the full question to the
   person. Pass their answer, word for word, on standard input:
   `{{LOOP}} session answer ID FILE`. Then go to step 2.
4. `ended, exit code 0`: show `{{LOOP}} status ID` and its `Next:` line.
   Start nothing more.
5. Any other end: show the person the log lines that wait printed, and
   stop.
