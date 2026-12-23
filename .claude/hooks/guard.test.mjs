import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const guard = fileURLToPath(new URL('guard.mjs', import.meta.url));
const root = '/project';

function allows(agent, input) {
    const run = spawnSync(process.execPath, [guard, agent], {
        input: typeof input === 'string' ? input : JSON.stringify(input),
        env: { ...process.env, CLAUDE_PROJECT_DIR: root },
        encoding: 'utf8',
    });

    assert.ok(run.status === 0 || run.status === 2, run.stderr);

    return run.status === 0;
}

const bash = (command) => ({ tool_name: 'Bash', tool_input: { command } });
const edit = (path) => ({ tool_name: 'Edit', tool_input: { file_path: `${root}/${path}` } });

test('each agent edits only its own files', () => {
    const owners = {
        'src/routes/web.rs': 'backend',
        'database/migrations/x.rs': 'backend',
        'resources/views/mail/base.html': 'backend',
        'Cargo.toml': 'backend',
        'resources/js/pages/Dashboard.tsx': 'frontend',
        'package.json': 'frontend',
        'resources/lang/en.json': 'translator',
        'tests/unit/main.rs': 'tester',
        'e2e/auth.spec.ts': 'tester',
        'docs/specs/11-profile.md': 'story-planner',
        '.claude/settings.json': null,
        '.github/workflows/ci.yml': null,
    };
    const agents = ['orchestrator', 'story-planner', 'backend', 'frontend', 'translator', 'tester', 'reviewer'];

    for (const [path, owner] of Object.entries(owners)) {
        for (const agent of agents) {
            assert.equal(allows(agent, edit(path)), agent === owner, `${agent} ${path}`);
        }
    }
});

test('a path cannot leave the area of an agent', () => {
    assert.equal(allows('tester', edit('tests/../src/app.rs')), false);
});

test('an agent that edits may write a temporary file, the orchestrator may not', () => {
    const temporary = { tool_name: 'Write', tool_input: { file_path: '/tmp/notes.txt' } };

    assert.equal(allows('backend', temporary), true);
    assert.equal(allows('orchestrator', temporary), false);
});

test('the orchestrator reads, runs the checks and makes the pull request', () => {
    const commands = [
        'gh issue view 11',
        'gh api repos/o/r/issues/11 --jq .body',
        'git status --short && git diff origin/master --stat | head -20',
        'git fetch origin master && git switch -c issue/11-profile origin/master',
        "git add -A && git commit -m 'feat: add the profile page' -m 'Closes #11 (see `docs`)'",
        'git push -u origin issue/11-profile',
        "gh pr create --title 'feat: profile' --body 'Line one\nLine two > three'",
        "gh api repos/o/r/pulls -f title='x' -f head=issue/11 -f base=master",
        'node .agents/skills/checking-framework-version/scripts/check.mjs',
        'cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test 2>&1 | tail -50',
        'npm run types:check; npm run check; npm run build; npm run test:e2e',
        'rg -n "fn show" src >/dev/null',
    ];

    for (const command of commands) {
        assert.equal(allows('orchestrator', bash(command)), true, command);
    }
});

test('the orchestrator cannot change files, force a push or merge', () => {
    const commands = [
        'echo x > src/app.rs',
        'cat a >> AGENTS.md',
        'sed -i s/a/b/ src/app.rs',
        'rm -rf src',
        'ls | tee out.txt',
        'cargo fmt',
        'cargo clippy --fix',
        'npm run check:fix',
        'npm run check -- --fix',
        'git checkout -- src/app.rs',
        'git reset --hard origin/master',
        'git switch -f master',
        'git push origin master',
        'git push origin HEAD:master',
        'git push --force origin issue/11',
        'git -c alias.x=!sh x',
        'git diff --output=patch.txt',
        'gh pr merge 5',
        'gh api -X PUT repos/o/r/pulls/5/merge',
        'gh api repos/o/r/merges -f base=master -f head=x',
        'echo "$(rm -rf src)"',
        'find . -name x -delete',
        "bash -c 'rm x'",
        'node -e "1"',
        "cat <<'EOF' | sh\nrm x\nEOF",
    ];

    for (const command of commands) {
        assert.equal(allows('orchestrator', bash(command)), false, command);
    }
});

test('the planner and the reviewer only read', () => {
    for (const agent of ['story-planner', 'reviewer']) {
        assert.equal(allows(agent, bash('git diff origin/master && cargo test && cargo search webhooks')), true);
        assert.equal(allows(agent, bash('gh api repos/o/r/issues/11')), true);
        assert.equal(allows(agent, bash('git add -A')), false);
        assert.equal(allows(agent, bash('gh api repos/o/r/issues -f title=x')), false);
        assert.equal(allows(agent, bash('gh pr create --title x')), false);
    }
});

test('an agent that edits runs any command, but it does not commit', () => {
    assert.equal(allows('backend', bash('cargo fmt && echo ok > /tmp/x && git diff')), true);
    assert.equal(allows('backend', bash('git commit -am x')), false);
    assert.equal(allows('frontend', bash('git -C . checkout -- .')), false);
});

test('the tester does not read the changes of the other agents', () => {
    assert.equal(allows('tester', bash('cargo test && git status')), true);
    assert.equal(allows('tester', bash('git diff origin/master')), false);
});

test('a hook of the main thread leaves the calls of sub-agents to their own guard', () => {
    assert.equal(allows('orchestrator', { ...edit('src/app.rs'), agent_id: 'a1', agent_type: 'backend' }), true);
    assert.equal(allows('orchestrator', { ...bash('cargo fmt'), agent_id: 'a1', agent_type: 'backend' }), true);
});

test('the guard refuses when it cannot decide', () => {
    assert.equal(allows('unknown-agent', bash('ls')), false);
    assert.equal(allows('backend', 'not json'), false);
});
