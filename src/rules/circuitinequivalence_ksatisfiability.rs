//! Reduction from Circuit Inequivalence to 3-SAT.
//!
//! The inputs and the gates of both graphs become variables. Three Tseitin
//! clauses per gate fix its value, and two clauses make the outputs differ.

use crate::models::formula::{CNFClause, CircuitInequivalence, KSatisfiability};
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::variant::K3;

/// Result of reducing Circuit Inequivalence to 3-SAT.
///
/// The first `num_inputs` target variables are the inputs, followed by the gates
/// of the left and then of the right graph.
#[derive(Debug, Clone)]
pub struct ReductionCircuitInequivalenceTo3SAT {
    target: KSatisfiability<K3>,
    num_inputs: usize,
}

impl ReductionResult for ReductionCircuitInequivalenceTo3SAT {
    type Source = CircuitInequivalence;
    type Target = KSatisfiability<K3>;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target assignment does not describe an input on which the outputs differ",
        )?;
        Ok(target_solution[..self.num_inputs].to_vec())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionCircuitInequivalenceTo3SAT {}

#[reduction(transform = exact {
    num_vars = "num_inputs + num_gates",
    num_clauses = "3 * num_gates + 2",
    num_literals = "9 * num_gates + 6",
})]
impl ReduceTo<KSatisfiability<K3>> for CircuitInequivalence {
    type Result = ReductionCircuitInequivalenceTo3SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut variables = SatVariableAllocator::new("Circuit Inequivalence to 3-SAT", 0)
            .map_err(Self::target_construction)?;
        let inputs = variables
            .allocate_many(self.num_inputs())
            .map_err(Self::target_construction)?;

        let mut clauses = Vec::new();
        let mut outputs = Vec::new();
        for (gates, output) in self.graphs() {
            // The variables of this graph's nodes, in node order.
            let mut nodes = inputs.clone();
            let rename = |nodes: &[i64], literal: i64| {
                literal.signum() * nodes[literal.unsigned_abs() as usize - 1]
            };
            for &(a, b) in gates {
                let gate = variables.allocate().map_err(Self::target_construction)?;
                let (a, b) = (rename(&nodes, a), rename(&nodes, b));
                clauses.push(CNFClause::new(vec![a, -gate, -gate]));
                clauses.push(CNFClause::new(vec![b, -gate, -gate]));
                clauses.push(CNFClause::new(vec![-a, -b, gate]));
                nodes.push(gate);
            }
            outputs.push(rename(&nodes, output));
        }
        let (left, right) = (outputs[0], outputs[1]);
        clauses.push(CNFClause::new(vec![left, right, right]));
        clauses.push(CNFClause::new(vec![-left, -right, -right]));

        let target = KSatisfiability::try_new(variables.num_vars(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionCircuitInequivalenceTo3SAT {
            target,
            num_inputs: self.num_inputs(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "circuitinequivalence_to_ksatisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K3>>(
                CircuitInequivalence::new(
                    3,
                    vec![(-2, -3), (1, -4)],
                    5,
                    vec![(1, 2), (2, 3), (-4, -5)],
                    -6,
                ),
                SolutionPair {
                    source_config: serde_json::json!([true, false, true]),
                    // The left gates are 0, 1 and the right gates 0, 0, 1.
                    target_config: serde_json::json!([
                        true, false, true, false, true, false, false, true
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/circuitinequivalence_ksatisfiability.rs"]
mod tests;
