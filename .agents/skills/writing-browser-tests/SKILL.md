---
name: writing-browser-tests
description: Writes Playwright tests in e2e/ that cover the user stories of a feature, with good and bad cases. Use when a user story, a page or an email of a flow changes.
---

# Write browser tests

The tests in `e2e/` cover all user stories, with the good cases and the bad cases.

## What the project has

- `playwright.config.ts` builds nothing. It runs the migrations, then the web server on port 8100 and a queue worker.
- `e2e/auth.spec.ts` is the pattern to follow.
- `e2e/mailbox.ts`: `emailTo(request, address, subject)` reads an email from Mailpit.

## Rules

- Find each text by its English wording, the same as in the code. The browser asks for English.
- Use a new email address in each run (`e2e-${randomUUID()}@example.com`). The tests share one database.
- Find elements by role and label, not by CSS class.
- After a link to another page, wait for the heading of that page before you fill a field. Two pages can have a field with the same label.
- The rate limits count by IP address, and all tests come from one address. For example, the application permits 6 sign-ups each minute (`src/http/limits.rs`). Use one account for more than one step where you can.
- Write one test for one story, and use `test.step` for its parts.

## Run

Postgres and Mailpit must run (`npm run services:up`). The first time, install the browser: `npx playwright install --with-deps chromium`.

```sh
npm run test:e2e
```

When a test fails, open the trace or the screenshot in `test-results/` before you change the test.
