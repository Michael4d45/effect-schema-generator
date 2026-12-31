import { createRequire } from 'node:module';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const require = createRequire(import.meta.url);
const packageRoot = path.dirname(fileURLToPath(import.meta.url));

export const isMusl = () => {
    if (process.platform !== 'linux') {
        return false;
    }
    try {
        const glibcVersion = process.report?.getReport?.()?.header?.glibcVersionRuntime;
        if (typeof glibcVersion === 'string' && glibcVersion.length > 0) {
            return false;
        }
        if (glibcVersion === undefined && process.report?.getReport) {
            return true;
        }
    } catch {
        // fall through to linker checks
    }
    return (
        existsSync('/lib/ld-musl-x86_64.so.1') ||
        existsSync('/lib/ld-musl-aarch64.so.1')
    );
};

const bundledBinaryDirs = () => {
    const { platform, arch } = process;
    if (platform === 'linux') {
        const musl = `linux-${arch}-musl`;
        const gnu = `linux-${arch}-gnu`;
        return isMusl() ? [musl] : [gnu, musl];
    }
    if (platform === 'darwin') {
        return [`darwin-${arch}`];
    }
    if (platform === 'win32') {
        return [`win32-${arch}`];
    }
    return [];
};

export const platformPackageNames = () => {
    const { platform, arch } = process;
    if (platform === 'linux') {
        const musl = `@michael4d45/effect-schema-generator-linux-${arch}-musl`;
        const gnu = `@michael4d45/effect-schema-generator-linux-${arch}-gnu`;
        return isMusl() ? [musl] : [gnu, musl];
    }
    if (platform === 'darwin') {
        return [`@michael4d45/effect-schema-generator-darwin-${arch}`];
    }
    if (platform === 'win32') {
        return [`@michael4d45/effect-schema-generator-win32-${arch}`];
    }
    return [];
};

const executableName = (binaryName) =>
    process.platform === 'win32' ? `${binaryName}.exe` : binaryName;

const binaryFromPackage = (pkgName, binaryName) => {
    try {
        const pkgJson = require.resolve(`${pkgName}/package.json`);
        const bin = path.join(path.dirname(pkgJson), executableName(binaryName));
        return existsSync(bin) ? bin : null;
    } catch {
        return null;
    }
};

/**
 * Resolve a native effect-schema binary (`effect-schema` or `effect-schema-rust`)
 * for this platform.
 * @param {string} [projectRoot]
 * @param {'effect-schema' | 'effect-schema-rust'} [binaryName='effect-schema']
 * @returns {string}
 */
export const resolveBinary = (projectRoot, binaryName = 'effect-schema') => {
    const envVars =
        binaryName === 'effect-schema-rust'
            ? ['EFFECT_SCHEMA_RUST_BIN', 'EFFECT_SCHEMA_BIN']
            : ['EFFECT_SCHEMA_BIN'];
    for (const envVar of envVars) {
        const fromEnv = process.env[envVar];
        if (fromEnv && existsSync(fromEnv)) {
            return fromEnv;
        }
    }

    const binName = executableName(binaryName);

    for (const pkgName of platformPackageNames()) {
        const fromPkg = binaryFromPackage(pkgName, binaryName);
        if (fromPkg) {
            return fromPkg;
        }
    }

    for (const dir of bundledBinaryDirs()) {
        const bundled = path.join(packageRoot, 'binaries', dir, binName);
        if (existsSync(bundled)) {
            return bundled;
        }
    }

    const crateRoot = path.resolve(packageRoot, '..');
    for (const candidate of [
        path.join(crateRoot, 'target/release', binName),
        path.join(crateRoot, 'target/debug', binName),
    ]) {
        if (existsSync(candidate)) {
            return candidate;
        }
    }

    if (projectRoot && binaryName === 'effect-schema') {
        const vendorBin = path.join(projectRoot, 'vendor/bin', binName);
        if (existsSync(vendorBin)) {
            return vendorBin;
        }
    }

    const expected = platformPackageNames()[0] ?? 'this platform';
    const overrideHint =
        binaryName === 'effect-schema-rust'
            ? 'EFFECT_SCHEMA_RUST_BIN or EFFECT_SCHEMA_BIN'
            : 'EFFECT_SCHEMA_BIN';
    throw new Error(
        `Native ${binaryName} binary not found for ${process.platform}-${process.arch}` +
            `${process.platform === 'linux' ? ` (${isMusl() ? 'musl' : 'gnu'})` : ''}. ` +
            `npm install should pull @michael4d45/effect-schema-generator (binary for ${expected}). ` +
            `Set ${overrideHint} to override.`,
    );
};

/**
 * Resolve the native Rust DTO generator (`effect-schema-rust`) for this platform.
 * @param {string} [projectRoot]
 * @returns {string}
 */
export const resolveRustBinary = (projectRoot) =>
    resolveBinary(projectRoot, 'effect-schema-rust');
