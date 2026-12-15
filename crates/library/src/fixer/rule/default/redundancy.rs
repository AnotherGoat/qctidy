use std::f64::consts::TAU;
use std::sync::Arc;

use function_name::named;

use crate::{GraphBuilder, PatternRule, RuleCategory, RuleMetadata, RuleRegistry};

pub(crate) fn register(registry: &mut RuleRegistry) {
    registry.register_all(vec![
        Arc::new(remove_identity()),
        Arc::new(double_hadamard()),
        Arc::new(double_x()),
        Arc::new(double_y()),
        Arc::new(double_z()),
        Arc::new(double_cx()),
        Arc::new(double_cy()),
        Arc::new(double_cz()),
        Arc::new(double_ch()),
        Arc::new(double_swap()),
        Arc::new(double_cswap()),
        Arc::new(double_ccx()),
        Arc::new(double_ccz()),
        Arc::new(null_phase()),
        Arc::new(null_rx()),
        Arc::new(null_ry()),
        Arc::new(null_rz()),
        Arc::new(null_cp()),
        Arc::new(full_cycle_phase()),
        Arc::new(full_cycle_rx()),
        Arc::new(full_cycle_ry()),
        Arc::new(full_cycle_rz()),
        Arc::new(full_cycle_cp()),
    ]);
}

#[named]
pub(crate) fn remove_identity() -> PatternRule {
    let lhs = GraphBuilder::default().push_id(0).build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R001",
            function_name!(),
            "Identity gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule {} should be valid")
}

#[named]
pub(crate) fn double_hadamard() -> PatternRule {
    let lhs = GraphBuilder::default().push_h(0).push_h(0).build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R002",
            function_name!(),
            "Consecutive Hadamard gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_x() -> PatternRule {
    let lhs = GraphBuilder::default().push_x(0).push_x(0).build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R003",
            function_name!(),
            "Consecutive X gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_y() -> PatternRule {
    let lhs = GraphBuilder::default().push_y(0).push_y(0).build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R004",
            function_name!(),
            "Consecutive Y gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_z() -> PatternRule {
    let lhs = GraphBuilder::default().push_z(0).push_z(0).build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R005",
            function_name!(),
            "Consecutive Z gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_cx() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cx(0, 1)
        .expect("All qubits should be different")
        .push_cx(0, 1)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(2).build();

    PatternRule::new(
        RuleMetadata::new(
            "R006",
            function_name!(),
            "Consecutive CX gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_cy() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cy(0, 1)
        .expect("All qubits should be different")
        .push_cy(0, 1)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(2).build();

    PatternRule::new(
        RuleMetadata::new(
            "R007",
            function_name!(),
            "Consecutive CY gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_cz() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cz(0, 1)
        .expect("All qubits should be different")
        .push_cz(0, 1)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(2).build();

    PatternRule::new(
        RuleMetadata::new(
            "R008",
            function_name!(),
            "Consecutive CZ gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_ch() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_ch(0, 1)
        .expect("All qubits should be different")
        .push_ch(0, 1)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(2).build();

    PatternRule::new(
        RuleMetadata::new(
            "R009",
            function_name!(),
            "Consecutive CH gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_swap() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_swap(0, 1)
        .expect("All qubits should be different")
        .push_swap(0, 1)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(2).build();

    PatternRule::new(
        RuleMetadata::new(
            "R010",
            function_name!(),
            "Consecutive SWAP gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_cswap() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cswap(0, 1, 2)
        .expect("All qubits should be different")
        .push_cswap(0, 1, 2)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(3).build();

    PatternRule::new(
        RuleMetadata::new(
            "R011",
            function_name!(),
            "Consecutive CSWAP gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_ccx() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_ccx(0, 1, 2)
        .expect("All qubits should be different")
        .push_ccx(0, 1, 2)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(3).build();

    PatternRule::new(
        RuleMetadata::new(
            "R012",
            function_name!(),
            "Consecutive CCX gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn double_ccz() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_ccz(0, 1, 2)
        .expect("All qubits should be different")
        .push_ccz(0, 1, 2)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::new(3).build();

    PatternRule::new(
        RuleMetadata::new(
            "R013",
            function_name!(),
            "Consecutive CCZ gates cancel out",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn null_phase() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_p(0.0, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R014",
            function_name!(),
            "Zero-angle phase gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn null_rx() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_rx(0.0, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R015",
            function_name!(),
            "Zero-angle RX gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn null_ry() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_ry(0.0, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R016",
            function_name!(),
            "Zero-angle RY gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn null_rz() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_rz(0.0, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R017",
            function_name!(),
            "Zero-angle RZ gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn null_cp() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cp(0.0, 0, 1)
        .expect("Angle should be valid and all qubits should be different")
        .build();
    let rhs = GraphBuilder::new(2).build();

    PatternRule::new(
        RuleMetadata::new(
            "R018",
            function_name!(),
            "Zero-angle CP gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn full_cycle_phase() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_p(TAU, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R019",
            function_name!(),
            "Full-cycle phase gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn full_cycle_rx() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_rx(TAU, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R020",
            function_name!(),
            "Full-cycle RX gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn full_cycle_ry() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_ry(TAU, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R021",
            function_name!(),
            "Full-cycle RY gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn full_cycle_rz() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_rz(TAU, 0)
        .expect("Angle should be valid")
        .build();
    let rhs = GraphBuilder::new(1).build();

    PatternRule::new(
        RuleMetadata::new(
            "R022",
            function_name!(),
            "Full-cycle RZ gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn full_cycle_cp() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cp(TAU, 0, 1)
        .expect("Angle should be valid and all qubits should be different")
        .build();
    let rhs = GraphBuilder::new(2).build();

    PatternRule::new(
        RuleMetadata::new(
            "R023",
            function_name!(),
            "Full-cycle CP gate is redundant",
            RuleCategory::Redundancy,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}
