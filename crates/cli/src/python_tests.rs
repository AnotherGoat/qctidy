use crate::python::{JsonAnalysis, analyze, extract_circuits};
use crate::text;

#[test]
fn analysis_json_contains_the_parsed_circuits() {
    let source = "from qiskit import QuantumCircuit\n\nqc = QuantumCircuit(2)\nqc.h(0)\n";
    let analysis = analyze(source);
    let json = serde_json::to_value(JsonAnalysis::new(
        "example.py",
        &analysis,
        &text::lines(source),
    ))
    .expect("the analysis should serialize");

    assert_eq!(json["filename"], "example.py");
    assert_eq!(json["module_circuits"][0]["name"], "qc");

    let gates = json["module_circuits"][0]["gates"]
        .as_array()
        .expect("gates should be an array");

    assert_eq!(gates.len(), 1);
}

#[test]
fn extracted_circuit_keeps_the_construction_range() {
    let source = "from qiskit import QuantumCircuit\nqc = QuantumCircuit(2)\nqc.h(0)\n";
    let circuits = extract_circuits(source, "example.py", None).expect("extraction should succeed");
    let location = circuits[0]
        .as_ref()
        .expect("the circuit should be checkable")
        .location();

    assert_eq!((location.line, location.column), (1, 0));
    assert_eq!((location.end_line, location.end_column), (1, 22));
}

#[test]
fn analysis_json_uses_utf16_columns() {
    let source = "qc = QuantumCircuit(2)\nx = \"ñ\"; qc.h(0)\n";
    let analysis = analyze(source);
    let json = serde_json::to_value(JsonAnalysis::new(
        "example.py",
        &analysis,
        &text::lines(source),
    ))
    .expect("the analysis should serialize");

    assert_eq!(json["module_circuits"][0]["gates"][0]["column"], 9);
}
