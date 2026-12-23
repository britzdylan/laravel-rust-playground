---
name: checking-framework-version
description: Checks if a newer laravel-rust release is out and if the packages of the application support it. Use before work on each issue.
---

# Check the framework version

Laravel for Rust is young and has new releases often. Do this before work on each issue.

```sh
node .agents/skills/checking-framework-version/scripts/check.mjs
```

The last line is the result:

- `RESULT: up-to-date`: continue with the issue.
- `RESULT: upgrade`: upgrade first, with the `upgrading-laravel-rust` skill. When all checks pass, commit the upgrade alone (`build: upgrade laravel-rust to <version>`). Then start the issue.
- `RESULT: blocked`: a package does not support the new release. Do not upgrade. Continue with the current version, and say in the pull request which package stops the upgrade.

If the script fails, say this. Do not guess the result.
