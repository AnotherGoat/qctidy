# QCTidy VS Code Extension

This is the official Visual Studio Code extension for **QCTidy**. Its purpose is to provide a visual editor interface for analyzing Python code and identifying key circuit components, with specialized support for Qiskit quantum circuits.

## Installation

The extension requires the QCTidy CLI to be installed and available in `PATH`:

```bash
cargo install qctidy-cli
```

Or with a prebuilt binary:

```bash
cargo binstall qctidy-cli
```

Then install the extension from [Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=AnotherGoat.qctidy-vscode) or [Open VSX](https://open-vsx.org/extension/AnotherGoat/qctidy-vscode). If you do not want to install the CLI globally, you can point to its path with the `qctidy.path` setting.

## Main Features

The extension integrates directly into the VS Code Activity Bar and provides:

* **Real-Time AST Analysis**: Invokes `qctidy check --output-format json`, whose report includes the analysis of the Python file currently open in the editor.
* **Full Hierarchy**: A collapsible and expandable tree structure similar to the file explorer:
  $$\text{Function/Method/Class} \longrightarrow \text{Quantum Circuit} \longrightarrow \text{Metadata and Gates} \longrightarrow \text{Parameters}$$
* **Multi-Variable Detection and Circuit Names**: Identifies every variable assigned to `QuantumCircuit` and displays the exact variable name. If several circuits share the same variable name, they are disambiguated as `name:line`.
* **Metadata Extraction**: Extracts and displays the number of qubits and classical bits defined for each circuit.
* **Sequential Gate Detection**: Maps every gate applied to the circuit (1, 2 and 3 qubits, rotations, measurements).
* **Special Detection for $\sqrt{Y}$**: Recognizes constructs such as `circuit.append(YGate().power(1 / 2), [0])` as the $\sqrt{Y}$ gate (`SY`), identifying its power and qubit.
* **Parameter Breakdown**: Allows each gate to be expanded to inspect its individual parameters (angles, control and target qubits).
* **Quick Navigation**: Clicking any function, circuit, gate or parameter jumps the editor to its exact line and column and, if the node is expandable, expands it automatically. Parameters of a multi-line call jump to their own line.
* **Visual Feedback and Real-Time Performance**: While code is being analyzed, an animated spinner (`$(sync~spin)`) with a live timer is shown both in the VS Code status bar and in the sidebar header (`treeView.description`), reporting the command execution time in seconds.
* **Quick Fixes and Instant Refresh**: Diagnostics with an available fix can be applied with `Ctrl + .` in the editor or from the sidebar's 💡 icon. The edit is applied as a `WorkspaceEdit` (normal undo) and triggers an immediate refresh without waiting for the debounce delay. Canonicalization rules (`C*`) have no code edit and do not offer the action.
* **Process and Concurrency Control**:
  - **Generation tokens**: Prevents overlaps and race conditions by discarding late results from older executions.
  - **Stale process termination**: Automatically kills the previous `qctidy check` child process as soon as a new check is scheduled or started.
* **Fix All**: Button in the panel header to apply every fix in the report at once, skipping overlapping edits.
* **Qiskit Version**: Displays the detected Qiskit version, or `Qiskit: not found` if it is missing.
* **Status Messages**: If the open file is not `.py`, or if it contains no circuits, the panel reports this explicitly.
* **Manual Refresh**: Button in the top-right corner of the panel to re-analyze the file and re-detect the Qiskit version.

## Configuration

The extension provides the following settings in VS Code:

* `qctidy.path`: Path to the QCTidy executable (defaults to `"qctidy"` from `PATH`). Supports tilde expansion (`~`) and paths relative to the workspace.
* `qctidy.debounceDelay`: Debounce delay in milliseconds after typing stops before analyzing the active file (default `400` ms).
* `qctidy.checkTimeout`: Maximum timeout in seconds for `qctidy check` executions (default `5` seconds).

## Technical Architecture

To keep the project lightweight and free of unnecessary dependencies, the extension was built from scratch without standard code generators (`yo code`).

The main components are:

1. **`src/extension.ts`**: Extension entry point. Initializes the environment, creates the tree view, monitors QCTidy availability and registers the navigation, fix and refresh commands (`qctidy.openNode`, `qctidy.applyFix`, `qctidy.fixAll`, `qctidy.refresh`).
2. **`src/cli.ts`**: Unified client for the QCTidy CLI. Resolves the executable (`qctidy.path` or `PATH`, with cross-platform support and `~` expansion), tests availability (`qctidy --version`) with timeout and caching, spawns detached processes (without a shell and with `stdin` support), and runs `check`.
3. **`src/ast.ts`**: Data types and models for the Python analysis included in the `qctidy check` report.
4. **`src/treeDataProvider.ts`**: Implements `vscode.TreeDataProvider`. Traverses the CLI analysis and builds the hierarchy of Classes/Functions, Circuits, Metadata, Gates and Parameters with their native icons and navigation commands. It also reports the status and version of both QCTidy and Qiskit.
5. **`src/qiskit.ts`**: Detects the Qiskit version using the interpreter configured in the Python extension (falling back to `PATH`) and re-detects it when the interpreter changes.
6. **`src/fixes.ts`**: Exposes the report's fixes as code actions (`Ctrl + .`) and applies edits with `WorkspaceEdit`, checking that the document has not changed since the last analysis.

## Development Environment (Local Testing)

To test, debug or extend this extension locally:

1. Make sure Node.js is installed and the `qctidy` binary is available in `PATH` (for example, after `cargo build --release -p qctidy-cli`).
2. Install the extension dependencies inside `vscode/`:
   ```bash
   cd vscode
   npm install
   ```
3. Open the **repository root** in Visual Studio Code (not the `vscode/` folder).
4. Press `F5`. The root debug configuration (`.vscode/launch.json`) takes care of:
   - running the `qctidy: compile extension` task (`.vscode/tasks.json`), which runs `npm run compile` inside `vscode/`;
   - launching an "Extension Development Host" window with the extension loaded;
   - opening the `vscode/test` folder as the workspace and `vscode/test/test_file.py` inside it.
5. In the development window, the **QCTidy** sidebar panel displays the AST of the open file. You can open any other `.py` file to analyze it.

### Manual Refresh

The top-right corner of the panel has a refresh button (`refresh` icon) that re-analyzes the file and re-detects the Qiskit version, useful when automatic mode does not update.

## License

Like many popular Rust projects, this project is dual-licensed under:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual-licensed as above, without any additional terms or conditions.

Copyright (c) 2026 The QCTidy Authors

## Manual Packaging

To generate the `.vsix` locally:

```bash
cd vscode
npm ci
npx @vscode/vsce package
```

The `vscode:prepublish` script compiles the extension and copies `images/qctidy-vscode.png` to `vscode/icon.png` before packaging. The generated `.vsix` file can be uploaded manually from the Visual Studio Marketplace or Open VSX website.
