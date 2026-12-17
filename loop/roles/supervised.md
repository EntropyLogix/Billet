# Supervised session

An agent started this session for {{ID}} with blt-loop. No person reads it
or can type into it.

- Do your role as its instructions say.
- When you need the person (a question, a decision, a refused tool), add
  a `## Question` section with the full question at the end of
  `{{DOCUMENT}}`, then end the session. The person did not see this
  session.
- Do not wait for input. Do not answer for the person.
- The answer comes as a `## Answer` section in the same file, and this
  session goes on.
- Your last message is one line in English, not the person's language,
  for example `Done: handoff written. Next: ...`. Write no summary.
- Questions to the person stay in the person's language.
- "Tell the person" means: write a result in your one-line last message;
  write a question that needs an answer in the question file.
