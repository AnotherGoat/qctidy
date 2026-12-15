use std::any::Any;
use std::collections::HashSet;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::sync::Arc;

use function_name::named;

use crate::{
    GateOperation, GateType, Graph, GraphBuilder, NodeView, PatternRule, Position, Rule,
    RuleCategory, RuleMetadata, RuleRegistry, domain::math,
};

pub(crate) fn register(registry: &mut RuleRegistry) {
    registry.register_all(vec![
        Arc::new(swap_synthesis()),
        Arc::new(ch_synthesis()),
        Arc::new(cy_synthesis()),
        Arc::new(cswap_synthesis()),
        Arc::new(simplify_unitary()),
    ]);
}

#[named]
pub(crate) fn swap_synthesis() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cx(0, 1)
        .expect("All qubits should be different")
        .push_cx(1, 0)
        .expect("All qubits should be different")
        .push_cx(0, 1)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::default()
        .push_swap(0, 1)
        .expect("All qubits should be different")
        .build();

    PatternRule::new(
        RuleMetadata::new(
            "G001",
            function_name!(),
            "SWAP can be synthesized from 3 CX gates",
            RuleCategory::GateSynthesis,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn ch_synthesis() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_s(1)
        .push_h(1)
        .push_t(1)
        .push_cx(0, 1)
        .expect("All qubits should be different")
        .push_tdg(1)
        .push_h(1)
        .push_sdg(1)
        .build();

    let rhs = GraphBuilder::default()
        .push_ch(0, 1)
        .expect("All qubits should be different")
        .build();

    PatternRule::new(
        RuleMetadata::new(
            "G002",
            function_name!(),
            "CH can be synthesized from S, H, T, CX, Tdg, H and Sdg gates",
            RuleCategory::GateSynthesis,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn cy_synthesis() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_sdg(1)
        .push_cx(0, 1)
        .expect("All qubits should be different")
        .push_s(1)
        .build();

    let rhs = GraphBuilder::default()
        .push_cy(0, 1)
        .expect("All qubits should be different")
        .build();

    PatternRule::new(
        RuleMetadata::new(
            "G003",
            function_name!(),
            "CY can be synthesized from Sdg, CX and S gates",
            RuleCategory::GateSynthesis,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[named]
pub(crate) fn cswap_synthesis() -> PatternRule {
    let lhs = GraphBuilder::default()
        .push_cx(2, 1)
        .expect("All qubits should be different")
        .push_ccx(0, 1, 2)
        .expect("All qubits should be different")
        .push_cx(2, 1)
        .expect("All qubits should be different")
        .build();

    let rhs = GraphBuilder::default()
        .push_cswap(0, 1, 2)
        .expect("All qubits should be different")
        .build();

    PatternRule::new(
        RuleMetadata::new(
            "G004",
            function_name!(),
            "CSWAP can be synthesized from CX and CCX gates",
            RuleCategory::GateSynthesis,
            100,
        ),
        lhs,
        rhs,
    )
    .expect("Built-in rule should be valid")
}

#[derive(Debug, Clone, Copy)]
enum Suggestion {
    Remove,
    H,
    X,
    Y,
    Z,
    S,
    Sdg,
    T,
    Tdg,
    P(f64),
    Rx(f64),
    Ry(f64),
}

impl Suggestion {
    const fn label(self) -> &'static str {
        match self {
            Self::Remove => "identity",
            Self::H => "H",
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::S => "S",
            Self::Sdg => "Sdg",
            Self::T => "T",
            Self::Tdg => "Tdg",
            Self::P(_) => "P",
            Self::Rx(_) => "RX",
            Self::Ry(_) => "RY",
        }
    }

    fn operations(self, qubit: usize) -> Vec<GateOperation> {
        match self {
            Self::Remove => Vec::new(),
            Self::H => vec![GateOperation::h(qubit)],
            Self::X => vec![GateOperation::x(qubit)],
            Self::Y => vec![GateOperation::y(qubit)],
            Self::Z => vec![GateOperation::z(qubit)],
            Self::S => vec![GateOperation::s(qubit)],
            Self::Sdg => vec![GateOperation::sdg(qubit)],
            Self::T => vec![GateOperation::t(qubit)],
            Self::Tdg => vec![GateOperation::tdg(qubit)],
            Self::P(angle) => {
                vec![GateOperation::try_p(angle, qubit).expect("The phase angle should be finite")]
            }
            Self::Rx(angle) => vec![
                GateOperation::try_rx(angle, qubit).expect("The rotation angle should be finite"),
            ],
            Self::Ry(angle) => vec![
                GateOperation::try_ry(angle, qubit).expect("The rotation angle should be finite"),
            ],
        }
    }

    fn apply(self, graph: &mut Graph, position: Position) {
        match self {
            Self::Remove => graph.remove_node(position),
            Self::H => graph.replace_node(GateType::H, position, None, None, None, None),
            Self::X => graph.replace_node(GateType::X, position, None, None, None, None),
            Self::Y => graph.replace_node(GateType::Y, position, None, None, None, None),
            Self::Z => graph.replace_node(GateType::Z, position, None, None, None, None),
            Self::S => graph.replace_node(GateType::S, position, None, None, None, None),
            Self::Sdg => graph.replace_node(GateType::SDG, position, None, None, None, None),
            Self::T => graph.replace_node(GateType::T, position, None, None, None, None),
            Self::Tdg => graph.replace_node(GateType::TDG, position, None, None, None, None),
            Self::P(angle) => {
                graph.replace_node(GateType::P, position, Some(angle), None, None, None);
            }
            Self::Rx(angle) => {
                graph.replace_node(GateType::RX, position, Some(angle), None, None, None);
            }
            Self::Ry(angle) => {
                graph.replace_node(GateType::RY, position, Some(angle), None, None, None);
            }
        }
    }
}

fn matches_angle(angle: f64, expected: f64, period: f64) -> bool {
    let difference = (angle - expected).rem_euclid(period);

    math::is_float_close_to_zero(difference) || math::is_float_close_to_zero(period - difference)
}

fn suggestion_for(node: &NodeView) -> Option<Suggestion> {
    if node.r#type() != GateType::U {
        return None;
    }

    let theta = node.theta()?;
    let phi = node.phi()?;
    let lambda = node.lambda()?;
    let phase = phi + lambda;

    if matches_angle(theta, 0.0, math::FULL_CYCLE) {
        if matches_angle(phase, 0.0, TAU) {
            return Some(Suggestion::Remove);
        }
        if matches_angle(phase, PI, TAU) {
            return Some(Suggestion::Z);
        }
        if matches_angle(phase, FRAC_PI_2, TAU) {
            return Some(Suggestion::S);
        }
        if matches_angle(phase, 3.0 * FRAC_PI_2, TAU) {
            return Some(Suggestion::Sdg);
        }
        if matches_angle(phase, FRAC_PI_4, TAU) {
            return Some(Suggestion::T);
        }
        if matches_angle(phase, 7.0 * FRAC_PI_4, TAU) {
            return Some(Suggestion::Tdg);
        }

        let normalized_phase = math::normalize_angle(phase, TAU).ok()?;

        return Some(Suggestion::P(normalized_phase));
    }

    if matches_angle(theta, PI, math::FULL_CYCLE) {
        if matches_angle(phi, 0.0, TAU) && matches_angle(lambda, PI, TAU) {
            return Some(Suggestion::X);
        }
        if matches_angle(phi, FRAC_PI_2, TAU) && matches_angle(lambda, FRAC_PI_2, TAU) {
            return Some(Suggestion::Y);
        }
    }

    if matches_angle(theta, FRAC_PI_2, math::FULL_CYCLE)
        && matches_angle(phi, 0.0, TAU)
        && matches_angle(lambda, PI, TAU)
    {
        return Some(Suggestion::H);
    }

    if matches_angle(phi, -FRAC_PI_2, TAU) && matches_angle(lambda, FRAC_PI_2, TAU) {
        let normalized_theta = math::normalize_angle(theta, math::FULL_CYCLE).ok()?;

        return Some(Suggestion::Rx(normalized_theta));
    }

    if matches_angle(phi, 0.0, TAU) && matches_angle(lambda, 0.0, TAU) {
        let normalized_theta = math::normalize_angle(theta, math::FULL_CYCLE).ok()?;

        return Some(Suggestion::Ry(normalized_theta));
    }

    None
}

fn rule_suggestion(graph: &Graph, positions: &HashSet<Position>) -> Option<Suggestion> {
    let position = positions.iter().next()?;
    let node = graph.get_node(*position)?;

    suggestion_for(&node)
}

#[derive(Debug)]
struct UnitarySynthesisRule {
    metadata: RuleMetadata,
    gate_types: HashSet<GateType>,
}

impl Rule for UnitarySynthesisRule {
    fn metadata(&self) -> &RuleMetadata {
        &self.metadata
    }

    fn required_gate_types(&self) -> &HashSet<GateType> {
        &self.gate_types
    }

    fn minimum_time_step_count(&self) -> usize {
        1
    }

    fn minimum_qubit_count(&self) -> usize {
        1
    }

    fn detect(&self, graph: &Graph) -> Vec<HashSet<Position>> {
        graph
            .iter_nodes_ordered_by_qubit()
            .filter(|node| suggestion_for(node).is_some())
            .map(|node| HashSet::from([node.position()]))
            .collect()
    }

    fn apply(&self, graph: &mut Graph) -> bool {
        let matches: Vec<(Position, Suggestion)> = graph
            .iter_nodes_ordered_by_qubit()
            .filter_map(|node| {
                suggestion_for(&node).map(|suggestion| (node.position(), suggestion))
            })
            .collect();

        if matches.is_empty() {
            return false;
        }

        for (position, suggestion) in matches {
            suggestion.apply(graph, position);
        }

        true
    }

    fn fix_operations(
        &self,
        graph: &Graph,
        positions: &HashSet<Position>,
    ) -> Option<Vec<GateOperation>> {
        let position = positions.iter().next()?;
        let suggestion = rule_suggestion(graph, positions)?;

        Some(suggestion.operations(position.qubit()))
    }

    fn message(&self, graph: &Graph, positions: &HashSet<Position>) -> Option<String> {
        let suggestion = rule_suggestion(graph, positions)?;

        if matches!(suggestion, Suggestion::Remove) {
            return Some("U gate is equivalent to identity and can be removed".to_owned());
        }

        Some(format!("U gate is equivalent to {}", suggestion.label()))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[named]
fn simplify_unitary() -> UnitarySynthesisRule {
    UnitarySynthesisRule {
        metadata: RuleMetadata::new(
            "G005",
            function_name!(),
            "U gate can be replaced by an equivalent gate",
            RuleCategory::GateSynthesis,
            100,
        ),
        gate_types: vec![GateType::U].into_iter().collect(),
    }
}
