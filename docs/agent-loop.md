# The agent loop

One command takes a GitHub issue to a pull request. You merge it.

In a terminal:

```bash
npm run issue -- 11
```

In a Claude Code web session, or in a session that is open:

```
/issue 11
```

Claude Code asks for permission as usual. To accept file edits without a question, add `--permission-mode acceptEdits` to the terminal command.

## Agents

| Agent | Work | Edits | Skills |
| --- | --- | --- | --- |
| `orchestrator` | Manages the loop, reviews the spec, asks you, commits, opens the pull request | nothing | `checking-framework-version` |
| `story-planner` | Writes the spec from the issue | `docs/specs/` | `writing-laravel-rust-apps`, `checking-for-packages` |
| `backend` | Rust, database, mail views, configuration, framework upgrades | `src/`, `database/`, `resources/views/`, `packages/`, project files | framework, database, validation, auth, queues |
| `frontend` | React and TypeScript | `resources/js/`, `resources/css/`, `public/`, npm and Vite files | `inertia-frontend` |
| `translator` | Adds and checks all texts | `resources/lang/` | `translating-the-application` |
| `tester` | Writes and runs all tests from the spec | `tests/`, `e2e/`, `playwright.config.ts` | `testing-laravel-rust-apps`, `writing-browser-tests` |
| `reviewer` | Compares the changes with the spec | nothing | framework, validation, auth |

## Steps

1. Make a branch from `master`.
2. Check the framework version. Upgrade first, in its own commit, when each package supports the new release.
3. `story-planner` writes `docs/specs/<number>-<name>.md`. The orchestrator reviews it and asks you the open questions.
4. `backend`, then `frontend`. An agent without tasks does not run.
5. `translator`.
6. `tester`. A failure goes back to the agent that owns the code.
7. `reviewer`. A finding goes back in the same way.
8. All checks run on your computer.
9. Pull request.

After 3 rounds without success, the orchestrator stops and asks you.

## Guards

**The guards run only in a folder that you trust.** When Claude Code asks if you trust the folder of the project, accept. Until then, the agents run without their guards.

`.claude/hooks/guard.mjs` refuses an edit outside the area of an agent. For the orchestrator, the planner and the reviewer it also permits only a list of commands. Only the orchestrator commits and changes branches.

The guard stops mistakes. It is not a sandbox: a build or a test that an agent runs can still write files. The orchestrator checks the changed files after each agent.

With `/issue`, the guard stays on until the end of that session. Start a new session, or use `/clear`, for other work.

## Change the loop

- The agents are in `.claude/agents/`.
- The skills are in `.agents/skills/`, with a link in `.claude/skills/`. On Windows, set `git config core.symlinks true` before you clone.
- The area of each agent is `AREAS` in the guard. Change the table above at the same time.
- No agent edits `.claude/`.

Test the guard and the version check:

```bash
npm run test:agents
```
