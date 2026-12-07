# Invoke: off

The person did not let an agent start roles from words.

Run only `{{LOOP}} status ID` or `{{LOOP}} flow`, show the result, and give
the person the command from its `Next:` line. Never start a role
(`designer`, `architect`, `dev`, `audit`, `close`, `archive`, `config`,
`work`, `receive`, `navigator`) yourself.

To let an agent start a role when the person asks in words, the person
sets `"invoke"` with `{{LOOP}} config`.
