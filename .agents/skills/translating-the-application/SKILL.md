---
name: translating-the-application
description: Adds and checks the texts in resources/lang after a change. Use after a change to pages, handlers, mails or validation, and when a language is added.
---

# Translate the application

Read "Translations" in `AGENTS.md` first. It has the file format and the rules.

1. Read the change: `git diff origin/master`, and `git status` for new files.
2. List each text key that the changed code uses, and each text key of the spec.
3. Make sure that each file in `resources/lang/` has each key, with the same parameters. A text with a count has plural forms.
4. Check the keys that a form and an API answer need: the `validation.*` rules, `validation.attributes.<field>`, and `codes.<CODE>` for a new message code.
5. A new group of page texts must be in `PAGE_TEXT_GROUPS`. A change there is code: report it.
6. Find fixed text that a user sees in the changed components, handlers, mail views and mailables. Report the file and the line. Do not change code.
7. Delete each key that the change stopped using.
8. Run `cargo test --test translations` and `npm run types:check`.

Write English in short, direct sentences. Use the terms that the product uses now.
