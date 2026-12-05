import * as os from 'os';
import * as path from 'path';
import * as vscode from 'vscode';

import { cliOutputChannel, ExportFormatId, runConvert } from './cli';
import type { AstNodeItem } from './treeDataProvider';

const CONVERT_TIMEOUT_MS = 15000;

interface ExportFormatOption extends vscode.QuickPickItem {
    readonly id: ExportFormatId;
    readonly extension: string;
    readonly filterLabel: string;
    readonly filterExtensions: string[];
    readonly prettify: boolean;
    readonly isTextFormat: boolean;
}

interface CircuitExportTarget {
    readonly source: string;
    readonly inputPath: string;
    readonly isFileBacked: boolean;
    readonly selector: string;
    readonly name: string;
    readonly line: number;
}

const EXPORT_FORMATS: readonly ExportFormatOption[] = [
    {
        id: 'json',
        label: 'JSON',
        description: '.json',
        detail: 'Human-readable JSON circuit format',
        extension: 'json',
        filterLabel: 'JSON',
        filterExtensions: ['json'],
        prettify: true,
        isTextFormat: true,
    },
    {
        id: 'xml',
        label: 'XML',
        description: '.xml',
        detail: 'Human-readable XML circuit format',
        extension: 'xml',
        filterLabel: 'XML',
        filterExtensions: ['xml'],
        prettify: true,
        isTextFormat: true,
    },
    {
        id: 'msgpack',
        label: 'MessagePack',
        description: '.msgpack',
        detail: 'Compact binary MessagePack format',
        extension: 'msgpack',
        filterLabel: 'MessagePack',
        filterExtensions: ['msgpack', 'mpack'],
        prettify: false,
        isTextFormat: false,
    },
    {
        id: 'cbor',
        label: 'CBOR',
        description: '.cbor',
        detail: 'Compact binary CBOR format',
        extension: 'cbor',
        filterLabel: 'CBOR',
        filterExtensions: ['cbor'],
        prettify: false,
        isTextFormat: false,
    },
];

/** Exports the selected circuit to a file in JSON, XML, MessagePack, or CBOR format. */
export async function exportCircuit(item?: AstNodeItem): Promise<void> {
    const target = resolveCircuitTarget(item);
    if (!target) {
        return;
    }

    const selectedFormat = await vscode.window.showQuickPick(EXPORT_FORMATS, {
        title: `Export circuit "${target.name}"`,
        placeHolder: 'Select export format',
        ignoreFocusOut: false,
    });
    if (!selectedFormat) {
        return;
    }

    const defaultFileName = `${sanitizeFileName(target.name)}-${target.line}.${selectedFormat.extension}`;
    const destinationUri = await vscode.window.showSaveDialog({
        defaultUri: vscode.Uri.file(path.join(defaultSaveDirectory(target), defaultFileName)),
        filters: {
            [selectedFormat.filterLabel]: selectedFormat.filterExtensions,
        },
        saveLabel: 'Export',
        title: `Export ${target.name} as ${selectedFormat.label}`,
    });
    if (!destinationUri) {
        return;
    }

    const outputPath = path.extname(destinationUri.fsPath)
        ? destinationUri.fsPath
        : `${destinationUri.fsPath}.${selectedFormat.extension}`;

    try {
        await runConvert(target.source, target.inputPath, {
            circuitSelector: target.selector,
            outputFormat: selectedFormat.id,
            outputPath,
            prettify: selectedFormat.prettify,
            timeoutMs: CONVERT_TIMEOUT_MS,
        });

        cliOutputChannel().appendLine(
            `Exported circuit '${target.selector}' as ${selectedFormat.label} to ${outputPath}`
        );

        const actions = selectedFormat.isTextFormat
            ? ['Open File', 'Reveal in Explorer']
            : ['Reveal in Explorer'];

        const chosenAction = await vscode.window.showInformationMessage(
            `QCTidy: exported '${target.name}' as ${selectedFormat.label} to ${path.basename(outputPath)}`,
            ...actions
        );

        if (chosenAction === 'Open File') {
            const exportedDocument = await vscode.workspace.openTextDocument(vscode.Uri.file(outputPath));
            await vscode.window.showTextDocument(exportedDocument, { preview: false });
        } else if (chosenAction === 'Reveal in Explorer') {
            await vscode.commands.executeCommand('revealFileInOS', vscode.Uri.file(outputPath));
        }
    } catch (error) {
        reportExportError(target.selector, selectedFormat.label, error);
    }
}

function resolveCircuitTarget(item?: AstNodeItem): CircuitExportTarget | undefined {
    const editor = vscode.window.activeTextEditor;
    if (!editor || editor.document.languageId !== 'python' || !item || item.nodeType !== 'circuit') {
        return undefined;
    }

    const name = item.circuitName ?? item.label;
    const line = item.line + 1;
    const rawPath = editor.document.uri.fsPath;
    const inputPath = rawPath.toLowerCase().endsWith('.py') ? rawPath : `${rawPath}.py`;

    return {
        source: editor.document.getText(),
        inputPath,
        isFileBacked: editor.document.uri.scheme === 'file',
        selector: `${name}:${line}`,
        name,
        line,
    };
}

function defaultSaveDirectory(target: CircuitExportTarget): string {
    if (target.isFileBacked) {
        return path.dirname(target.inputPath);
    }

    return vscode.workspace.workspaceFolders?.[0]?.uri.fsPath ?? os.homedir();
}

function sanitizeFileName(name: string): string {
    const sanitized = name.replace(/[^\w.-]+/g, '_').replace(/^_+|_+$/g, '');
    return sanitized || 'circuit';
}

function reportExportError(circuitSelector: string, formatLabel: string, error: unknown): void {
    const rawMessage = (error instanceof Error ? error.message : String(error)).trim();
    const cleanedMessage = rawMessage.replace(/^error:\s*/i, '');

    cliOutputChannel().appendLine(
        `Failed to export circuit '${circuitSelector}' as ${formatLabel}: ${rawMessage}`
    );

    if (/not supported by this build/i.test(cleanedMessage)) {
        void vscode.window.showErrorMessage(
            `QCTidy: export format ${formatLabel} is not available in this QCTidy build (${cleanedMessage})`
        );
        return;
    }

    void vscode.window.showErrorMessage(
        `QCTidy: failed to export circuit '${circuitSelector}' as ${formatLabel}: ${cleanedMessage}`
    );
}
