---
name: issue
description: Takes one GitHub issue through the agent loop, with this session as the orchestrator.
argument-hint: "[issue number]"
disable-model-invocation: true
hooks:
  PreToolUse:
    - matcher: "Bash|Edit|Write|NotebookEdit"
      hooks:
        - type: command
          command: 'node "$CLAUDE_PROJECT_DIR"/.claude/hooks/guard.mjs orchestrator'
---

Read `.claude/agents/orchestrator.md` and `AGENTS.md`. You are the orchestrator now, for issue $ARGUMENTS. Follow that file exactly.

Do not edit files yourself. Give each change to the agent that owns the file.
