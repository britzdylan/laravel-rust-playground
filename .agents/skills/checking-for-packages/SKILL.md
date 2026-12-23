---
name: checking-for-packages
description: Looks for a package before a feature is built, and decides whether to use it or to build. Use when a spec or a change adds a new feature or a new screen part.
---

# Look for a package before you build

Do not add a package while you decide.

## Steps

1. Write the requirements of the feature as a list, one line each.
2. Look in this order:
   1. The framework. Search its documents (`node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`). If the framework has the feature, use it.
   2. What the application has: `Cargo.toml`, `package.json`, `packages/`.
   3. Rust: `cargo search <words>` and `cargo info <name>`. Search for `laravel-rust <words>` too.
   4. Frontend: shadcn/ui for screen parts, then npm (`npm search <words>`, `npm view <name>`).
3. Read the documents of each candidate. Mark each requirement **met**, **partly** or **not met**. Do not trust the name or the summary.
4. Estimate the share of the work that we must still write.

## Decision

| Work that we must write | Decision |
| --- | --- |
| 10% or less | Use the package. |
| More than 10%, less than 20% | Ask the owner. |
| 20% or more | Build the feature. |

A package is a candidate only when it also:

- supports the `laravel-rust` version that the application uses (for a Rust package of the framework),
- has a permissive license (MIT, Apache-2.0, BSD or ISC),
- has a release in the last 12 months.

## Record

Write the requirements, the candidates, what each meets, the share and the decision. "No candidate" is a correct result: say where you looked.
