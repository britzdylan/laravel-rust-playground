# #57 Use shadcn/ui with its default style

## Goal

A user sees every page with shadcn/ui parts in their default style, with the same pages and the same behaviour as before. A developer of a later issue takes each shared part from `resources/js/components/ui/`.

The owner decided: "The component library I want is ShadCNUI with the default styling it ships with."

## User stories

Texts in quotes are the English texts of `resources/lang/en.json`. A "wide" screen is 1280 x 800 and a "narrow" screen is 375 x 812.

### US1: As a visitor, I can use the public pages and the sign-in pages

- Good cases:
  - US1.1: Sign up, verify the email address, sign out, sign in, ask for a reset link, set a new password and sign in with it. Result: each step works as today. After the verify link, the URL is `/dashboard` with the heading "Hello, Ada". After the reset, `/login` shows "Your password has been reset.".
  - US1.2: Open `/login` and use only the keyboard. Result: the focus starts on "Email". `Tab` goes to "Password", the checkbox "Remember me", the link "Forgot password?" and the button "Log in", in this order. `Space` on the checkbox checks it. `Enter` in "Password" sends the form. With the box checked, the body of `POST /login` has `remember` equal to `"true"`. With the box not checked, the body has no `remember` field. A click on the text "Remember me" also checks the box.
  - US1.3: Open `/`, `/login`, `/register`, `/forgot-password`, `/reset-password/not-a-token` and `/no-such-page` on a narrow and on a wide screen, with a light and with a dark device. Result: the page does not scroll sideways (`scrollWidth <= clientWidth` of the document element). The `font-family` of `body` contains `Geist`. With a dark device, `<html>` has the class `dark`, and the background colour of `body` is not the same as with a light device. The same is true for `/verify-email` after a sign-up and for the form of a working reset link, both in the flow of US1.1.
  - US1.4: Open `/`. Result: the heading "Let's get started", the text "Laravel Rust v" with a version, and three links that open in a new tab (`target="_blank"`): "Documentation" to `https://laravel.com/rust/docs`, "Laravel Rust" to `https://laravel.com/rust` and "Deploy now" to `https://cloud.laravel.com`. Each one has the role `link`.
- Bad cases:
  - US1.5: Sign in with a wrong password. Result: the URL stays `/login`. "Email" has `aria-invalid="true"` and the accessible description "These credentials do not match our records.", and the same text shows under the field. "Password" is empty. The visitor is not signed in.
  - US1.6: Sign up with the email of an account that exists, and with a "Confirm password" that differs from "Password". Result: the URL stays `/register`. "Email" has the accessible description "The email has already been taken.". The text "The password field confirmation does not match." shows under "Password". Both password fields are empty. No account is made.
  - US1.7: Open `/reset-password/not-a-token`. Result: the heading "This link has expired", the link "Request a new link" to `/forgot-password`, and no password field.
  - US1.8: Open `/no-such-page`. Result: status 404, with the texts "404" and "Not Found".

### US2: As a signed-in user, I can move around with the sidebar and the account menu

- Good cases:
  - US2.1: On a wide screen, open `/dashboard`. Result: the sidebar shows the application name and the navigation "Main" with the links "Dashboard" and "Settings". "Dashboard" has `aria-current="page"`. No button "Toggle Sidebar" is visible. A click on "Settings" opens `/settings/appearance`, where the link "Settings" has `aria-current="page"` and the navigation "Settings" has the link "Appearance" with `aria-current="page"`.
  - US2.2: On a narrow screen, open `/dashboard`. Result: no navigation "Main" is visible. The button "Toggle Sidebar" opens a dialog with the name "Sidebar". It has the application name, the navigation "Main" and the button "Close menu". A click on "Settings" opens `/settings/appearance`, and the dialog is closed. The button "Close menu" closes the dialog too.
  - US2.3: Open the account menu button. Its name is "Account menu" on a narrow screen. From 640 px the visible first name is part of the name too ("Account menu Ada" for the first name Ada). Result: a menu (role `menu`) with the full name, the email, and the items (role `menuitem`) "Settings" and "Log out", in this order. "Settings" opens `/settings/appearance`.
  - US2.4: Choose "Log out" in the menu. Result: the URL is `/`. `/dashboard` then goes to `/login`.
  - US2.5: On a wide screen, use only the keyboard on `/dashboard`. Result: the first `Tab` focuses the link "Skip to content", and `Enter` on it moves the focus to the element `#content`. `Enter` on the focused button "Account menu Ada" (for the first name Ada) opens the menu with the focus on "Settings". `ArrowDown` moves it to "Log out".
  - US2.6: Open `/dashboard` and `/settings/appearance` on a narrow and on a wide screen, with a light and with a dark device. Result: the same as US1.3 (no sideways scroll, `Geist`, the dark class and another background colour).
  - US2.11: The change from the mobile to the wide layout is at 48rem, so the navigation can be reached at each default font size of the browser. Open `/dashboard` in two settings. (a) A default font size of 20px and a viewport 800 px wide. Result: the sidebar column is hidden, and the button "Toggle Sidebar" shows and opens the dialog "Sidebar" with the navigation "Main". (b) A default font size of 12px and a viewport 700 px wide. Result: the navigation "Main" is visible without a click, and no button "Toggle Sidebar" shows.
- Bad cases:
  - US2.7: On a narrow screen, open the sidebar and press `Escape`, or click outside it. Result: the dialog closes, the URL does not change, and after `Escape` the focus is on the button "Toggle Sidebar".
  - US2.8: Open the account menu and press `Escape`. Result: the menu closes, the focus is on the account menu button (its name is in US2.3), and the user is still signed in.
  - US2.9: On a wide screen, press `Control+b`. Result: nothing changes, and the sidebar stays visible.
  - US2.10: Open `/dashboard` or `/settings/appearance` without sign-in. Result: the URL is `/login`.

### US3: As a user, I see the result of an action as a message

- Good cases:
  - US3.1: Follow the verify link of a new account. Result: on `/dashboard`, the region "Notifications" shows "Your email is verified.". A click on the link "Settings" right after it keeps the message on the next page.
  - US3.2: Press the button "Dismiss" of the message. Result: the message is gone.
  - US3.3: Do nothing. Result: the message goes away after 6 seconds (a test can wait up to 10 seconds, without the pointer on the message).
- Bad cases:
  - US3.4: After the message is gone, open another page with a link, then use Back. Result: the old message does not show again.
  - US3.5: A message for a page without the sidebar, such as "If that email has an account, we've sent it a password reset link." on `/forgot-password`. Result: the text shows one time on the page, in an element with the role `status`. It does not also show in the region "Notifications".

### US4: As a user, I can choose the light, dark or system theme, and the choice stays

- Good cases:
  - US4.1: Open `/settings/appearance` in a new browser. Result: the group "Theme" has the radios "Light", "Dark" and "System", and "System" is checked.
  - US4.2: Choose "Dark" with a light device. Result: `<html>` has the class `dark` at once. After a reload, the class is there and "Dark" is checked. After sign-out, `/` also has the class.
  - US4.3: Choose "Light" with a dark device. Result: `<html>` has no class `dark`, also after a reload.
  - US4.4: Choose "System", then change the colour scheme of the device while the page is open. Result: the class `dark` follows the device without a reload.
  - US4.5: Use the keyboard. Focus the checked radio "Light" and press `ArrowRight`. Result: "Dark" is checked and focused, and `<html>` has the class `dark`.
- Bad cases:
  - US4.6: The stored value `theme` in `localStorage` is `purple`. Result: "System" is checked and the page follows the device.
  - US4.7: `localStorage` throws on read and on write. Choose "Dark" with a light device. Result: the page shows no error and `<html>` has the class `dark`. After a reload, the class is not there.

### US5: As a reader of another language, I get each text of a part from the language file

- Good cases:
  - US5.1: With a second language, open a page behind sign-in. Result: the page gets the texts `ui.sidebar.title`, `ui.sidebar.toggle`, `ui.notifications`, `ui.close`, `ui.dismiss` and `layout.close_menu` in that language.
  - US5.2: In the browser, the names of the buttons and regions of the parts are the texts of `en.json` ("Toggle Sidebar", "Close menu", "Notifications", "Dismiss").
- Bad cases:
  - US5.3: A part keeps a fixed English text. Result: `tests/translations.rs` fails.

## Packages

### Requirements and candidates

The owner chose shadcn/ui, so no other library was compared. The framework has no React parts. The application has only the hand-written parts that this issue replaces.

| Requirement | shadcn/ui part | Result |
| --- | --- | --- |
| Button | `button` | met |
| Text input | `input` | met |
| Field with label and error | `field`, `label` | met. We connect the error to the control. |
| Checkbox | `checkbox` | met |
| Select | `select` | met |
| Dialog | `dialog` | met |
| Confirm dialog | `alert-dialog` | met. We keep a small composition. |
| Toast | `toast` (Base UI) | met. We keep the wiring of `status`. |
| Table | `table` | partly: no column list and no region that the keyboard can scroll |
| Pagination | `pagination` | partly: we connect Inertia `Link` and the paginator |
| Empty state | `empty` | met |
| Load error | `empty` or `alert`, with `button` | partly: a composition |
| User menu | `dropdown-menu`, `avatar` | met |
| Navigation of the app | `sidebar` | met |
| Navigation of the settings | `buttonVariants` on links | partly: no part for a side list of links |
| Theme switch | `radio-group`, `field` | met |
| Icons | `lucide-react` | met |
| Text from language files | none | not met: the parts have fixed English text, and we add `t()` calls |

Share of work that we write: about 10% or less for each part (compositions and text calls). This is an estimate, because the source of the parts is not read yet.

**Decision: use shadcn/ui.**

### New packages and their terms

`shadcn` 4.24.1 (MIT) is the current release. `@base-ui/react` (MIT), `cn` (MIT), `lucide-react` (ISC) and `tw-animate-css` (MIT) have a release in the last 12 months. Two packages of the default style do not meet the rules of `checking-for-packages`: `class-variance-authority` (Apache-2.0) has no release since November 2024, and `@fontsource-variable/geist` has the font license OFL-1.1. Both come with the default style that the owner asked for. Laravel for Rust stays on 0.4.0.

### Defaults of the current CLI

"CLI source" is the code of the npm packages `shadcn` 4.24.1 and `@shadcn/registry` 0.3.1. The site `ui.shadcn.com` was not read.

| Setting | Default | How sure | Source |
| --- | --- | --- | --- |
| Component base | `base` (Base UI) | sure | CLI source: the first choice is "Base UI (Recommended)", and `--defaults` means `--preset=base-nova`. Web reports say that this is the default since July 2026. |
| Preset and style | `nova`, saved as `base-nova` | sure | CLI source |
| Base colour, theme, chart colour | `neutral` | sure | CLI source, preset `nova` |
| Font | `geist`, headings inherit | sure | CLI source, preset `nova` |
| Font package and family | `@fontsource-variable/geist`, `Geist Variable` | fairly sure | CLI source builds the package name; web reports |
| Icon library | `lucide` | sure | CLI source, preset `nova` |
| Radius | `default` | sure for the name; the CSS value comes from the site and is not checked | CLI source |
| Menu colour, menu accent, right-to-left, CSS variables | `default`, `subtle`, off, on | sure | CLI source |
| Installed packages | `@base-ui/react`, `class-variance-authority`, `cn`, `lucide-react`, `tw-animate-css`, `shadcn`, the font | not sure | the site decides this; web reports |
| Toast part | `toast` on Base UI, not Sonner | fairly sure | web reports of July 2026 |

When the CLI writes something else, the CLI wins, except for the names, roles and texts of this spec. Report each difference.

## Backend tasks

No Rust code changes. `PAGE_TEXT_GROUPS` already has `ui`, `layout` and `settings`.

- [ ] `resources/views/app.html`: delete the two `fonts.bunny.net` links (Instrument Sans and Instrument Serif). Keep the theme script.
- [ ] `AGENTS.md`, section "Frontend": replace the text with the rules after this change:
  - The library is shadcn/ui on Base UI, preset Nova (`base-nova`, neutral, Geist, Lucide). Do not change its theme. This replaces the decision of #6.
  - The parts are in `resources/js/components/ui/`. Add one with `npx shadcn@latest add <name>`. Do not write by hand a part that shadcn/ui has.
  - A text in a part comes from the language files with `t()`, also after a new `add`.
  - The compositions of the application are in `resources/js/components/`: `Input`, `Checkbox`, `ConfirmDialog`, `LoadError`, `Pagination`, `Table`, `UserMenu`, `ThemeSwitch`.
  - A page behind sign-in uses `AppLayout`. A settings page uses `SettingsLayout`; add its entry to `pages` there.
  - Use the colour tokens of shadcn/ui (`background`, `foreground`, `muted-foreground`, `border` and the others). `bg-muted` is a background; grey text is `text-muted-foreground`.
  - The toast shows the `status` shared prop, so a handler only needs `.with("status", trans(..))`.
  - Test a new page at widths of 375 px and 1280 px, in light and dark, and with the keyboard only.

## Frontend tasks

The CLI needs `ui.shadcn.com`. When the network refuses it, stop and report. Do not copy the parts from another place.

- [ ] Run these commands from the project folder, in this order. Do not use `init --defaults`, because it means `--template=next`.

  ```sh
  npx shadcn@4.24.1 init --base base --preset nova
  npx shadcn@4.24.1 add --yes --overwrite button input label field checkbox radio-group select dialog alert-dialog toast table pagination empty sidebar dropdown-menu avatar alert card separator
  ```

  `--overwrite` stops a question about a file that `init` wrote. The CLI writes only to new folders, so no file of the application is lost.

  Check after it: `components.json` has the style `base-nova`, the base colour `neutral`, the icon library `lucide`, the CSS file `resources/css/app.css` and the alias `@/components`. The parts are in `resources/js/components/ui/`, the helper in `resources/js/lib/` and the hook in `resources/js/hooks/`. The alias `@` already works (`tsconfig.json`, and the default of `laravel-vite-plugin`).
- [ ] `resources/css/app.css`: delete the old `@theme` block (`--font-sans`, `--font-serif`, `page`, `surface`, `ink`, `muted`, `line`) and the old colours in `.dark`. Keep the `@source` lines, one `@custom-variant dark` (the one of the CLI), and `color-scheme: dark` in `.dark`. Make sure that `--font-sans` is Geist and does not point to itself.
- [ ] Change each class that uses an old colour, in all files of `resources/js/`: `bg-page` to `bg-background`, `bg-surface` to `bg-background` or `bg-card`, `text-ink` to `text-foreground`, `bg-ink` with `text-page` to `bg-primary` with `text-primary-foreground`, `text-muted` to `text-muted-foreground`, `border-line` to `border-border`. No old name stays. An old `text-muted` would give text that nobody can read.
- [ ] `resources/js/app.tsx`: the progress bar colour `#F53003` becomes `var(--primary)`.
- [ ] Delete `Button.tsx`, `Field.tsx`, `Select.tsx`, `Dialog.tsx`, `EmptyState.tsx`, `Toast.tsx`, `icons.tsx` and `useModal.ts` from `resources/js/components/`. Pages use `ui/button` and `lucide-react` directly. A processing button is `disabled`. A submit button keeps `type="submit"`, because a Base UI button is `type="button"`.
- [ ] `Input.tsx`: keep the name and props, built from `ui/field` and `ui/input`. With an error, the input has `aria-invalid` and `aria-describedby` with the error text, and the field shows the error.
- [ ] `Checkbox.tsx`: keep the name and props, built from `ui/checkbox` and a label. The form still gets `name` and `value`, and nothing when the box is not checked.
- [ ] Auth pages (`pages/auth/*`) and `AuthLayout`: use the parts above and the new colours. The `status` box is `ui/alert` with `role="status"`. Keep the order of the fields and links.
- [ ] `ThemeSwitch.tsx`: `ui/radio-group` in a `fieldset` with the legend "Theme" (`ui/field`). `theme.ts` does not change.
- [ ] `AppLayout`: the navigation is `ui/sidebar`.
  - The button `SidebarTrigger` shows only below 768 px at the default font size of 16px (48rem). Its name is "Toggle Sidebar".
  - On a wide screen the sidebar is always open. Do not add `SidebarRail`. Remove the `Control+b` shortcut from `ui/sidebar.tsx`, because it is new behaviour.
  - The part hides the close button of its mobile sheet. Add a button "Close menu" in the header of the sidebar, on a narrow screen only.
  - Keep the skip link as the first focus stop, the element `#content`, one `main` element only (`SidebarInset` is a `main`), the navigation "Main" and `aria-current="page"`.
  - A link in the mobile sidebar closes it.
- [ ] `SettingsLayout`: each entry is an Inertia `Link` with `buttonVariants()`; the current one looks active and has `aria-current="page"`. Do not render a link with `Button`, because Base UI gives it the role `button`.
- [ ] `UserMenu.tsx`: `ui/dropdown-menu` and `ui/avatar` with the initials. The trigger keeps the name of today: "Account menu" for screen readers, and from `sm` (640 px) the visible first name is part of the name too ("Account menu Ada"). The initials stay hidden from screen readers. "Settings" is a link item and "Log out" is an item that sends `POST /logout` with Inertia. A Base UI menu label must be inside a menu group.
- [ ] Toast: use `ui/toast` in place of `Toast.tsx`, only on pages with `AppLayout`. Keep the behaviour of `toast.ts`: a message stays 6 seconds, also after a visit to another page with `AppLayout`; a response without a message does not remove it; a new message replaces it; Back does not show an old message. Each page renders its own `AppLayout`, so a list of messages inside it is lost on a page change. Give the viewport `aria-label={t('ui.notifications')}` (Base UI has the fixed text "Notifications"). The close button has the name `t('ui.dismiss')`.
- [ ] `ConfirmDialog.tsx`: same props, on `ui/alert-dialog`. "Cancel" has the focus when it opens, `Escape` and "Cancel" call `onClose`, a click outside does nothing, `destructive` gives the destructive button and `processing` disables the confirm button.
- [ ] `LoadError.tsx`: same props. An element with `role="alert"`, the message and a button "Try again".
- [ ] `Pagination.tsx`: same props, on `ui/pagination`. It shows nothing when both URLs are `null`. "Previous" and "Next" are Inertia links with `preserveScroll`; an end without a URL is not a link.
- [ ] `Table.tsx`: same props, on `ui/table`. Keep the region that the keyboard can focus and scroll, named with the caption.
- [ ] `Welcome.tsx`: keep the content, the links, the two columns and the hover effect of the artwork (the `group` class). Use `ui/card` for the block, `buttonVariants()` for the links, the colour tokens and `lucide-react` for the arrow. `welcome/artwork.tsx` does not change: it is a drawing with its own colours, not a part.
- [ ] `Error.tsx`: the colour tokens and `ui/separator` between the status and the text. `Dashboard.tsx`: the colour tokens.
- [ ] Replace each fixed English text in `resources/js/components/ui/` with `t()` and the key of the contract, also in parts of the file that no page uses (for example `SidebarRail`). `tests/translations.rs` does not see a default value such as `text = "Previous"`, so read each file. When the CLI adds a part with a text that the contract does not have, use `ui.<part>.<name>` and report it.
- [ ] Delete each installed part that nothing imports and that the list of `add` does not name.
- [ ] Run `npm run check:fix`, `npm run types:check`, `npm run build` and `npm run build:ssr`. Change the generated code where lint fails. Do not switch a lint rule off and do not exclude `components/ui/`. `types:check` fails for the new keys until the translator adds them.

## Contract

### Routes, request fields, page props and message codes

No change. `POST /login` still gets `remember` as `"true"` or not at all.

### Text keys

| Key | English text | Change |
| --- | --- | --- |
| `ui.sidebar.title` | Sidebar | new |
| `ui.sidebar.description` | Displays the mobile sidebar. | new |
| `ui.sidebar.toggle` | Toggle Sidebar | new |
| `ui.notifications` | Notifications | new |
| `ui.pagination.more_pages` | More pages | new |
| `ui.pagination.go_to_previous` | Go to previous page | new |
| `ui.pagination.go_to_next` | Go to next page | new |
| `ui.close` | Close | used by the close button of `dialog` and `sheet` |
| `ui.dismiss` | Dismiss | used by the close button of the toast |
| `ui.cancel`, `ui.load_error.*`, `ui.pagination.label`, `ui.pagination.previous`, `ui.pagination.next`, `ui.pagination.page`, `ui.pagination.page_of` | as today | used as today |
| `layout.close_menu` | Close menu | used in the mobile sidebar |
| `layout.open_menu` | Open menu | delete |

The source of the parts is not read yet. When a part has no text for `ui.sidebar.description`, `ui.pagination.more_pages`, `ui.pagination.go_to_previous` or `ui.pagination.go_to_next`, do not add that key, and report it. If the CLI installs a `spinner` part, its label uses the new key `ui.loading` with the text "Loading". All other keys stay.

### Roles and names that the frontend and the tester share

| Element | Role and name |
| --- | --- |
| Navigation of the app | `navigation` "Main", links "Dashboard" and "Settings" |
| Navigation of the settings | `navigation` "Settings", link "Appearance" |
| Button that opens the mobile sidebar | `button` "Toggle Sidebar", hidden from 768 px at the default font size of 16px (48rem) |
| Mobile sidebar | `dialog` "Sidebar", with `button` "Close menu" |
| Account menu | `button` "Account menu" below 640 px and "Account menu Ada" from 640 px (first name Ada), `menu`, `menuitem` "Settings", `menuitem` "Log out" |
| Toast | `region` "Notifications", `button` "Dismiss" |
| Message on a page without the sidebar | `status` |
| Theme switch | `group` "Theme", `radio` "Light", "Dark", "System" |
| Remember me | `checkbox` "Remember me" |
| Text links and "Deploy now" | `link` |
| Field with an error | the control has `aria-invalid="true"` and the error as its accessible description |

## Test plan

| Case | Functional test | Browser test | Unit test (only for a gap, with the reason) |
| --- | --- | --- | --- |
| US1.1 | existing: `tests/auth/` | `e2e/auth.spec.ts`; "Log out" is now a `menuitem` | none |
| US1.2 | existing: `users_can_log_in` | keyboard sign-in; read the body of `POST /login` | none |
| US1.3 | existing: `the_welcome_page_renders`, `guests_see_the_login_page`, `guests_see_the_registration_page` | each page at both sizes and both colour schemes | none |
| US1.4 | existing: `the_welcome_page_renders` | names, targets and roles of the links | none |
| US1.5 | existing: `a_wrong_password_is_rejected` | error text and ARIA on `/login` | none |
| US1.6 | existing: `emails_must_be_unique`, `each_field_error_of_each_form_uses_the_language` | one submit with both faults | none |
| US1.7 | existing: `the_reset_page_checks_the_link` | expired link page | none |
| US1.8 | existing: `status_messages_and_the_error_page_use_the_language` | 404 page | none |
| US2.1, US2.2 | existing: `a_page_behind_sign_in_gets_the_data_of_the_layout` | sidebar at both sizes | none |
| US2.3 | existing: `a_page_behind_sign_in_gets_the_data_of_the_layout` | menu content and "Settings" | none |
| US2.4 | existing: `users_can_log_out` | "Log out" | none |
| US2.5, US2.7, US2.8, US2.9 | none: only in the browser | keyboard, `Escape`, click outside, `Control+b` | none |
| US2.6 | existing: `settings_opens_the_first_settings_page` | both pages at both sizes and both colour schemes | none |
| US2.10 | existing: `guests_are_sent_to_login_from_the_dashboard`, `the_settings_pages_are_behind_sign_in` | visit without sign-in | none |
| US2.11 | none: only in the browser | set the default font size with the CDP method `Page.setFontSizes`, then both settings of US2.11 | none |
| US3.1 | existing: `users_can_verify_their_email`, `a_partial_reload_also_gets_the_status` | toast, then "Settings" | none |
| US3.2, US3.3, US3.4 | none: only in the browser | dismiss, time out, Back | none |
| US3.5 | existing: `users_can_request_a_reset_link` | one `status` with the text, not in "Notifications" | none |
| US4.1 to US4.7 | none: the theme lives in the browser | theme tests (`page.emulateMedia`, `addInitScript`) | none |
| US5.1 | new in `tests/translations.rs`: a page behind sign-in in the second language has the marked texts of the keys of US5.1 | covered by US5.2 | none |
| US5.2 | the test of US5.1 | the tests of US2.2, US3.1 and US3.2 take the names from `en.json` | none |
| US5.3 | new in `tests/translations.rs`, see below | none: the source is not in the browser | none |

The static test of US5.3 reads each `.ts` and `.tsx` file in `resources/js/components/`:

- No string literal and no JSX text is exactly one of: `Close`, `Dismiss`, `Previous`, `Next`, `More pages`, `Go to previous page`, `Go to next page`, `Toggle Sidebar`, `Sidebar`, `Displays the mobile sidebar.`, `Notifications`, `Loading`.
- Each of these keys has a `t('<key>')` call in `resources/js/`: `ui.sidebar.title`, `ui.sidebar.toggle`, `ui.notifications`, `ui.close`, `ui.dismiss`.

Notes for the browser tests:

- All tests come from one address. The limits for each minute are 6 `POST /register` (failed ones count), 6 verify links, 6 openings of a reset link and 20 sign-ins. Use one account for many cases. For US1.3 and US2.6, load each page one time, then change the size and the colour scheme without a reload.
- The browser run does not seed the database. Make each account in the test.

No page uses `Select`, `Dialog`, `ConfirmDialog`, `Table`, `Pagination`, the empty state or `LoadError`, and this issue adds no page. No browser test can reach them, and the project has no unit test runner for React. `types:check`, `check`, `build`, the translations test and the reviewer check them.

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run build`, `npm run build:ssr` and `npm run test:e2e` pass.

The reviewer also checks: no class with an old colour name stays in `resources/js/`; no deleted file is imported; `ui/` has no fixed English text in a default value or in an attribute.

## Out of scope

- A custom theme or brand colours.
- New pages or new behaviour, such as a sidebar that collapses on a wide screen, or a loading spinner on buttons.
- A new welcome page or a change of its artwork.
- The mail views. They use the mail layout of the framework.
- When `localStorage` is blocked, the checked radio stays on "System" after a choice. This is so today.

## Open questions

None.
