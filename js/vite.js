import { execFile } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import osPath from 'node:path';
import { promisify } from 'node:util';
import { minimatch } from 'minimatch';
import { parse as parseToml } from 'smol-toml';
import { resolveBinary } from './resolve-binary.js';

const execFileAsync = promisify(execFile);

const normalize = (path) => path.replaceAll('\\', '/');

const watchDirectories = (configPath) => {
    if (!existsSync(configPath)) return [];
    const text = readFileSync(configPath, 'utf8');
    const config = configPath.endsWith('.json') ? JSON.parse(text) : parseToml(text);
    const base = osPath.dirname(configPath);
    return [...(config.data_paths ?? []), ...(config.enum_paths ?? [])].map(
        (dir) => normalize(osPath.join(osPath.resolve(base, dir), osPath.sep)),
    );
};

/**
 * Vite plugin: spawn `effect-schema transform --config <file>` on build and PHP HMR.
 * Does not boot Laravel.
 *
 * @param {{ config?: string, binary?: string, patterns?: string[] }} [options]
 * @returns {import('vite').Plugin}
 */
export const laravelDataTypes = ({
    config = 'effect-schema.toml',
    binary,
    patterns,
} = {}) => {
    let root = process.cwd();
    let configPath = osPath.resolve(root, config);
    let directories = [];
    let globs;
    let bin = binary ?? '';

    const runCommand = async (pluginContext) => {
        try {
            await execFileAsync(bin, ['transform', '--config', configPath], {
                cwd: root,
            });
            pluginContext.info('[effect-schema] TypeScript types generated.');
        } catch (error) {
            const e = error;
            const details = [e.message || '', e.stdout || '', e.stderr || '']
                .filter(Boolean)
                .join('\n');
            pluginContext.error(
                '[effect-schema] Failed to generate types:\n' + details,
            );
        }
    };

    return {
        name: 'laravel-data-types',
        enforce: 'pre',
        configResolved(resolved) {
            root = resolved.root;
            configPath = osPath.resolve(root, config);
            bin = binary ?? resolveBinary(root);
            globs = patterns?.map((pattern) => normalize(osPath.resolve(root, normalize(pattern))));
            if (!globs) directories = watchDirectories(configPath);
        },
        buildStart() {
            return runCommand(this);
        },
        async handleHotUpdate({ file }) {
            const path = normalize(file);
            if (path === normalize(configPath)) {
                if (!globs) directories = watchDirectories(configPath);
            } else if (globs) {
                if (!globs.some((glob) => minimatch(path, glob))) return;
            } else if (
                !path.endsWith('.php') ||
                path.endsWith('.blade.php') ||
                !directories.some((dir) => path.startsWith(dir))
            ) {
                return;
            }
            await runCommand(this);
        },
    };
};
