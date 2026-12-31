export {
    laravelDataTypes,
    rustDataTypes,
    type LaravelDataTypesOptions,
    type RustDataTypesOptions,
} from './vite.js';

export function isMusl(): boolean;
export function platformPackageNames(): string[];
export function resolveBinary(
    projectRoot?: string,
    binaryName?: 'effect-schema' | 'effect-schema-rust',
): string;
export function resolveRustBinary(projectRoot?: string): string;
