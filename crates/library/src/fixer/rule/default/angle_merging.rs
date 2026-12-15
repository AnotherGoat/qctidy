use std::collections::HashSet;
use std::mem;
use std::sync::Arc;

use function_name::named;

use crate::{
    CanonicalizationRule, GateOperation, GateType, Graph, Position, RuleCategory, RuleMetadata,
    RuleRegistry, domain::math,
};

pub(crate) fn register(registry: &mut RuleRegistry) {
    registry.register_all(vec![
        Arc::new(merge_rx_rotations()),
        Arc::new(merge_ry_rotations()),
        Arc::new(merge_rz_rotations()),
    ]);
}

fn rotation_runs(graph: &Graph, gate: GateType) -> Vec<Vec<Position>> {
    let mut runs = Vec::new();
    let mut current_qubit = None;
    let mut run = Vec::new();

    for node in graph.iter_nodes_ordered_by_qubit() {
        let qubit = node.position().qubit();

        if current_qubit != Some(qubit) {
            flush_run(&mut run, &mut runs);
            current_qubit = Some(qubit);
        }

        if node.r#type() == gate {
            run.push(node.position());
        } else {
            flush_run(&mut run, &mut runs);
        }
    }

    flush_run(&mut run, &mut runs);
    runs
}

fn flush_run(run: &mut Vec<Position>, runs: &mut Vec<Vec<Position>>) {
    if run.len() >= 2 {
        runs.push(mem::take(run));
    } else {
        run.clear();
    }
}

fn merged_angle(
    graph: &Graph,
    positions: &HashSet<Position>,
    gate: GateType,
) -> Option<(Position, f64)> {
    let mut sorted_positions: Vec<Position> = positions.iter().copied().collect();
    sorted_positions.sort_unstable_by_key(Position::time_step);

    let first_position = *sorted_positions.first()?;
    let qubit = first_position.qubit();
    let mut sum = 0.0;

    for position in &sorted_positions {
        if position.qubit() != qubit {
            return None;
        }

        let node = graph.get_node(*position)?;

        if node.r#type() != gate {
            return None;
        }

        sum += node.semantic_angle()?;
    }

    let angle = if math::is_float_close_to_zero(sum) {
        0.0
    } else {
        math::normalize_angle(sum, math::FULL_CYCLE).ok()?
    };

    Some((first_position, angle))
}

fn node_parameters(gate: GateType, angle: f64) -> (Option<f64>, Option<f64>) {
    if gate == GateType::RZ {
        (None, Some(angle))
    } else {
        (Some(angle), None)
    }
}

#[expect(clippy::wildcard_enum_match_arm)]
fn operation_for(gate: GateType, angle: f64, qubit: usize) -> Option<GateOperation> {
    match gate {
        GateType::RX => GateOperation::try_rx(angle, qubit).ok(),
        GateType::RY => GateOperation::try_ry(angle, qubit).ok(),
        GateType::RZ => GateOperation::try_rz(angle, qubit).ok(),
        _ => None,
    }
}

fn rotation_merge_rule(metadata: RuleMetadata, gate: GateType) -> CanonicalizationRule {
    CanonicalizationRule::new(
        metadata,
        vec![gate].into_iter().collect(),
        2,
        1,
        Box::new(move |graph: &Graph| {
            rotation_runs(graph, gate)
                .into_iter()
                .map(|run| run.into_iter().collect())
                .collect()
        }),
        Box::new(move |graph: &mut Graph| {
            let runs = rotation_runs(graph, gate);
            let mut changed = false;

            for run in runs {
                let positions: HashSet<Position> = run.iter().copied().collect();

                let Some((first_position, angle)) = merged_angle(graph, &positions, gate) else {
                    continue;
                };

                if math::is_float_close_to_zero(angle) {
                    for position in &run {
                        graph.remove_node(*position);
                    }
                } else {
                    let (theta, phi) = node_parameters(gate, angle);
                    graph.replace_node(gate, first_position, theta, phi, None, None);

                    for position in run.iter().skip(1) {
                        graph.remove_node(*position);
                    }
                }

                changed = true;
            }

            changed
        }),
    )
    .with_fix(Box::new(
        move |graph: &Graph, positions: &HashSet<Position>| {
            if positions.len() < 2 {
                return None;
            }

            let (first_position, angle) = merged_angle(graph, positions, gate)?;

            if math::is_float_close_to_zero(angle) {
                return Some(Vec::new());
            }

            Some(vec![operation_for(gate, angle, first_position.qubit())?])
        },
    ))
}

#[named]
pub(crate) fn merge_rx_rotations() -> CanonicalizationRule {
    rotation_merge_rule(
        RuleMetadata::new(
            "A001",
            function_name!(),
            "Consecutive RX gates can be merged into one",
            RuleCategory::AngleMerging,
            100,
        ),
        GateType::RX,
    )
}

#[named]
pub(crate) fn merge_ry_rotations() -> CanonicalizationRule {
    rotation_merge_rule(
        RuleMetadata::new(
            "A002",
            function_name!(),
            "Consecutive RY gates can be merged into one",
            RuleCategory::AngleMerging,
            100,
        ),
        GateType::RY,
    )
}

#[named]
pub(crate) fn merge_rz_rotations() -> CanonicalizationRule {
    rotation_merge_rule(
        RuleMetadata::new(
            "A003",
            function_name!(),
            "Consecutive RZ gates can be merged into one",
            RuleCategory::AngleMerging,
            100,
        ),
        GateType::RZ,
    )
}
