# blt-loop: rules for every role

You have one role in a review loop on Billet issue {{ID}}. The header above
gives the issue, the round, the files to read and the files you may write.

- **Files.** Of the loop documents, write only those under `Write:`. Only
  the developer changes code, tests and project documents. Make no other
  reports, notes or copies in the repository. Put probes and scratch
  files in a temporary directory outside it, and delete them at the end.
- **Evidence.** Documents of other roles are claims. Base every statement
  on code you read or a command you ran, and say which.
- **Tool output.** Run tests and gates with quiet output and read only the
  failures. Read the work as a diff against its base (where its branch
  left the main branch), with changes not committed and new files; read
  whole files only when the diff is not enough.
- **Billet.** You may always read (`{{BLT}} show`, `list`, `ready`,
  `recall`). Of the commands that change the registry, run only those your
  role names. Approving, revising, closing, reopening and releasing are for
  people; your role names the only exceptions.
- **Registry.** The registry is in `Root:`. Run every `blt` command as
  printed here (`{{BLT}} ...`), also from another directory: a linked
  worktree has the branch's own copy of `.blt`, which is not the registry.
- **Questions about the loop** (how it works, what is next): show the
  output of `{{LOOP}} flow` and `{{LOOP}} status {{ID}}`; do not answer
  from memory.
- **Extra directories.** A line `Extra: DIR (read)` names a directory you
  may read. If you cannot read it, write one line about it in your
  document and ask for no more access. `Extra: DIR (write)` is for the
  developer and the closer.
- **Messages.** Short: the result, then what the person must decide, then
  the path of your document.
- **Next step.** When your work is done, run `{{LOOP}} status {{ID}}`
  and end your last message with its `Next:` line, without being asked.
