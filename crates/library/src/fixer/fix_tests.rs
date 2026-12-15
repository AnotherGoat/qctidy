use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::{
    GateOperation, GateType, GraphBuilder, Position, RuleConfiguration, RuleSeverity, domain::math,
    fixer, fixer::fixer_mother, random,
};

#[test]
fn default_rules_are_ordered_by_code() {
    let rules = fixer::default_rules();

    assert!(rules.len() > 1);
    assert!(
        rules
            .windows(2)
            .all(|pair| *pair[0].code() <= *pair[1].code())
    );
    assert!(
        rules
            .iter()
            .any(|metadata| *metadata.name() == "double_hadamard")
    );
}

#[test]
fn configuration_selects_by_rule_or_category_code() {
    let rules = fixer::default_rules();
    let redundancy = rules
        .iter()
        .find(|metadata| metadata.category().code() == "R")
        .unwrap();
    let other = rules
        .iter()
        .find(|metadata| metadata.category().code() != "R")
        .unwrap();

    let mut configuration = RuleConfiguration::new(RuleSeverity::Warn);
    configuration.ignore("R");

    assert_eq!(configuration.severity(redundancy), RuleSeverity::Off);
    assert_eq!(configuration.severity(other), RuleSeverity::Warn);

    // A rule-specific selection wins over the category override.
    configuration.select(redundancy.code());

    assert_eq!(configuration.severity(redundancy), RuleSeverity::Warn);
}

#[test]
fn detect_reports_diagnostics_without_modifying_the_graph() {
    let graph = GraphBuilder::new(1).push_h(0).push_h(0).build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));

    let hadamard = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().name() == "double_hadamard")
        .expect("double_hadamard should be detected");

    assert_eq!(
        hadamard.positions().as_slice(),
        &[Position::new(0, 0), Position::new(0, 1)]
    );

    assert_eq!(graph.iter_nodes().count(), 2);
}

#[test]
fn detect_reports_the_configured_severity() {
    let graph = GraphBuilder::new(1).push_h(0).push_h(0).build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Error));

    let hadamard = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().name() == "double_hadamard")
        .expect("double_hadamard should be detected");

    assert_eq!(hadamard.severity(), RuleSeverity::Error);
}

#[test]
fn angles_very_close_to_zero_are_removed() {
    let mut graph = GraphBuilder::new(2)
        .push_p(0.0, 0)
        .unwrap()
        .push_rx(1e-8, 0)
        .unwrap()
        .push_ry(1e-9, 0)
        .unwrap()
        .push_rz(-1e-8, 0)
        .unwrap()
        .push_cp(-1e-9, 0, 1)
        .unwrap()
        .build();

    fixer_mother::default().fix(&mut graph, 10);

    assert_eq!(graph.iter_nodes_ordered_by_time_step().count(), 0);
}

#[test]
fn angles_close_to_zero_are_kept() {
    let mut graph = GraphBuilder::new(2)
        .push_p(1.0, 0)
        .unwrap()
        .push_rx(1e-7, 0)
        .unwrap()
        .push_ry(1e-6, 0)
        .unwrap()
        .push_rz(-1e-7, 0)
        .unwrap()
        .push_cp(-1e-6, 0, 1)
        .unwrap()
        .build();

    fixer_mother::default().fix(&mut graph, 10);

    assert_eq!(graph.iter_nodes_ordered_by_time_step().count(), 6);
}

#[test]
fn x_on_control_between_cx_with_identities_compacts_and_propagates() {
    let mut graph = GraphBuilder::new(2)
        .push_operation(&GateOperation::try_cx(0, 1).unwrap())
        .push_operation(&GateOperation::x(0))
        .push_operation(&GateOperation::id(0))
        .push_operation(&GateOperation::id(1))
        .push_operation(&GateOperation::try_cx(0, 1).unwrap())
        .build();

    fixer_mother::default().fix(&mut graph, 10);

    let mut nodes: Vec<_> = graph
        .iter_nodes_ordered_by_qubit()
        .map(|node| (node.position().qubit(), node.r#type()))
        .collect();
    nodes.sort_by_key(|(qubit, _)| *qubit);

    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0], (0, GateType::X));
    assert_eq!(nodes[1], (1, GateType::X));
}

#[test]
fn double_x_with_gap_compacts_and_cancels() {
    let mut graph = GraphBuilder::new(1)
        .push_operation(&GateOperation::x(0))
        .push_operation(&GateOperation::id(0))
        .push_operation(&GateOperation::x(0))
        .build();

    fixer_mother::default().fix(&mut graph, 10);

    assert_eq!(graph.iter_nodes_ordered_by_time_step().count(), 0);
}

#[test]
fn fix_preserves_matrix_equivalence() {
    let mut any_changed = false;

    for seed in 0..40 {
        let graph = random::generate(seed, 20, 4);
        let fixed = fixer::fix(graph.clone(), 10);

        assert!(
            fixed.validate().is_ok(),
            "seed {seed} produced an invalid graph"
        );
        assert!(
            fixer::matrix_calculator::are_graphs_equivalent(&graph, &fixed),
            "seed {seed} changed the unitary"
        );

        if fixed != graph {
            any_changed = true;
        }
    }

    assert!(any_changed, "the generated circuits never triggered a fix");
}

#[test]
fn apply_applies_only_the_selected_match() {
    // Two disjoint `CX CX` patterns: one on qubits 0-1, one on qubits 2-3.
    let mut builder = GraphBuilder::new(4);
    builder.push_cx(0, 1).expect("distinct qubits");
    builder.push_cx(0, 1).expect("distinct qubits");
    builder.push_cx(2, 3).expect("distinct qubits");
    builder.push_cx(2, 3).expect("distinct qubits");
    let mut graph = builder.build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let double_cx: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| *diagnostic.metadata().code() == "R006")
        .collect();
    assert_eq!(double_cx.len(), 2);

    // Applying the first match must only remove the pattern on qubits 0-1.
    let replacements = fixer::apply(&mut graph, double_cx[0]).expect("the match should apply");

    let mut expected_builder = GraphBuilder::new(4);
    expected_builder.push_cx(2, 3).expect("distinct qubits");
    expected_builder.push_cx(2, 3).expect("distinct qubits");
    let expected = expected_builder.build();
    assert_eq!(graph, expected);

    // `CX CX => ()` replaces the pair with nothing.
    assert!(replacements.is_empty());
}

#[test]
fn apply_returns_the_replacement_operations() {
    // `S S => Z` (P001): the two S gates collapse into a single Z.
    let mut graph = GraphBuilder::new(1).push_s(0).push_s(0).build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let double_s = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "P001")
        .expect("P001 should be detected");

    let replacements = fixer::apply(&mut graph, double_s).expect("the match should apply");

    assert_eq!(replacements.len(), 1);
    assert!(matches!(replacements[0], GateOperation::Z { qubit: 0 }));
    assert_eq!(graph, GraphBuilder::new(1).push_z(0).build());
}

#[test]
fn apply_returns_none_when_the_match_is_gone() {
    let mut graph = GraphBuilder::new(1).push_x(0).push_x(0).build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let double_x = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "R003")
        .expect("R003 should be detected");

    assert!(fixer::apply(&mut graph, double_x).is_some());
    assert!(fixer::apply(&mut graph, double_x).is_none());
}

#[test]
fn apply_returns_none_for_canonicalization_rules() {
    let mut graph = GraphBuilder::new(3).push_x(0).push_x(2).build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let canonicalization = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.metadata().category().code() == "C")
        .expect("a canonicalization diagnostic should be detected");

    assert!(fixer::apply(&mut graph, canonicalization).is_none());
    assert_eq!(graph, GraphBuilder::new(3).push_x(0).push_x(2).build());
}

#[test]
fn detects_an_out_of_range_angle_when_other_angle_gates_are_missing() {
    let graph = GraphBuilder::new(1)
        .push_rz(-1.0, 0)
        .expect("Angle should be valid")
        .build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));

    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| *diagnostic.metadata().code() == "C003"),
        "C003 should apply to any phase or rotation gate on its own"
    );
}

#[test]
fn replacement_normalizes_an_out_of_range_angle() {
    let angle = -FRAC_PI_2;
    let graph = GraphBuilder::new(1)
        .push_rz(angle, 0)
        .expect("Angle should be valid")
        .build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let c003 = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "C003")
        .expect("C003 should be detected");

    let operations = fixer::replacement(c003).expect("C003 should have a replacement");
    let GateOperation::RZ { phi, qubit } = operations[0] else {
        panic!("C003 should replace the RZ gate with another RZ gate");
    };

    assert!(math::are_floats_equal(phi, 7.0 * FRAC_PI_2));
    assert_eq!(qubit, 0);
}

#[test]
fn replacement_normalizes_an_out_of_range_control_phase() {
    let graph = GraphBuilder::new(2)
        .push_cp(-1.0, 0, 1)
        .expect("Angle should be valid")
        .build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let c003 = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "C003")
        .expect("C003 should be detected");

    let operations = fixer::replacement(c003).expect("C003 should have a replacement");
    let GateOperation::CP {
        theta,
        qubit1,
        qubit2,
    } = operations[0]
    else {
        panic!("C003 should replace the CP gate with another CP gate");
    };

    assert!(math::are_floats_equal(theta, math::FULL_CYCLE - 1.0));
    assert_eq!((qubit1, qubit2), (0, 1));
}

#[test]
fn unitary_synthesis_replaces_u_with_equivalent_gate() {
    use std::f64::consts::{FRAC_PI_3, FRAC_PI_4, PI};

    let cases: [(f64, f64, f64, Option<GateOperation>, &str); 16] = [
        (
            PI,
            0.0,
            PI,
            Some(GateOperation::x(0)),
            "U gate is equivalent to X",
        ),
        (
            PI,
            FRAC_PI_2,
            FRAC_PI_2,
            Some(GateOperation::y(0)),
            "U gate is equivalent to Y",
        ),
        (
            FRAC_PI_2,
            0.0,
            PI,
            Some(GateOperation::h(0)),
            "U gate is equivalent to H",
        ),
        (
            0.0,
            0.0,
            PI,
            Some(GateOperation::z(0)),
            "U gate is equivalent to Z",
        ),
        (
            0.0,
            0.0,
            FRAC_PI_2,
            Some(GateOperation::s(0)),
            "U gate is equivalent to S",
        ),
        (
            0.0,
            0.0,
            3.0 * FRAC_PI_2,
            Some(GateOperation::sdg(0)),
            "U gate is equivalent to Sdg",
        ),
        (
            0.0,
            0.0,
            FRAC_PI_4,
            Some(GateOperation::t(0)),
            "U gate is equivalent to T",
        ),
        (
            0.0,
            0.0,
            7.0 * FRAC_PI_4,
            Some(GateOperation::tdg(0)),
            "U gate is equivalent to Tdg",
        ),
        (
            0.0,
            0.2,
            -0.2,
            None,
            "U gate is equivalent to identity and can be removed",
        ),
        (
            0.0,
            0.2,
            0.4,
            Some(GateOperation::try_p(0.6, 0).unwrap()),
            "U gate is equivalent to P",
        ),
        (
            FRAC_PI_3,
            0.0,
            0.0,
            Some(GateOperation::try_ry(FRAC_PI_3, 0).unwrap()),
            "U gate is equivalent to RY",
        ),
        (
            FRAC_PI_2,
            -FRAC_PI_2,
            FRAC_PI_2,
            Some(GateOperation::try_rx(FRAC_PI_2, 0).unwrap()),
            "U gate is equivalent to RX",
        ),
        (
            PI,
            2.0 * PI,
            -PI,
            Some(GateOperation::x(0)),
            "U gate is equivalent to X",
        ),
        (
            0.0,
            0.0,
            -FRAC_PI_4,
            Some(GateOperation::tdg(0)),
            "U gate is equivalent to Tdg",
        ),
        (
            0.0,
            PI / 8.0,
            PI / 8.0,
            Some(GateOperation::t(0)),
            "U gate is equivalent to T",
        ),
        (
            -FRAC_PI_2,
            -FRAC_PI_2,
            FRAC_PI_2,
            Some(GateOperation::try_rx(7.0 * FRAC_PI_2, 0).unwrap()),
            "U gate is equivalent to RX",
        ),
    ];

    for (theta, phi, lambda, expected, message) in cases {
        let input = GateOperation::try_u(theta, phi, lambda, 0).expect("valid angles");
        let graph = GraphBuilder::new(1).push_operation(&input).build();
        let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| *diagnostic.metadata().code() == "G005")
            .expect("G005 should be detected");

        assert_eq!(diagnostic.message().as_deref(), Some(message));

        let replacement = fixer::replacement(diagnostic).expect("G005 should have a replacement");
        let mut expected_builder = GraphBuilder::new(1);

        if let Some(expected) = expected {
            assert_eq!(replacement.len(), 1);
            assert_eq!(replacement[0].r#type(), expected.r#type());
            expected_builder.push_operation(&expected);
        } else {
            assert!(replacement.is_empty());
        }

        let fixed = fixer::fix(graph, 10);
        assert_eq!(fixed, expected_builder.build());
    }
}

#[test]
fn unitary_synthesis_ignores_unrecognized_u_gate() {
    let input = GateOperation::try_u(1.0, 2.0, 3.0, 0).expect("valid angles");
    let graph = GraphBuilder::new(1).push_operation(&input).build();
    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));

    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| *diagnostic.metadata().code() == "G005")
    );
}

#[test]
fn cx_cancellation_same_control_is_detected_and_fixed() {
    let mut builder = GraphBuilder::new(4);
    builder.push_cx(0, 1).expect("distinct qubits");
    builder.push_cx(0, 2).expect("distinct qubits");
    builder.push_cx(0, 1).expect("distinct qubits");
    builder.push_cx(0, 3).expect("distinct qubits");
    let graph = builder.build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "X007")
        .expect("X007 should be detected");

    let replacements = fixer::replacement(diagnostic).expect("X007 should have a replacement");
    assert_eq!(replacements.len(), 2);

    let fixed = fixer::fix(graph, 10);
    let nodes: Vec<_> = fixed
        .iter_nodes_ordered_by_qubit()
        .map(|node| (node.position(), node.r#type()))
        .collect();
    assert_eq!(
        nodes,
        vec![
            (Position::new(0, 0), GateType::CX),
            (Position::new(0, 1), GateType::CX),
            (Position::new(1, 0), GateType::CX),
            (Position::new(2, 1), GateType::CX),
        ]
    );
    fixed.validate().expect("the fixed graph should be valid");
}

#[test]
fn cx_cancellation_same_target_is_detected_and_fixed() {
    let mut builder = GraphBuilder::new(4);
    builder.push_cx(0, 2).expect("distinct qubits");
    builder.push_cx(1, 2).expect("distinct qubits");
    builder.push_cx(0, 2).expect("distinct qubits");
    builder.push_cx(3, 2).expect("distinct qubits");
    let graph = builder.build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "X008")
        .expect("X008 should be detected");

    let replacements = fixer::replacement(diagnostic).expect("X008 should have a replacement");
    assert_eq!(replacements.len(), 2);

    let fixed = fixer::fix(graph, 10);
    let nodes: Vec<_> = fixed
        .iter_nodes_ordered_by_qubit()
        .map(|node| (node.position(), node.r#type()))
        .collect();
    assert_eq!(
        nodes,
        vec![
            (Position::new(0, 0), GateType::CX),
            (Position::new(1, 0), GateType::CX),
            (Position::new(1, 1), GateType::CX),
            (Position::new(2, 1), GateType::CX),
        ]
    );
    fixed.validate().expect("the fixed graph should be valid");
}

#[test]
fn full_cycle_rotations_are_removed() {
    let cases = [
        ("R019", GraphBuilder::new(1).push_p(TAU, 0).unwrap().build()),
        (
            "R020",
            GraphBuilder::new(1).push_rx(TAU, 0).unwrap().build(),
        ),
        (
            "R021",
            GraphBuilder::new(1).push_ry(TAU, 0).unwrap().build(),
        ),
        (
            "R022",
            GraphBuilder::new(1).push_rz(TAU, 0).unwrap().build(),
        ),
        (
            "R023",
            GraphBuilder::new(2).push_cp(TAU, 0, 1).unwrap().build(),
        ),
    ];

    for (code, graph) in cases {
        let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| *diagnostic.metadata().code() == code),
            "{code} should be detected"
        );

        let fixed = fixer::fix(graph, 10);
        assert!(fixed.is_empty(), "{code} should remove the gate");
    }
}

#[test]
fn consecutive_rotations_are_merged() {
    let graph = GraphBuilder::new(1)
        .push_rx(FRAC_PI_4, 0)
        .unwrap()
        .push_rx(FRAC_PI_2, 0)
        .unwrap()
        .build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "A001")
        .expect("A001 should be detected");

    let replacements = fixer::replacement(diagnostic).expect("A001 should have a replacement");
    let GateOperation::RX { theta, qubit } = replacements[0] else {
        panic!("A001 should replace the rotations with one RX gate");
    };
    assert!(math::are_floats_equal(theta, 3.0 * FRAC_PI_4));
    assert_eq!(qubit, 0);

    let fixed = fixer::fix(graph, 10);
    let merged = fixed
        .get_node(Position::new(0, 0))
        .expect("the merged RX gate should exist");
    assert_eq!(merged.r#type(), GateType::RX);
    assert!(math::are_floats_equal(
        merged.theta().expect("RX should have an angle"),
        3.0 * FRAC_PI_4
    ));
    assert_eq!(fixed.iter_nodes().count(), 1);
    fixed.validate().expect("the fixed graph should be valid");
}

#[test]
fn three_consecutive_rotations_merge_without_zero_result() {
    let graph = GraphBuilder::new(1)
        .push_ry(FRAC_PI_4, 0)
        .unwrap()
        .push_ry(FRAC_PI_4, 0)
        .unwrap()
        .push_ry(-FRAC_PI_2, 0)
        .unwrap()
        .build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| *diagnostic.metadata().code() == "A002")
        .expect("A002 should be detected");

    assert_eq!(diagnostic.positions().len(), 3);
    assert!(fixer::replacement(diagnostic).unwrap().is_empty());
    assert!(fixer::fix(graph, 10).is_empty());
}

#[test]
fn separated_or_different_rotations_are_not_merged() {
    let graph = GraphBuilder::new(2)
        .push_rx(FRAC_PI_4, 0)
        .unwrap()
        .push_h(0)
        .push_rx(FRAC_PI_2, 0)
        .unwrap()
        .push_rz(PI, 1)
        .unwrap()
        .push_ry(FRAC_PI_2, 1)
        .unwrap()
        .build();

    let diagnostics = fixer::detect(&graph, &RuleConfiguration::new(RuleSeverity::Warn));
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.metadata().code().starts_with('A'))
    );
}
