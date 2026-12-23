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
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `e2e/` — Browser tests (Playwright).
- `packages/` — Reusable Laravel for Rust packages (workspace crates with a `ServiceProvider`), registered in `src/app.rs` with `with_providers`. Each has its own `tests/`.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)
- Browser test of the auth flow: `npm run test:e2e` (needs Postgres and Mailpit). Run it when you change a page or an email of that flow.

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Ownership

The decision is from [issue #4](https://github.com/britzdylan/laravel-rust-playground/issues/4). Follow it when you add a model, route or policy.

- A team owns billing, API keys, webhooks and usage. These records have a `team_id`, not a `user_id`.
- Each user has a personal team, and can be a member of more teams. The roles are `owner` and `member`.
- A user owns their profile, password, notification preferences and inbox.
- Only owners manage billing, members, the team name and team deletion.
- Team pages use `/teams/{team}/...`. A user who is not a member gets 404.

## Frontend

The decision is from [issue #6](https://github.com/britzdylan/laravel-rust-playground/issues/6). The shared parts are written by hand on native elements (`dialog`, `popover`, `select`), with Tailwind. Do not add shadcn/ui or another component library.

- A page behind sign-in uses `AppLayout`. A settings page uses `SettingsLayout`; add its entry to `pages` there.
- Before you write a new part, look in `resources/js/components/`. A new `<dialog>` uses `useModal`.
- The colours `page`, `surface`, `ink`, `muted` and `line` follow the theme. Add `dark:` only for other colours.
- The toast shows the `status` shared prop, so a handler only needs `.with("status", trans(..))`.
- Test a new page at widths of 375 px and 1280 px, in light and dark, and with the keyboard only.

## API and lists

The decision is from [issue #7](https://github.com/britzdylan/laravel-rust-playground/issues/7).

- A JSON endpoint answers with `Envelope`: `success`, `message` and `data`. An error comes from `envelope::fail(status, code)`, and `render_error` gives every other error the same shape.
- `message` is a code from `src/http/codes.rs`. Add a new code there, with its English text `codes.<CODE>` in `en.json`. A page shows the text of a code with `codeText(code)`.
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

The decision is from [issue #5](https://github.com/britzdylan/laravel-rust-playground/issues/5). The framework has no translation support, so the application uses the `laravel-rust-localization` package.

- All text that a user sees comes from the language files: pages, titles, flash messages, emails and validation messages. Do not add new text to components, handlers or mailables.
- English is the source language. Emails and stored notifications use the language of the person who reads them.
- An API `message` stays a code (`M_*`, `E_*`).

How to use it:

- `resources/lang/<code>.json` holds one language, with flat keys such as `auth.login.title`. A parameter is `:name`. A plural text is an object with CLDR forms: `{"one": ":count team", "other": ":count teams"}`.
- Pages call `const { t, tc, number, date } = useTranslation()`. Pages get only the groups in `PAGE_TEXT_GROUPS`.
- In a request, call `trans`, `trans_with` or `trans_choice` from `laravel_rust_localization`.
- Outside a request, `trans` returns the key. Wrap the work in `in_locale_of(&user, ..)` (see `src/listeners/auth.rs`). Make the text of a queued email there, before the email goes on the queue.
- Send verification and reset links with `actions::auth`, not with `send_link` or `send_reset_link`. The framework's two emails are English only.
- Each email view extends `mail.base`, and its mailable has a `rights` field for the footer.
- The error page has its own text for each status. It does not show the server's `message`.
- Set each page title in its handler with `head::merge(Head::new().title(trans(..)))`. The framework adds ` · APP_NAME`. A page does not set `<Head title>`; only `Error.tsx` does, to translate the framework's title.
- Use `APP_NAME` (the `name` prop, or `app.name` on the server) where the product name shows.
- Format money, dates and numbers on the server with `lang::money`, `lang::date` and `lang::number`, and send the text to the page.
- Field errors use the `validation.*` keys of the language file: a text for each rule and type that a form uses, `validation.attributes.<field>` for each field name, and the framework's sign-in and reset sentences. `tests/translations.rs` fails when a rule, type or field of a form has no key.
- The package finds a message by its English text. For a new sentence from the framework or from a custom rule, add the sentence to `add_validation_template` (see `lang::FRAMEWORK_ERRORS`).
- Write each key as a literal at the call. `tests/translations.rs` fails on a missing key, on wrong parameters and on a language file that does not match `en.json`.
- `npm run check` fails on fixed text between tags in a component (`react/jsx-no-literals`). `tests/translations.rs` fails on a fixed `title`, `label`, `description`, `placeholder`, `alt` or `aria-label`.
- The request language is `users.locale`, then `Accept-Language`, then `APP_LOCALE`.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
