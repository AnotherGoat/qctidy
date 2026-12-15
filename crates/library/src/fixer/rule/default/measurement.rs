use std::any::Any;
use std::collections::HashSet;
use std::sync::Arc;

use function_name::named;

use crate::{GateType, Graph, Position, Rule, RuleCategory, RuleMetadata, RuleRegistry};

#[derive(Debug)]
struct NoMeasurementsRule {
    metadata: RuleMetadata,
    gate_types: HashSet<GateType>,
}

impl Rule for NoMeasurementsRule {
    fn metadata(&self) -> &RuleMetadata {
        &self.metadata
    }

    fn required_gate_types(&self) -> &HashSet<GateType> {
        &self.gate_types
    }

    fn minimum_time_step_count(&self) -> usize {
        0
    }

    fn minimum_qubit_count(&self) -> usize {
        1
    }

    fn detect(&self, graph: &Graph) -> Vec<HashSet<Position>> {
        if graph.measurement_count() == 0 {
            vec![HashSet::new()]
        } else {
            Vec::new()
        }
    }

    fn apply(&self, _graph: &mut Graph) -> bool {
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn register(registry: &mut RuleRegistry) {
    registry.register(Arc::new(no_measurements()));
}

#[named]
fn no_measurements() -> NoMeasurementsRule {
    NoMeasurementsRule {
        metadata: RuleMetadata::new(
            "M001",
            function_name!(),
            "Circuit has no measurements",
            RuleCategory::Measurement,
            0,
        ),
        gate_types: HashSet::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::{Graph, GraphBuilder, Rule, RuleCategory, RuleConfiguration, RuleSeverity, fixer};

    use super::no_measurements;

    #[test]
    fn detects_a_circuit_without_measurements() {
        let graph = GraphBuilder::new(2)
            .push_h(0)
            .push_cx(0, 1)
            .unwrap()
            .build();

        let matches = no_measurements().detect(&graph);

        assert_eq!(matches, vec![HashSet::new()]);
    }

    #[test]
    fn detects_an_empty_circuit_with_qubits() {
        let graph = Graph::new(2);

        assert_eq!(no_measurements().detect(&graph).len(), 1);
    }

    #[test]
    fn ignores_circuits_with_measurements() {
        let graph = GraphBuilder::new(1).push_h(0).push_measure(0, 0).build();

        assert!(no_measurements().detect(&graph).is_empty());
    }

    #[test]
    fn ignores_circuits_without_qubits() {
        let graph = Graph::new(0);
        let configuration = RuleConfiguration::new(RuleSeverity::Warn);

        let diagnostics = fixer::detect(&graph, &configuration);

        assert!(diagnostics.is_empty());
    }

    #[test]
    fn is_registered_under_the_measurement_category() {
        let rule = no_measurements();
        let metadata = rule.metadata();
        assert_eq!(*metadata.code(), "M001");
        assert_eq!(metadata.category(), RuleCategory::Measurement);
        assert_eq!(metadata.category().code(), "M");
        assert!(
            fixer::default_rules()
                .iter()
                .any(|metadata| *metadata.code() == "M001")
        );
    }

    #[test]
    fn detects_a_circuit_level_diagnostic_without_positions() {
        let graph = GraphBuilder::new(1).push_h(0).build();
        let configuration = RuleConfiguration::new(RuleSeverity::Warn);

        let diagnostics = fixer::detect(&graph, &configuration);
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| *diagnostic.metadata().code() == "M001")
            .expect("M001 should be detected");

        assert!(diagnostic.positions().is_empty());
        assert!(diagnostic.replacement().is_none());
    }
}
