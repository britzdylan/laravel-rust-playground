#!/usr/bin/env node
// Compare the laravel-rust version of the application with the newest release, and find the direct packages
// that do not support that release. The last line is the result: up-to-date, upgrade or blocked.
import { execFileSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';

const FRAMEWORK = 'laravel-rust';

const run = (program, args) => execFileSync(program, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
const numbers = (version) => version.split('.').map(Number);
const compare = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
const byVersion = (a, b) => compare(numbers(a.vers), numbers(b.vers));

/** True when a Cargo requirement, such as `^0.4` or `>=0.4, <0.6`, accepts `version`. */
export function accepts(requirement, version) {
    const actual = numbers(version);

    return requirement.split(',').every((part) => {
        if (part.trim() === '*') {
            return true;
        }

        const match = /^\s*(\^|~|>=|<=|>|<|=)?\s*(\d+(?:\.\d+){0,2})\s*$/.exec(part);

        if (!match) {
            return false;
        }

        const [, operator = '^', text] = match;
        const given = numbers(text);
        const low = [given[0], given[1] ?? 0, given[2] ?? 0];
        const order = compare(actual, low);

        if (operator === '>=') {
            return order >= 0;
        }
        if (operator === '>') {
            return order > 0;
        }
        if (operator === '<=') {
            return order <= 0;
        }
        if (operator === '<') {
            return order < 0;
        }
        if (operator === '=') {
            return given.every((number, i) => number === actual[i]);
        }

        // `~` keeps the major and minor numbers. `^` keeps all numbers up to the first that is not zero.
        const firstNotZero = given.findIndex((number) => number > 0) + 1;
        const kept = operator === '~' ? Math.min(2, given.length) : firstNotZero || given.length;

        return order >= 0 && actual.slice(0, kept).every((number, i) => number === low[i]);
    });
}

/** The releases of a crate, the oldest first, from the index of crates.io. */
function releases(name) {
    const lower = name.toLowerCase();
    const folder =
        lower.length > 3
            ? `${lower.slice(0, 2)}/${lower.slice(2, 4)}`
            : lower.length === 3
              ? `3/${lower[0]}`
              : `${lower.length}`;

    return run('curl', ['-fsSL', `https://index.crates.io/${folder}/${lower}`])
        .trim()
        .split('\n')
        .map((line) => JSON.parse(line))
        .filter((release) => !release.yanked && /^\d+\.\d+\.\d+$/.test(release.vers))
        .sort(byVersion);
}

/** The requirements that a release has for the framework. A dev dependency does not reach the application. */
function requirements(release) {
    return release.deps
        .filter((dep) => (dep.package ?? dep.name) === FRAMEWORK && dep.kind !== 'dev')
        .map((dep) => dep.req);
}

function main() {
    const current = run('cargo', ['pkgid', FRAMEWORK]).trim().split(/[@#]/).at(-1);
    const newest = releases(FRAMEWORK).at(-1).vers;

    console.log(`${FRAMEWORK} in use: ${current}`);
    console.log(`newest release: ${newest}`);

    if (compare(numbers(newest), numbers(current)) <= 0) {
        console.log('RESULT: up-to-date');
        return;
    }

    const metadata = JSON.parse(run('cargo', ['metadata', '--format-version', '1', '--no-deps']));
    const direct = new Set(
        metadata.packages
            .flatMap((member) => member.dependencies)
            .filter((dep) => dep.source?.startsWith('registry+') && dep.name !== FRAMEWORK)
            .map((dep) => dep.name),
    );
    let blocked = false;

    for (const name of [...direct].sort((a, b) => a.localeCompare(b))) {
        const history = releases(name).filter((release) => requirements(release).length > 0);

        if (history.length === 0) {
            continue;
        }

        const support = history.findLast((release) => requirements(release).every((req) => accepts(req, newest)));

        if (support) {
            console.log(`${name}: ${support.vers} supports ${newest}`);
        } else {
            const last = history.at(-1);
            console.log(`${name}: no release supports ${newest} (${last.vers} needs ${requirements(last).join(', ')})`);
            blocked = true;
        }
    }

    console.log(`RESULT: ${blocked ? 'blocked' : 'upgrade'}`);
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
    main();
}
