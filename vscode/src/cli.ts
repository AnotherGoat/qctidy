import { spawn, type ChildProcess } from 'child_process';
import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';
import * as vscode from 'vscode';

import { qiskitOutputChannel } from './qiskit';

const TIMEOUT_MS = 5000;

/** Output channel dedicated to QCTidy CLI and operations. */
export function cliOutputChannel(): vscode.OutputChannel {
    return qiskitOutputChannel();
}

export interface ResolvedExecutable {
    path: string;
    exists: boolean;
    isExplicit: boolean;
}

/**
 * Resolves the configured `qctidy.path`.
 *
 * If the path contains separators (`/` or `\`), it is treated as an explicit path,
 * expanding `~` to the home directory and resolving relative paths against the workspace.
 * On Windows, `.exe` is checked for existence without forcing the user to hardcode it.
 *
 * If there are no separators, it is treated as a command to be resolved via `PATH`.
 */
export function resolveQctidyExecutable(): ResolvedExecutable {
    const config = vscode.workspace.getConfiguration('qctidy');
    const rawPath = config.get<string>('path')?.trim() || 'qctidy';

    const hasSeparators = rawPath.includes('/') || rawPath.includes('\\');
    if (!hasSeparators) {
        return { path: rawPath, exists: true, isExplicit: false };
    }

    let resolved = rawPath;
    if (resolved === '~') {
        resolved = os.homedir();
    } else if (resolved.startsWith('~/') || resolved.startsWith('~\\')) {
        resolved = path.join(os.homedir(), resolved.slice(2));
    }

    if (!path.isAbsolute(resolved)) {
        const root = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
        resolved = root ? path.resolve(root, resolved) : path.resolve(resolved);
    }

    let exists = fs.existsSync(resolved);
    if (!exists && process.platform === 'win32') {
        const ext = path.extname(resolved).toLowerCase();
        if (!ext && fs.existsSync(`${resolved}.exe`)) {
            exists = true;
        }
    }

    return { path: resolved, exists, isExplicit: true };
}

export interface QctidyStatus {
    available: boolean;
    version?: string;
    executable: string;
    error?: string;
}

let cachedStatus: QctidyStatus | null = null;
let statusPromise: Promise<QctidyStatus> | null = null;

/** Invalidate the cached status of QCTidy. */
export function invalidateQctidyCache(): void {
    cachedStatus = null;
    statusPromise = null;
}

function probeVersion(executable: string): Promise<{ success: boolean; version?: string; error?: string }> {
    return new Promise((resolve) => {
        const child = spawn(executable, ['--version'], {
            shell: false,
            windowsHide: true,
        });

        let stdout = '';
        let stderr = '';
        let spawnError: Error | null = null;
        let timedOut = false;

        const timer = setTimeout(() => {
            timedOut = true;
            child.kill();
        }, TIMEOUT_MS);

        child.stdout?.setEncoding('utf8');
        child.stderr?.setEncoding('utf8');

        child.stdout?.on('data', (data: string) => {
            stdout += data;
        });

        child.stderr?.on('data', (data: string) => {
            stderr += data;
        });

        child.on('error', (err: Error) => {
            spawnError = err;
        });

        child.on('close', (code: number | null) => {
            clearTimeout(timer);
            if (timedOut) {
                resolve({ success: false, error: `Command timed out after ${TIMEOUT_MS}ms` });
                return;
            }
            if (spawnError) {
                resolve({ success: false, error: spawnError.message });
                return;
            }
            if (code !== 0) {
                resolve({ success: false, error: stderr.trim() || `Exit code ${code}` });
                return;
            }
            resolve({ success: true, version: stdout.trim() });
        });
    });
}

/**
 * Detects the configured QCTidy executable and tests availability with `qctidy --version`.
 *
 * Employs a timeout and caching mechanism similar to `qiskit.ts`.
 */
export async function detectQctidyVersion(forceRefresh = false): Promise<QctidyStatus> {
    if (!forceRefresh && cachedStatus !== null) {
        return cachedStatus;
    }
    if (statusPromise !== null) {
        return statusPromise;
    }

    statusPromise = (async () => {
        const log = cliOutputChannel();
        const resolved = resolveQctidyExecutable();
        log.appendLine(`Detecting QCTidy CLI: ${resolved.path} (explicit path: ${resolved.isExplicit})`);

        if (resolved.isExplicit && !resolved.exists) {
            const errorMsg = `Explicit path does not exist: ${resolved.path}`;
            log.appendLine(`  ${errorMsg}`);
            cachedStatus = {
                available: false,
                executable: resolved.path,
                error: errorMsg,
            };
            statusPromise = null;
            return cachedStatus;
        }

        const probe = await probeVersion(resolved.path);
        if (probe.success && probe.version) {
            log.appendLine(`  QCTidy version: ${probe.version}`);
            cachedStatus = {
                available: true,
                version: probe.version,
                executable: resolved.path,
            };
        } else {
            const errorMsg = probe.error ?? 'Unknown error';
            log.appendLine(`  QCTidy not available: ${errorMsg}`);
            cachedStatus = {
                available: false,
                executable: resolved.path,
                error: errorMsg,
            };
        }

        statusPromise = null;
        return cachedStatus;
    })();

    return statusPromise;
}

import type { CheckReport, CliError } from './diagnostics';

interface TrackedChild extends ChildProcess {
    wasCancelled?: boolean;
}

let activeCheckProcess: TrackedChild | null = null;

/** Error thrown when a `qctidy check` execution was superseded or cancelled. */
export class CancellationError extends Error {
    public readonly isCancelled = true;

    constructor(message = 'qctidy check execution cancelled') {
        super(message);
        this.name = 'CancellationError';
    }
}

/** Check if an error was caused by cancellation/superseding. */
export function isCancellationError(error: unknown): boolean {
    return error instanceof CancellationError
        || (typeof error === 'object' && error !== null && 'isCancelled' in error && (error as { isCancelled: boolean }).isCancelled === true);
}

/**
 * Automatically kills any currently running `qctidy check` process.
 */
export function killActiveCheck(): void {
    if (activeCheckProcess) {
        activeCheckProcess.wasCancelled = true;
        try {
            activeCheckProcess.kill();
        } catch {
            // Process may have already exited
        }
        activeCheckProcess = null;
    }
}

/**
 * Gets the configured timeout for `qctidy check` in seconds (default: 5).
 */
export function getCheckTimeoutSeconds(): number {
    const config = vscode.workspace.getConfiguration('qctidy');
    const timeout = config.get<number>('checkTimeout', 5);
    return typeof timeout === 'number' && timeout > 0 ? timeout : 5;
}

/**
 * Gets the configured timeout for `qctidy check` in milliseconds.
 */
export function getCheckTimeoutMs(): number {
    return getCheckTimeoutSeconds() * 1000;
}

export interface ExecuteOptions {
    stdin?: string;
    timeoutMs?: number;
    validExitCodes?: number[];
    onSpawn?: (child: ChildProcess) => void;
    timeoutMessage?: string;
}

/**
 * Executes QCTidy with an argument array without a shell (supporting paths with spaces),
 * and connects stdin when provided.
 */
export async function executeQctidy(args: string[], options: ExecuteOptions = {}): Promise<string> {
    const status = await detectQctidyVersion();
    if (!status.available) {
        throw new Error(`QCTidy CLI is not available: ${status.error || 'Executable not found'}`);
    }

    const executable = status.executable;
    const timeout = options.timeoutMs ?? 10000;
    const validExitCodes = options.validExitCodes ?? [0];

    return new Promise((resolve, reject) => {
        const child = spawn(executable, args, {
            shell: false,
            windowsHide: true,
        }) as TrackedChild;

        if (options.onSpawn) {
            options.onSpawn(child);
        }

        let stdout = '';
        let stderr = '';
        let spawnError: Error | null = null;
        let timedOut = false;

        const timer = setTimeout(() => {
            timedOut = true;
            child.kill();
        }, timeout);

        child.stdout?.setEncoding('utf8');
        child.stderr?.setEncoding('utf8');

        child.stdout?.on('data', (chunk: string) => {
            stdout += chunk;
        });

        child.stderr?.on('data', (chunk: string) => {
            stderr += chunk;
        });

        child.on('error', (err: Error) => {
            spawnError = err;
        });

        child.on('close', (code: number | null) => {
            clearTimeout(timer);
            if (child.wasCancelled) {
                reject(new CancellationError('qctidy process was cancelled'));
                return;
            }
            if (timedOut) {
                reject(new Error(options.timeoutMessage ?? `qctidy process timed out after ${timeout}ms`));
                return;
            }
            if (spawnError) {
                reject(spawnError);
                return;
            }
            if (code === null || !validExitCodes.includes(code)) {
                reject(new Error(stderr.trim() || `qctidy exited with code ${code}`));
                return;
            }
            resolve(stdout);
        });

        if (options.stdin !== undefined) {
            child.stdin?.end(options.stdin, 'utf8');
        } else {
            child.stdin?.end();
        }
    });
}

export interface RunCheckOptions {
    timeoutMs?: number;
}

/**
 * Runs `qctidy check --output-format json --color never --input-name <inputPath>`
 * passing `source` via stdin, accepting exit codes 0, 1, and 2.
 * Automatically kills any previously running check process before starting.
 */
export async function runCheck(
    source: string,
    inputPath: string,
    options: RunCheckOptions = {}
): Promise<CheckReport> {
    // 1. Automatically kill the previously running check process
    killActiveCheck();

    const timeoutMs = options.timeoutMs ?? getCheckTimeoutMs();
    const timeoutSeconds = Math.round(timeoutMs / 1000);

    try {
        const stdout = await executeQctidy(
            ['check', '--output-format', 'json', '--color', 'never', '--input-name', inputPath],
            {
                stdin: source,
                timeoutMs,
                timeoutMessage: `qctidy check timed out after ${timeoutSeconds}s`,
                validExitCodes: [0, 1, 2],
                onSpawn: (child) => {
                    activeCheckProcess = child as TrackedChild;
                },
            }
        );
        return JSON.parse(stdout) as CheckReport;
    } catch (error) {
        if (isCancellationError(error)) {
            throw error;
        }
        if (error instanceof SyntaxError) {
            throw new Error(`Failed to parse qctidy check output: ${String(error)}`);
        }
        throw error;
    } finally {
        if (activeCheckProcess && activeCheckProcess.exitCode !== null) {
            activeCheckProcess = null;
        }
    }
}

export type ExportFormatId = 'json' | 'xml' | 'msgpack' | 'cbor';

export interface RunConvertOptions {
    circuitSelector: string;
    outputFormat: ExportFormatId;
    outputPath: string;
    prettify?: boolean;
    timeoutMs?: number;
}

/**
 * Runs `qctidy convert` with Python source on stdin and writes the exported
 * circuit directly to `outputPath` via `--output`.
 */
export async function runConvert(
    source: string,
    inputPath: string,
    options: RunConvertOptions
): Promise<void> {
    const args = [
        'convert',
        '--color', 'never',
        '--input-name', inputPath,
        '--circuit', options.circuitSelector,
        '--output-format', options.outputFormat,
        '--output', options.outputPath,
    ];

    if (options.prettify) {
        args.push('--prettify');
    }

    await executeQctidy(args, {
        stdin: source,
        timeoutMs: options.timeoutMs ?? 15000,
    });
}

export interface AnalyzeCircuitEntry {
    filename: string;
    circuit: string | null;
    metrics: Record<string, number>;
}

export interface AnalyzeReport {
    circuits: AnalyzeCircuitEntry[];
    errors: CliError[];
}

export interface RunAnalyzeOptions {
    circuitSelector: string;
    detailed?: boolean;
    timeoutMs?: number;
}

/**
 * Runs `qctidy analyze --output-format json --color never` on Python source
 * passed via stdin, returning the parsed `{ circuits, errors }` report.
 */
export async function runAnalyze(
    source: string,
    inputPath: string,
    options: RunAnalyzeOptions
): Promise<AnalyzeReport> {
    const args = [
        'analyze',
        '--output-format', 'json',
        '--color', 'never',
        '--input-name', inputPath,
        '--circuit', options.circuitSelector,
    ];

    if (options.detailed) {
        args.push('--detailed');
    }

    const stdout = await executeQctidy(args, {
        stdin: source,
        timeoutMs: options.timeoutMs ?? 15000,
        validExitCodes: [0, 2],
    });

    try {
        return JSON.parse(stdout) as AnalyzeReport;
    } catch (error) {
        throw new Error(`Failed to parse qctidy analyze output: ${String(error)}`);
    }
}



