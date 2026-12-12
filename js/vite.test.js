import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { laravelDataTypes } from './vite.js';

function fixture(t, config, text, patterns) {
    const root = mkdtempSync(join(tmpdir(), 'effect-test-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    mkdirSync(join(root, 'config'));
    writeFileSync(join(root, config), text);
    const binary = join(root, 'generator');
    writeFileSync(binary, '#!/bin/sh\ntest "$1" = transform && test "$2" = --config && test -f "$3"\n', { mode: 0o755 });
    const plugin = laravelDataTypes({ config, binary, patterns });
    plugin.configResolved({ root });
    let calls = 0;
    const ctx = { info() { calls++; }, error: assert.fail };
    return {
        root,
        async update(path) {
            await plugin.handleHotUpdate.call(ctx, { file: join(root, path) });
            return calls;
        },
    };
}

test('TOML paths resolve from config and refresh on edits', async (t) => {
    const { root, update } = fixture(t, 'config/types.toml', `
        # data_paths = ["ignored"]
        data_paths = ['../app/Data']
        enum_paths = ["Enums"]
    `);
    assert.equal(await update('app/Data/User.php'), 1);
    assert.equal(await update('config/Enums/Role.php'), 2);
    assert.equal(await update('app/Data/view.blade.php'), 2);
    assert.equal(await update('ignored/User.php'), 2);
    writeFileSync(join(root, 'config/types.toml'), 'data_paths = ["New"]');
    assert.equal(await update('config/types.toml'), 3);
    assert.equal(await update('app/Data/User.php'), 3);
    assert.equal(await update('config/New/User.php'), 4);
});

test('JSON paths are literal directories', async (t) => {
    const { update } = fixture(t, 'types.json', '{"data_paths":["Data[1]"]}');
    assert.equal(await update('Data[1]/Nested/User.php'), 1);
    assert.equal(await update('Data[1]Other/User.php'), 1);
});

test('explicit patterns remain relative to the Vite root', async (t) => {
    const { update } = fixture(t, 'config/types.toml', 'data_paths = ["Data"]', ['app/**/*.php']);
    assert.equal(await update('config/Data/User.php'), 0);
    assert.equal(await update('app/User.php'), 1);
});
