# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`). Add broadcast channels in `channels.rs`.
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/listeners/` — Event listeners. Put the events of the application in `src/events/`.
- `src/console/` — Console commands and the schedule, when the application has them.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components, with their layouts in `resources/js/layouts/` and shared parts in `resources/js/components/`.
- `lang/` — One translation file for each language other than English.
- `patches/` — Copies of packages that do not support the framework version yet (see `[patch.crates-io]` in `Cargo.toml`).
- `tests/` — Functional tests (`#[laravel::test]`). Unit tests are in `tests/unit/`.
- `e2e/` — Browser tests (Playwright).
- `docs/specs/` — One spec for each issue.
- `.claude/` — The agents, hooks and skills of the [agent loop](docs/agent-loop.md).
- `packages/` — Reusable Laravel for Rust packages (workspace crates with a `ServiceProvider`), registered in `src/app.rs` with `with_providers`. Each has its own `tests/`.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)
- Browser tests: `npm run test:e2e` (needs Postgres and Mailpit).
- Test the agent guard and the version check: `npm run test:agents`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself. See [Testing](#testing).

## Testing

- A functional test comes first: an HTTP test (`app.get`, `app.post`) with subsystem fakes (`queue::fake`, `mail::fake`), or a test that runs a command or the queue worker.
- Write a unit test only for a case that a functional test cannot reach. Put it in `tests/unit/`.
- A unit test and a functional test never check the same behaviour. When a functional test covers it, delete the unit test.
- A job, listener or scheduled task gets a direct test only for a case that a functional test cannot reach.
- Browser tests in `e2e/` cover all user stories, with the good cases and the bad cases.
- Write a test from the requirement (the issue or the spec), not from the code. When a test agrees with the requirement and fails, fix the code.

## Checks and CI

CI is off while the product is in early development. `.github/workflows/ci.yml` runs only when a person starts it. Before you open a pull request, run all of these on your computer:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
npm run test:e2e
```

To turn CI on again, add `push` and `pull_request` to `on:` in the workflow.

## Framework version

Laravel for Rust is young. Before work on an issue, use the `checking-framework-version` skill. When a new release is out and each package supports it, upgrade first, in its own commit. When a package does not support it, stay, and say this in the pull request.

## Packages

Before you build a new feature, look for a package, first in the framework. Use the `checking-for-packages` skill. Use a package when we must write 10% of the work or less. Build the feature when we must write 20% or more. Between these, ask the owner. A package must also support the framework version in use, have a permissive license and be maintained.

## Ownership

The decision is from [issue #4](https://github.com/britzdylan/laravel-rust-playground/issues/4). Follow it when you add a model, route or policy.

- A team owns billing, API keys, webhooks and usage. These records have a `team_id`, not a `user_id`.
- Each user has a personal team, and can be a member of more teams. The roles are `owner` and `member`.
- A user owns their profile, password, notification preferences and inbox.
- Only owners manage billing, members, the team name and team deletion.
- Team pages use `/teams/{team}/...`. A user who is not a member gets 404.

## Frontend

The decision is from [issue #57](https://github.com/britzdylan/laravel-rust-saas-starter/issues/57). It replaces the decision of issue #6.

- The library is shadcn/ui on Base UI, preset Nova (`base-nova`, neutral, Geist, Lucide). Do not change its theme.
- The parts are in `resources/js/components/ui/`. Add one with `npx shadcn@latest add <name>`. Do not write by hand a part that shadcn/ui has.
- A text in a part goes through `t()`, also after a new `add`.
- The compositions of the application are in `resources/js/components/`: `Input`, `Checkbox`, `ConfirmDialog`, `LoadError`, `Pagination`, `Table`, `UserMenu`, `ThemeSwitch`.
- A page behind sign-in uses `AppLayout`. A settings page uses `SettingsLayout`; add its entry to `pages` there.
- Use the colour tokens of shadcn/ui (`background`, `foreground`, `muted-foreground`, `border` and the others). `bg-muted` is a background; grey text is `text-muted-foreground`.
- The toast shows the `status` shared prop, so a handler only needs `.with("status", lang::get!(..))`.
- Test a new page at widths of 375 px and 1280 px, in light and dark, and with the keyboard only.

## API and lists

The decision is from [issue #7](https://github.com/britzdylan/laravel-rust-playground/issues/7).

- A JSON endpoint answers with `Envelope`: `success`, `message` and `data`. An error comes from `envelope::fail(status, code)`, and `render_error` gives every other error the same shape.
- `message` is a code from `src/http/codes.rs`. Add a new code there, with its English text. A page shows the text of a code with `codeText(code)`.
- A list takes `Query<ListQuery>` and gets its page from `list.paginate(query, &RULES)`. Its `ListRules` names the columns that `search` and `sort` can use. They are columns of the model's table, not of a joined table.
- An API list answers with `Envelope::page`, which adds `meta`: `page`, `per_page`, `total` and `last_page`. A web page gets the paginator as it is, and `Pagination` takes it.
- `per_page` is 15 by default and 100 at most. A wrong value of a list parameter gives the default, not an error.
- Do not put text of a request into `like`, `order_by` or raw SQL. For a text search, use `contains`, which matches `%` and `_` as they are.

## Rate limits

The decision is from [issue #8](https://github.com/britzdylan/laravel-rust-playground/issues/8).

- Every limit is in `src/http/limits.rs`. A route or a handler takes it from there. Do not write a `Throttle` or a `Limit` in another file.
- The web route and the API route for one action take the same limit, so they share one count.
- A signed-in route group takes `Authenticate`, and then `limits::signed_in()`.
- Code that sends an email because a client asks for it calls `limits::email_to(address)` first, before it looks up the account. An address gets 3 at once, then 1 each 15 minutes.
- The framework fills a limit again bit by bit. `Limit::per(3, 15.minutes())` lets a 4th request through after 5 minutes.

## Health and logs

The decision is from [issue #9](https://github.com/britzdylan/laravel-rust-playground/issues/9).

- `/up` is the liveness check. `/ready` checks the services that a request needs (`src/http/handlers/readiness.rs`). When a driver starts to use a new service, add its check there.
- `add_log_context` puts `request_id` and `user_id` on each log line of a request, and of the jobs that it queues. Do not put a secret or personal data in `context::add`.
- A log line gets its values as `tracing` fields (`tracing::warn!(order_id, "...")`), not inside the message.

## Translations

The decision is from [issue #5](https://github.com/britzdylan/laravel-rust-playground/issues/5). The application uses the framework's own localization (`laravel::lang`, see `localization.md` in the framework docs).

- All text that a user sees goes through a translation function: pages, titles, flash messages, emails and validation messages. Do not show fixed text.
- English is the source language, and the English text is the key. English needs no language file. Emails and stored notifications use the language of the person who reads them.
- An API `message` stays a code (`M_*`, `E_*`).

How to use it:

- `lang/<code>.json` holds one language, from the English text to its translation. A parameter is `:name`. When you change an English text, change its key in each file.
- To add a language, run `laravel lang:publish <code>`. It adds the framework's messages, with empty translations. Then add the application's texts and the field names, such as `"first name"`. `tests/translations.rs` fails when a file misses a text, has an empty one, or has other placeholders.
- Pages call `const { t, number, date } = useTranslation()`, such as `t('Hello, :name', { name })`. Pages get only the texts in `PAGE_TEXTS` in `src/lang.rs`. Add each new page text there.
- In Rust, call `lang::get!("..", name = value)`, or `lang::choice!` for a count. In a view, call `__("..", name=value)`, or `trans_choice`.
- Write each text as a literal at the call. `tests/translations.rs` fails on a text that is not a literal, on wrong parameters, and when `PAGE_TEXTS` does not match the pages.
- An email uses the language of its `Address`, which `User` sets. Write its text in its view and in `#[mail(subject = "..")]`, not in the code that sends it. Each email view extends `mail.base`.
- Send verification and reset links with `actions::auth`, not with `send_link` or `send_reset_link`. Our emails have our own layout and limits.
- The error page has its own text for each status. It does not show the server's `message`.
- Set each page title in its handler with `head::merge(Head::new().title(lang::get!(..)))`. The framework adds ` · APP_NAME`. A page does not set `<Head title>`; only `Error.tsx` does, to translate the framework's title.
- Use `APP_NAME` (the `name` prop, or `app.name` on the server) where the product name shows.
- Format money, dates and numbers on the server with `money`, `date` and `number` from `src/lang.rs`, and send the text to the page.
- `npm run check` fails on fixed text between tags in a component (`react/jsx-no-literals`). `tests/translations.rs` fails on a fixed `title`, `label`, `description`, `placeholder`, `alt` or `aria-label`.
- The request language is `users.locale`, then `Accept-Language`, then `APP_LOCALE` (see `localize` in `src/http/middleware/`).

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas. `.claude/skills/` has a link to each one.

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `writing-browser-tests` — Playwright tests for the user stories, with good and bad cases.
- `translating-the-application` — Adding and checking the texts in `lang/` after a change.
- `checking-for-packages` — Looking for a package before a feature is built.
- `checking-framework-version` — Finding a new `laravel-rust` release and the packages that stop an upgrade.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
