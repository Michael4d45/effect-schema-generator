import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { resolveBinary, resolveRustBinary } from './resolve-binary.js';
import { laravelDataTypes, rustDataTypes } from './vite.js';

function fixture(t, config, text, patterns, pluginFactory = laravelDataTypes) {
    const root = mkdtempSync(join(tmpdir(), 'effect-test-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    mkdirSync(join(root, 'config'));
    writeFileSync(join(root, config), text);
    const binary = join(root, 'generator');
    writeFileSync(
        binary,
        '#!/bin/sh\ntest "$1" = transform && test "$2" = --config && test -f "$3"\n',
        { mode: 0o755 },
    );
    const plugin = pluginFactory({ config, binary, patterns });
    plugin.configResolved({ root });
    let calls = 0;
    const ctx = {
        info() {
            calls++;
        },
        error: assert.fail,
    };
    return {
        root,
        async update(path) {
            await plugin.handleHotUpdate.call(ctx, { file: join(root, path) });
            return calls;
        },
    };
}

test('TOML paths resolve from config and refresh on edits', async (t) => {
    const { root, update } = fixture(
        t,
        'config/types.toml',
        `
        # data_paths = ["ignored"]
        data_paths = ['../app/Data']
        enum_paths = ["Enums"]
    `,
    );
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
    const { update } = fixture(t, 'config/types.toml', 'data_paths = ["Data"]', [
        'app/**/*.php',
    ]);
    assert.equal(await update('config/Data/User.php'), 0);
    assert.equal(await update('app/User.php'), 1);
});

test('rustDataTypes watches sources from TOML and refreshes on config edits', async (t) => {
    const { root, update } = fixture(
        t,
        'effect-schema.toml',
        `
        sources = ["src/features", "src/models.rs"]
        roots = ["SessionInfo"]
        output_directory = "resources/js/schemas"
    `,
        undefined,
        rustDataTypes,
    );
    assert.equal(await update('src/features/auth/responses.rs'), 1);
    assert.equal(await update('src/models.rs'), 2);
    assert.equal(await update('src/features/auth/notes.md'), 2);
    assert.equal(await update('src/other.rs'), 2);
    writeFileSync(
        join(root, 'effect-schema.toml'),
        'sources = ["src/contracts"]\nroots = ["SessionInfo"]\noutput_directory = "resources/js/schemas"\n',
    );
    assert.equal(await update('effect-schema.toml'), 3);
    assert.equal(await update('src/features/auth/responses.rs'), 3);
    assert.equal(await update('src/contracts/mod.rs'), 4);
});

test('resolveRustBinary prefers EFFECT_SCHEMA_RUST_BIN then EFFECT_SCHEMA_BIN', (t) => {
    const root = mkdtempSync(join(tmpdir(), 'effect-bin-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    const rustBin = join(root, 'custom-rust');
    const sharedBin = join(root, 'custom-shared');
    writeFileSync(rustBin, '#!/bin/sh\n', { mode: 0o755 });
    writeFileSync(sharedBin, '#!/bin/sh\n', { mode: 0o755 });

    const prevRust = process.env.EFFECT_SCHEMA_RUST_BIN;
    const prevShared = process.env.EFFECT_SCHEMA_BIN;
    t.after(() => {
        if (prevRust === undefined) delete process.env.EFFECT_SCHEMA_RUST_BIN;
        else process.env.EFFECT_SCHEMA_RUST_BIN = prevRust;
        if (prevShared === undefined) delete process.env.EFFECT_SCHEMA_BIN;
        else process.env.EFFECT_SCHEMA_BIN = prevShared;
    });

    process.env.EFFECT_SCHEMA_BIN = sharedBin;
    delete process.env.EFFECT_SCHEMA_RUST_BIN;
    assert.equal(resolveBinary(root), sharedBin);
    assert.equal(resolveRustBinary(root), sharedBin);

    process.env.EFFECT_SCHEMA_RUST_BIN = rustBin;
    assert.equal(resolveBinary(root), sharedBin);
    assert.equal(resolveRustBinary(root), rustBin);
});
