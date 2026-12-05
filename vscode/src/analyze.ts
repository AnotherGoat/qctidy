import { randomBytes } from 'crypto';
import * as vscode from 'vscode';

import { AnalyzeCircuitEntry, cliOutputChannel, runAnalyze } from './cli';
import type { AstNodeItem } from './treeDataProvider';

const ANALYZE_TIMEOUT_MS = 15000;

interface CircuitAnalyzeTarget {
    readonly documentUri: vscode.Uri;
    readonly source: string;
    readonly inputPath: string;
    readonly selector: string;
    readonly name: string;
    readonly line: number;
}

interface MetricsPanelState {
    target: CircuitAnalyzeTarget;
    detailed: boolean;
    entry: AnalyzeCircuitEntry;
}

interface MetricDefinition {
    readonly key: string;
    readonly label: string;
    readonly decimals?: number;
}

interface MetricSection {
    readonly title: string;
    readonly items: readonly MetricDefinition[];
}

const SIMPLE_SECTIONS: readonly MetricSection[] = [
    {
        title: 'Overview',
        items: [
            { key: 'qubit_count', label: 'Qubits' },
            { key: 'bit_count', label: 'Classical bits' },
            { key: 'time_step_count', label: 'Time steps' },
            { key: 'operation_count', label: 'Operations' },
            { key: 'gate_count', label: 'Gates' },
            { key: 'measurement_count', label: 'Measurements' },
            { key: 'measured_qubit_count', label: 'Measured qubits' },
            { key: 'unmeasured_qubit_count', label: 'Unmeasured qubits' },
            { key: 'gate_types_count', label: 'Distinct gate types' },
        ],
    },
    {
        title: 'Gate Counts by Type',
        items: [
            { key: 'single_gate_count', label: 'Single-qubit gates' },
            { key: 'controlled_gate_count', label: 'Controlled gates' },
            { key: 'x_count', label: 'X gates' },
            { key: 'y_count', label: 'Y gates' },
            { key: 'z_count', label: 'Z gates' },
            { key: 'pauli_count', label: 'Pauli gates' },
            { key: 'hadamard_count', label: 'Hadamard gates' },
            { key: 'rotation_count', label: 'Rotation gates' },
            { key: 'phase_count', label: 'Phase gates' },
            { key: 'square_root_count', label: 'Square root gates' },
            { key: 't_count', label: 'T gates' },
            { key: 'swap_count', label: 'SWAP gates' },
            { key: 'cx_count', label: 'CX gates' },
            { key: 'ccx_count', label: 'CCX gates' },
        ],
    },
];

const DETAILED_SECTIONS: readonly MetricSection[] = [
    {
        title: 'Overview & Density',
        items: [
            { key: 'qubit_count', label: 'Qubits' },
            { key: 'time_step_count', label: 'Time steps' },
            { key: 'max_density', label: 'Max density' },
            { key: 'average_density', label: 'Average density', decimals: 2 },
            { key: 'operation_count', label: 'Operations' },
            { key: 'gate_count', label: 'Gates' },
            { key: 'measurement_count', label: 'Measurements' },
        ],
    },
    {
        title: 'Single-Qubit & Superposition',
        items: [
            { key: 'single_gate_count', label: 'Single-qubit gates' },
            { key: 'single_gate_ratio', label: 'Single gate ratio', decimals: 2 },
            { key: 'hadamard_count', label: 'Hadamard gates' },
            { key: 'initial_superposition_ratio', label: 'Initial superposition ratio', decimals: 2 },
            { key: 'x_count', label: 'X gates' },
            { key: 'y_count', label: 'Y gates' },
            { key: 'z_count', label: 'Z gates' },
            { key: 'pauli_count', label: 'Pauli gates' },
            { key: 'other_single_gate_count', label: 'Other single-qubit gates' },
        ],
    },
    {
        title: 'Multi-Qubit & Controlled Gates',
        items: [
            { key: 'controlled_gate_count', label: 'Controlled gates' },
            { key: 'single_controlled_gate_count', label: 'Single-controlled gates' },
            { key: 'swap_count', label: 'SWAP gates' },
            { key: 'cx_count', label: 'CX gates' },
            { key: 'cx_qubit_ratio', label: 'CX qubit ratio', decimals: 2 },
            { key: 'average_cx', label: 'Average CX', decimals: 2 },
            { key: 'max_cx_count', label: 'Max CX' },
            { key: 'ccx_count', label: 'CCX gates' },
            { key: 'ccx_qubit_ratio', label: 'CCX qubit ratio', decimals: 2 },
            { key: 'average_ccx', label: 'Average CCX', decimals: 2 },
            { key: 'max_ccx_count', label: 'Max CCX' },
        ],
    },
    {
        title: 'Measurements',
        items: [
            { key: 'measured_qubit_count', label: 'Measured qubits' },
            { key: 'measure_ratio', label: 'Measured ratio', decimals: 2 },
            { key: 'unmeasured_qubit_ratio', label: 'Unmeasured ratio', decimals: 2 },
        ],
    },
];

const panels = new Map<string, vscode.WebviewPanel>();
const panelStates = new Map<string, MetricsPanelState>();

/** Closes every circuit metrics panel and clears the deduplication state. */
export function disposeMetricsPanels(): void {
    for (const panel of panels.values()) {
        panel.dispose();
    }
    panels.clear();
    panelStates.clear();
}

/** Runs `qctidy analyze` on the selected circuit and renders its metrics in a WebView table. */
export async function showCircuitMetrics(item?: AstNodeItem, detailed = false): Promise<void> {
    const target = resolveCircuitTarget(item);
    if (!target) {
        return;
    }

    const entry = await fetchCircuitMetrics(target, detailed);
    if (!entry) {
        return;
    }

    showMetricsPanel({ target, detailed, entry });
}

async function fetchCircuitMetrics(
    target: CircuitAnalyzeTarget,
    detailed: boolean
): Promise<AnalyzeCircuitEntry | undefined> {
    try {
        const report = await runAnalyze(target.source, target.inputPath, {
            circuitSelector: target.selector,
            detailed,
            timeoutMs: ANALYZE_TIMEOUT_MS,
        });

        if (report.errors.length > 0) {
            const errorSummary = report.errors
                .map((errorEntry) => errorEntry.message)
                .join('; ');
            reportAnalyzeError(target.selector, errorSummary);
            return undefined;
        }

        const entry = report.circuits[0];
        if (!entry) {
            reportAnalyzeError(target.selector, 'no metrics returned by qctidy analyze');
            return undefined;
        }

        cliOutputChannel().appendLine(
            `Analyzed circuit '${target.selector}' (${detailed ? 'detailed' : 'simple'} mode)`
        );
        return entry;
    } catch (error) {
        reportAnalyzeError(target.selector, error);
        return undefined;
    }
}

function showMetricsPanel(state: MetricsPanelState): void {
    const key = `metrics:${state.target.name}:${state.target.line}`;
    const title = `QCTidy: ${state.target.name} (metrics)`;
    const existingPanel = panels.get(key);

    if (existingPanel) {
        panelStates.set(key, state);
        existingPanel.title = title;
        existingPanel.webview.html = buildHtml(state);
        existingPanel.reveal();
        return;
    }

    const panel = vscode.window.createWebviewPanel(
        'qctidy.circuitMetrics',
        title,
        vscode.ViewColumn.Beside,
        { enableScripts: true }
    );

    panels.set(key, panel);
    panelStates.set(key, state);
    panel.webview.html = buildHtml(state);

    panel.webview.onDidReceiveMessage((message: unknown) => {
        if (!isModeMessage(message)) {
            return;
        }

        const currentState = panelStates.get(key);
        if (!currentState) {
            return;
        }

        void reloadMetricsPanel(key, currentState, message.detailed);
    });

    panel.onDidDispose(() => {
        panels.delete(key);
        panelStates.delete(key);
    });
}

async function reloadMetricsPanel(
    key: string,
    previousState: MetricsPanelState,
    detailed: boolean
): Promise<void> {
    const refreshedTarget = refreshTargetFromOpenDocuments(previousState.target);
    const entry = await fetchCircuitMetrics(refreshedTarget, detailed);
    if (!entry) {
        return;
    }

    const panel = panels.get(key);
    if (!panel) {
        return;
    }

    const nextState: MetricsPanelState = {
        target: refreshedTarget,
        detailed,
        entry,
    };
    panelStates.set(key, nextState);
    panel.webview.html = buildHtml(nextState);
}

function refreshTargetFromOpenDocuments(target: CircuitAnalyzeTarget): CircuitAnalyzeTarget {
    const openDocument = vscode.workspace.textDocuments.find(
        (document) => document.uri.toString() === target.documentUri.toString()
    );
    if (!openDocument) {
        return target;
    }

    return {
        ...target,
        source: openDocument.getText(),
    };
}

function resolveCircuitTarget(item?: AstNodeItem): CircuitAnalyzeTarget | undefined {
    const editor = vscode.window.activeTextEditor;
    if (!editor || editor.document.languageId !== 'python' || !item || item.nodeType !== 'circuit') {
        return undefined;
    }

    const name = item.circuitName ?? item.label;
    const line = item.line + 1;
    const rawPath = editor.document.uri.fsPath;
    const inputPath = rawPath.toLowerCase().endsWith('.py') ? rawPath : `${rawPath}.py`;

    return {
        documentUri: editor.document.uri,
        source: editor.document.getText(),
        inputPath,
        selector: `${name}:${line}`,
        name,
        line,
    };
}

function isModeMessage(message: unknown): message is { command: 'setMode'; detailed: boolean } {
    return typeof message === 'object'
        && message !== null
        && (message as { command?: unknown }).command === 'setMode'
        && typeof (message as { detailed?: unknown }).detailed === 'boolean';
}

function reportAnalyzeError(circuitSelector: string, error: unknown): void {
    const rawMessage = (error instanceof Error ? error.message : String(error)).trim();
    const cleanedMessage = rawMessage.replace(/^error:\s*/i, '');

    cliOutputChannel().appendLine(`Failed to analyze circuit '${circuitSelector}': ${rawMessage}`);
    void vscode.window.showErrorMessage(
        `QCTidy: failed to analyze circuit '${circuitSelector}': ${cleanedMessage}`
    );
}

function formatMetricValue(value: number, decimals?: number): string {
    if (decimals !== undefined) {
        return value.toFixed(decimals);
    }
    if (!Number.isInteger(value)) {
        return value.toFixed(2);
    }
    return String(value);
}

function formatFallbackLabel(key: string): string {
    const words = key.replace(/_count$/, '').split('_').filter(Boolean);
    if (words.length === 0) {
        return key;
    }
    const [firstWord, ...remainingWords] = words;
    return [
        firstWord.charAt(0).toUpperCase() + firstWord.slice(1),
        ...remainingWords,
    ].join(' ');
}

function renderSectionsHtml(metrics: Record<string, number>, detailed: boolean): string {
    const sections = detailed ? DETAILED_SECTIONS : SIMPLE_SECTIONS;
    const renderedKeys = new Set<string>();
    const htmlSections: string[] = [];

    for (const section of sections) {
        const rows: string[] = [];
        for (const item of section.items) {
            const value = metrics[item.key];
            if (typeof value !== 'number') {
                continue;
            }
            renderedKeys.add(item.key);
            rows.push(
                `<tr><td>${escapeHtml(item.label)}</td><td class="value">${escapeHtml(formatMetricValue(value, item.decimals))}</td></tr>`
            );
        }

        if (rows.length > 0) {
            htmlSections.push(`
                <section class="metric-group">
                    <h2>${escapeHtml(section.title)}</h2>
                    <table>
                        <thead>
                            <tr><th>Metric</th><th class="value">Value</th></tr>
                        </thead>
                        <tbody>${rows.join('')}</tbody>
                    </table>
                </section>
            `);
        }
    }

    const extraRows: string[] = [];
    for (const [key, value] of Object.entries(metrics)) {
        if (renderedKeys.has(key) || typeof value !== 'number') {
            continue;
        }
        extraRows.push(
            `<tr><td>${escapeHtml(formatFallbackLabel(key))}</td><td class="value">${escapeHtml(formatMetricValue(value))}</td></tr>`
        );
    }

    if (extraRows.length > 0) {
        htmlSections.push(`
            <section class="metric-group">
                <h2>Additional Metrics</h2>
                <table>
                    <thead>
                        <tr><th>Metric</th><th class="value">Value</th></tr>
                    </thead>
                    <tbody>${extraRows.join('')}</tbody>
                </table>
            </section>
        `);
    }

    return htmlSections.join('');
}

function escapeHtml(value: string): string {
    return value
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#39;');
}

function buildHtml(state: MetricsPanelState): string {
    const nonce = randomBytes(16).toString('hex');
    const title = `QCTidy: ${state.target.name} (metrics)`;
    const sectionsHtml = renderSectionsHtml(state.entry.metrics, state.detailed);

    return `<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'nonce-${nonce}';">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>${escapeHtml(title)}</title>
    <style>
        * {
            box-sizing: border-box;
        }

        html,
        body {
            height: 100%;
        }

        body {
            margin: 0;
            display: flex;
            flex-direction: column;
            font-family: var(--vscode-font-family);
            font-size: var(--vscode-font-size);
            color: var(--vscode-editor-foreground);
            background: var(--vscode-editor-background);
        }

        .toolbar {
            display: flex;
            flex-wrap: wrap;
            align-items: center;
            justify-content: space-between;
            gap: 8px 12px;
            padding: 10px 16px;
            border-bottom: 1px solid var(--vscode-panel-border);
            background: var(--vscode-sideBar-background);
        }

        .title {
            font-weight: 600;
            min-width: 0;
            overflow: hidden;
            text-overflow: ellipsis;
            white-space: nowrap;
        }

        .controls {
            display: flex;
            align-items: center;
            gap: 6px;
            flex-shrink: 0;
        }

        button {
            padding: 4px 12px;
            border: 1px solid var(--vscode-button-border, var(--vscode-panel-border));
            border-radius: 3px;
            background: var(--vscode-button-secondaryBackground);
            color: var(--vscode-button-secondaryForeground);
            font-family: inherit;
            cursor: pointer;
            opacity: 0.78;
        }

        button:hover {
            background: var(--vscode-button-secondaryHoverBackground);
            opacity: 1;
        }

        button.active {
            background: var(--vscode-button-background);
            color: var(--vscode-button-foreground);
            border-color: var(--vscode-focusBorder, var(--vscode-button-background));
            box-shadow: inset 0 0 0 1px var(--vscode-focusBorder, transparent);
            font-weight: 600;
            opacity: 1;
        }

        button.active:hover {
            background: var(--vscode-button-hoverBackground);
        }

        main {
            flex: 1;
            min-height: 0;
            overflow-y: auto;
            padding: 16px;
        }

        .grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
            gap: 16px;
            align-items: start;
        }

        .metric-group {
            border: 1px solid var(--vscode-panel-border);
            border-radius: 6px;
            background: var(--vscode-sideBar-background);
        }

        .metric-group h2 {
            margin: 0;
            padding: 8px 12px;
            font-size: 12px;
            text-transform: uppercase;
            letter-spacing: 0.04em;
            border-bottom: 1px solid var(--vscode-panel-border);
            color: var(--vscode-sideBarTitle-foreground, var(--vscode-editor-foreground));
        }

        table {
            width: 100%;
            border-collapse: collapse;
        }

        th,
        td {
            padding: 6px 12px;
            text-align: left;
            border-bottom: 1px solid var(--vscode-panel-border);
        }

        th {
            font-size: 11px;
            font-weight: 600;
            color: var(--vscode-descriptionForeground);
        }

        tbody tr:last-child td {
            border-bottom: none;
        }

        tbody tr:hover {
            background: var(--vscode-list-hoverBackground);
        }

        .value {
            text-align: right;
            font-variant-numeric: tabular-nums;
            font-family: var(--vscode-editor-font-family, monospace);
        }
    </style>
</head>
<body>
    <header class="toolbar">
        <span class="title">${escapeHtml(title)}</span>
        <div class="controls">
            <button id="mode-simple" type="button" class="${state.detailed ? '' : 'active'}" aria-pressed="${state.detailed ? 'false' : 'true'}">${state.detailed ? 'Simple' : '✓ Simple'}</button>
            <button id="mode-detailed" type="button" class="${state.detailed ? 'active' : ''}" aria-pressed="${state.detailed ? 'true' : 'false'}">${state.detailed ? '✓ Detailed' : 'Detailed'}</button>
        </div>
    </header>
    <main>
        <div class="grid">${sectionsHtml}</div>
    </main>
    <script nonce="${nonce}">
        const vscode = acquireVsCodeApi();
        document.getElementById('mode-simple').addEventListener('click', () => {
            vscode.postMessage({ command: 'setMode', detailed: false });
        });
        document.getElementById('mode-detailed').addEventListener('click', () => {
            vscode.postMessage({ command: 'setMode', detailed: true });
        });
    </script>
</body>
</html>`;
}
