#!/usr/bin/env node
// PreToolUse guard of the agent loop: `node .claude/hooks/guard.mjs <agent>`. It limits the files that an agent
// edits and the commands that it runs. Exit code 2 refuses the call, and the text on stderr goes to the agent.
// It stops mistakes, it is not a sandbox: a build or a test of an agent that edits code can still write files.
import { isAbsolute, relative, resolve, sep } from 'node:path';

/** The files that each agent owns, as paths from the project folder. `docs/agent-loop.md` has the same table. */
const AREAS = {
    orchestrator: [],
    reviewer: [],
    'story-planner': [/^docs\/specs\//],
    backend: [
        /^(src|database)\//,
        /^resources\/views\//,
        /^packages\/[^/]+\/(src\/|Cargo\.toml$)/,
        /^\.(cargo|agents\/skills)\//,
        /^(Cargo\.toml|Cargo\.lock|build\.rs|rust-toolchain\.toml|rustfmt\.toml)$/,
        /^(Dockerfile|\.dockerignore|docker-compose\.yml|\.env\.example|\.env\.production\.example)$/,
        /^(AGENTS\.md|README\.md|DEPLOY\.md)$/,
    ],
    frontend: [
        /^resources\/(js|css)\//,
        /^public\//,
        /^(package\.json|package-lock\.json|vite\.config\.ts|tsconfig\.json|components\.json)$/,
    ],
    translator: [/^resources\/lang\//],
    tester: [/^(tests|e2e)\//, /^packages\/[^/]+\/tests\//, /^playwright\.config\.ts$/],
};

/** These agents run only the commands in `RULES`. */
const LIMITED = ['orchestrator', 'reviewer', 'story-planner'];

const CHANGES_GIT =
    /\bgit\b[^;&|\n]*?\s(commit|push|checkout|switch|reset|restore|stash|clean|rebase|merge|cherry-pick|revert)(\s|$)/;
const READS_CHANGES = /\bgit\b[^;&|\n]*?\s(diff|show|log|blame|format-patch)(\s|$)/;
const SAFE_VARIABLES = /^(CI|DATABASE_URL|POSTGRES_PORT|MAILPIT_SMTP_PORT|MAILPIT_UI_PORT|CARGO_TERM_COLOR)=/;
const NPM_SCRIPTS = ['build', 'build:ssr', 'check', 'test:e2e', 'types:check'];

const any = () => true;
const without = (args, pattern) => !args.some((arg) => pattern.test(arg));

/** A rule for each program that a limited agent may run. `lead` is true for the orchestrator. */
const RULES = {
    cat: any,
    cd: any,
    cut: any,
    diff: any,
    echo: any,
    grep: any,
    head: any,
    jq: any,
    ls: any,
    pg_isready: any,
    printf: any,
    pwd: any,
    tail: any,
    test: any,
    tr: any,
    true: any,
    wc: any,
    which: any,
    find: (args) => without(args, /^-(delete|exec|execdir|ok|okdir|fls|fprint0?|fprintf)$/),
    rg: (args) => without(args, /^--pre(=|$)/),
    sort: (args) => without(args, /^(-[a-z]*o|--output)/),
    node: ([script = '']) => /^\.agents\/skills\/[\w./-]+\.mjs$/.test(script) && !script.includes('..'),
    docker: ([first, second], lead) => lead && first === 'compose' && ['up', 'ps', 'logs'].includes(second),
    git: allowGit,
    gh: allowGh,
    cargo: allowCargo,
    npm: allowNpm,
};

function allowGit(args, lead) {
    const [command, ...rest] = args[0] === '--no-pager' ? args.slice(1) : args;

    if (!without(rest, /^(--output|--upload-pack|--ext-diff|--open-files-in-pager|-O)/)) {
        return false;
    }
    if (
        ['blame', 'diff', 'grep', 'log', 'ls-files', 'ls-remote', 'merge-base', 'rev-parse', 'show', 'status'].includes(
            command,
        )
    ) {
        return true;
    }
    if (command === 'branch') {
        return rest.every((arg) => /^(-a|-r|-v|-vv|--all|--remotes|--list|--show-current)$/.test(arg));
    }
    if (!lead) {
        return false;
    }
    if (command === 'switch') {
        return without(rest, /^(-[a-zA-Z]*[fCm]|--force|--discard-changes|--merge|--orphan)/);
    }
    if (command === 'push') {
        return without(rest, /^(-[a-z]*[fd]|--force|--delete|--mirror|--all|--prune|\+|:)|(^|:|\/)(main|master)$/);
    }

    return ['add', 'commit', 'fetch'].includes(command);
}

function httpMethod(args) {
    const flag = args.findIndex((arg) => /^(-X|--method)/.test(arg));

    if (flag !== -1) {
        return (args[flag].replace(/^(-X|--method)=?/, '') || args[flag + 1] || '').toUpperCase();
    }

    return args.some((arg) => /^(-f|-F|--field|--raw-field|--input)/.test(arg)) ? 'POST' : 'GET';
}

function allowGh([group, ...args], lead) {
    if (group === 'api') {
        if (args.includes('graphql') || args.some((arg) => /^\/?repos\/\S*\/merges?($|[/?])/.test(arg))) {
            return false;
        }

        return lead ? !['DELETE', 'PUT'].includes(httpMethod(args)) : httpMethod(args) === 'GET';
    }
    if (group !== 'issue' && group !== 'pr') {
        return false;
    }

    return (
        ['view', 'list', 'diff', 'checks'].includes(args[0]) ||
        (lead && ['create', 'comment', 'edit'].includes(args[0]))
    );
}

function allowCargo([command, ...args]) {
    if (!without(args, /^--(fix|config|allow-dirty)/)) {
        return false;
    }
    if (command === 'fmt') {
        return args.includes('--check');
    }
    if (command === 'run') {
        return args.includes('--') && ['list', 'route:list'].includes(args[args.indexOf('--') + 1]);
    }

    return ['build', 'check', 'clippy', 'info', 'metadata', 'pkgid', 'search', 'test', 'tree'].includes(command);
}

function allowNpm([command, ...args], lead) {
    if (!without(args, /^--fix/)) {
        return false;
    }
    if (command === 'run') {
        return NPM_SCRIPTS.includes(args[0]) || (lead && args[0] === 'services:up');
    }

    return ['info', 'ls', 'search', 'view'].includes(command) || (lead && command === 'ci');
}

/** Split a command line into commands and words. `null` when the line can write a file or hide a command. */
function parse(line) {
    const commands = [];
    let words = [];
    let word = null;
    let quote = '';
    const endWord = () => {
        if (word !== null) {
            words.push(word);
        }
        word = null;
    };
    const endCommand = () => {
        endWord();
        if (words.length > 0) {
            commands.push(words);
        }
        words = [];
    };

    for (let i = 0; i < line.length; i++) {
        const char = line[i];

        if (quote === "'") {
            if (char === quote) {
                quote = '';
            } else {
                word += char;
            }
        } else if (char === '\\') {
            const next = line[++i] ?? '';
            if (next !== '\n') {
                word = (word ?? '') + next;
            }
        } else if (char === '`' || (char === '$' && line[i + 1] === '(')) {
            return null;
        } else if (quote === '"') {
            if (char === quote) {
                quote = '';
            } else {
                word += char;
            }
        } else if (char === '"' || char === "'") {
            quote = char;
            word ??= '';
        } else if (char === ' ' || char === '\t') {
            endWord();
        } else if (';&|\n()'.includes(char)) {
            endCommand();
        } else if (char === '<') {
            if (line[i + 1] === '<' || line[i + 1] === '(') {
                return null;
            }
            endWord();
        } else if (char === '>') {
            // Only `2>&1` and `>/dev/null` write no file.
            const harmless = /^>>?\s*(&[12]|\/dev\/null)(?=$|[\s;&|)])/.exec(line.slice(i));
            if (!harmless) {
                return null;
            }
            if (/^\d$/.test(word ?? '')) {
                word = null;
            }
            endWord();
            i += harmless[0].length - 1;
        } else {
            word = (word ?? '') + char;
        }
    }

    if (quote) {
        return null;
    }
    endCommand();

    return commands;
}

function allowed(words, lead) {
    const start = words.findIndex((word) => !SAFE_VARIABLES.test(word));
    const [program, ...args] = start === -1 ? [] : words.slice(start);

    return program === undefined || (Object.hasOwn(RULES, program) && RULES[program](args, lead));
}

function checkCommand(agent, command) {
    if (!LIMITED.includes(agent)) {
        if (CHANGES_GIT.test(command)) {
            return 'Only the orchestrator commits and changes branches. All agents share one working tree.';
        }
        if (agent === 'tester' && READS_CHANGES.test(command)) {
            return 'Write the tests from the spec, not from the changes of the other agents.';
        }

        return null;
    }

    const commands = parse(command);

    if (commands === null) {
        return 'This command can write a file or hide a command. Do not use `>`, `$( )`, backticks or a here-document. Put a text that has these signs in single quotes.';
    }

    const refused = commands.find((words) => !allowed(words, agent === 'orchestrator'));

    return refused ? `${agent} may not run: ${refused.join(' ')}. Give a change to the agent that owns it.` : null;
}

function checkFile(agent, input) {
    const file = input.tool_input?.file_path ?? input.tool_input?.notebook_path;

    if (!file) {
        return null;
    }
    if (AREAS[agent].length === 0) {
        return `${agent} does not edit files. Give the change to the agent that owns the file.`;
    }

    const root = process.env.CLAUDE_PROJECT_DIR || input.cwd;
    const path = relative(root, resolve(root, file)).split(sep).join('/');
    const owns = (name) => AREAS[name].some((area) => area.test(path));

    // A file outside the project, such as a temporary file, has no owner.
    if (path.startsWith('../') || isAbsolute(path) || owns(agent)) {
        return null;
    }

    const owner = Object.keys(AREAS).find(owns);

    return `${agent} does not own ${path}. ${owner ? `It belongs to ${owner}.` : 'No agent owns it.'} Say this in your answer.`;
}

function check(agent, input) {
    if (!Object.hasOwn(AREAS, agent)) {
        return `The guard does not know the agent "${agent}".`;
    }
    // A hook of the main thread also runs on the calls of its sub-agents. Each sub-agent has its own guard.
    if (agent === 'orchestrator' && input.agent_id) {
        return null;
    }

    return input.tool_name === 'Bash' ? checkCommand(agent, input.tool_input?.command ?? '') : checkFile(agent, input);
}

function refuse(reason) {
    process.stderr.write(`${reason}\n`);
    process.exit(2);
}

// Fail closed: a hook that stops with any other exit code lets the call through.
try {
    let text = '';
    for await (const chunk of process.stdin) {
        text += chunk;
    }

    const reason = check(process.argv[2], JSON.parse(text));

    if (reason) {
        refuse(reason);
    }
} catch (error) {
    refuse(`The guard failed: ${error.message}`);
}
