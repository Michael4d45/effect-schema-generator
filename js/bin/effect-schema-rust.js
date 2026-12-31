#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import { resolveRustBinary } from '../resolve-binary.js';

let binary;
try {
    binary = resolveRustBinary(process.cwd());
} catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exit(1);
}

const result = spawnSync(binary, process.argv.slice(2), { stdio: 'inherit' });
if (result.error) {
    console.error(result.error.message);
    process.exit(1);
}
process.exit(result.status ?? 1);
