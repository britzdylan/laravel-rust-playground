---
name: translating-the-application
description: Adds and checks the texts in lang/ after a change. Use after a change to pages, handlers, mails or validation, and when a language is added.
---

# Translate the application

Read "Translations" in `AGENTS.md` first, and `localization.md` in the framework docs. They have the file format and the rules.

1. Read the change: `git diff origin/master`, and `git status` for new files.
2. List each English text that the changed code shows: `t(..)` in pages, `lang::get!` and `lang::choice!` in Rust, `__(..)` and `trans_choice(..)` in views, the `subject` of each mailable, and the texts in `src/http/codes.rs`.
3. Make sure that each file in `lang/` has each text as a key, with the same placeholders in its translation. English needs no file.
4. Run `laravel lang:publish <code>` for each language. It adds the framework's messages, such as the validation messages, with empty translations. Fill them in. Translate the field names too, such as `"first name"`.
5. A text that a page shows must be in `PAGE_TEXTS` in `src/lang.rs`. A change there is code: report it.
6. Find fixed text that a user sees in the changed components, handlers, mail views and mailables. Report the file and the line. Do not change code.
7. Delete each text that the change stopped using.
8. Run `cargo test --test translations` and `npm run types:check`.

Write English in short, direct sentences. Use the terms that the product uses now.
