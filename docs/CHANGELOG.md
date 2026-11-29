# Changelog

## v0.1.0 (pre-release)

- `library`: Represent quantum circuits as a hybrid directed graph / 2D matrix.
- `library`: Expose a Rust fluent `GraphBuilder` API.
- `library`: Design and validate a quantum graph by using schemas.
- `library`: Display a quantum graph as a list of nodes and edges or as a less detailed 2D matrix.
- `library`: Calculate the unitary matrix of a quantum graph.
- `library`: Display a quantum graph as a unitary matrix with Dirac bra-ket notation.
- `library`: Detect simplification opportunities in a quantum graph without modifying it.
- `library`: List the built-in simplification rules.
- `facade`: Expose a use case for checking a provided circuit.
- `cli`: Add a `check` command that reports simplification opportunities as text or JSON.
- `cli`: Report the operations affected by each detection in the JSON report.
- `cli`: Add the `convert`, `display`, `present` and `rules` commands.
- `cli`: Report the available rules as text or JSON.
- `cli`: Read Python source from standard input in `convert` with `--input-name`.
- `cli`: Add `--quiet`, `--verbose` and `--no-fail` options to `check`.
- `presenter`: Allow saving a quantum graph as a graphviz graph in GV, PNG and SVG formats.
- `converter`: Parse and serialize quantum graphs in JSON, XML, MessagePack and CBOR formats.
- `codegen`: Generate code to build a circuit using Qiskit's `QuantumCircuit`.
- `facade`: Create a DTO that stores a list of quantum gate operations in insertion order.
- `facade`: Expose a use case for displaying the provided circuit as a graph.
- `qiskit`: Create bindings that receive a Qiskit `QuantumCircuit` as input.
- `qiskit`: Make it possible to return a Qiskit `QuantumCircuit` as output.
