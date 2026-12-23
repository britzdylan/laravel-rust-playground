import assert from 'node:assert/strict';
import { test } from 'node:test';

import { accepts } from './check.mjs';

test('a requirement accepts the versions that Cargo accepts', () => {
    const cases = [
        ['^0.4', '0.4.9', true],
        ['^0.4', '0.5.0', false],
        ['^0.4.2', '0.4.1', false],
        ['^1.2', '1.9.0', true],
        ['^1.2', '2.0.0', false],
        ['^0.0.3', '0.0.4', false],
        ['0.4', '0.4.1', true],
        ['~1.2', '1.2.7', true],
        ['~1.2', '1.3.0', false],
        ['>=0.4, <0.6', '0.5.0', true],
        ['>=0.4, <0.6', '0.6.0', false],
        ['=0.4.0', '0.4.1', false],
        ['*', '9.0.0', true],
    ];

    for (const [requirement, version, expected] of cases) {
        assert.equal(accepts(requirement, version), expected, `${requirement} ${version}`);
    }
});
