//! Reduction from OneInThreeSatisfiability to decision MaximumIndependentSet.
//!
//! For every clause, one target vertex per assignment of the clause's distinct
//! variables that makes exactly one literal occurrence true. Two vertices are
//! adjacent when they belong to the same clause or give a shared variable
//! different values. A one-in-three assignment is a consistent choice of one
//! local assignment per clause, so the bound is the number of clauses.

use crate::models::decision::Decision;
use crate::models::formula::OneInThreeSatisfiability;
use crate::models::graph::MaximumIndependentSet;
use crate::reduction;
use crate::rules::conflict_graph::{
    DecisionMis, decision_mis, disagreeing_assignment_edges, selected_vertices,
    shared_resource_edges,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::types::One;

/// Result of reducing OneInThreeSatisfiability to decision MIS.
#[derive(Debug, Clone)]
pub struct ReductionOneInThreeSATToDecisionMIS {
    target: DecisionMis,
    /// The `(variable, value)` pairs fixed by each target vertex (0-indexed variables).
    assignments: Vec<Vec<(usize, bool)>>,
    num_vars: usize,
}

impl ReductionResult for ReductionOneInThreeSATToDecisionMIS {
    type Source = OneInThreeSatisfiability;
    type Target = DecisionMis;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The selected local assignments agree on shared variables, so they combine
    /// into one assignment. Variables that occur in no clause are unconstrained
    /// and set to false.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target independent set does not choose a local assignment for every clause",
        )?;
        let mut assignment = vec![false; self.num_vars];
        for piece in selected_vertices(target_solution) {
            for &(variable, value) in &self.assignments[piece] {
                assignment[variable] = value;
            }
        }
        Ok(assignment)
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionOneInThreeSATToDecisionMIS {}

#[reduction(
    transform = upper_bound {
        num_vertices = "3 * num_clauses",
        num_edges = "9 * num_clauses^2 / 2",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>> for OneInThreeSatisfiability {
    type Result = ReductionOneInThreeSATToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut clause_of = Vec::new();
        let mut assignments = Vec::new();
        for (clause_index, clause) in self.clauses().iter().enumerate() {
            let literal_variables = clause.variables();
            let mut variables = literal_variables.clone();
            variables.sort_unstable();
            variables.dedup();
            // Position of each literal's variable among the clause's distinct variables.
            let positions: Vec<usize> = literal_variables
                .iter()
                .map(|&var| variables.partition_point(|&other| other < var))
                .collect();
            // A clause has at most three distinct variables, so at most 8 masks.
            for mask in 0..1usize << variables.len() {
                let value = |position: usize| mask >> position & 1 == 1;
                let true_literals = positions
                    .iter()
                    .zip(&clause.literals)
                    .filter(|&(&position, &lit)| value(position) == (lit > 0))
                    .count();
                if true_literals == 1 {
                    clause_of.push(vec![clause_index]);
                    assignments.push(
                        variables
                            .iter()
                            .enumerate()
                            .map(|(position, &var)| (var, value(position)))
                            .collect(),
                    );
                }
            }
        }
        let mut edges = shared_resource_edges(&clause_of);
        edges.extend(disagreeing_assignment_edges(&assignments));
        let target = decision_mis::<Self>(assignments.len(), edges, self.num_clauses())?;
        Ok(ReductionOneInThreeSATToDecisionMIS {
            target,
            assignments,
            num_vars: self.num_vars(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;
    use crate::models::formula::CNFClause;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "oneinthreesatisfiability_to_decisionmaximumindependentset",
        build: || {
            let source = OneInThreeSatisfiability::new(
                4,
                vec![
                    CNFClause::new(vec![1, 2, 3]),
                    CNFClause::new(vec![-1, 3, 4]),
                    CNFClause::new(vec![2, -3, -4]),
                ],
            );
            let mut target_config = vec![false; 9];
            for piece in [0, 5, 7] {
                target_config[piece] = true;
            }
            crate::example_db::specs::rule_example_with_witness::<_, DecisionMis>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([true, false, false, true]),
                    target_config: serde_json::json!(target_config),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/oneinthreesatisfiability_decisionmaximumindependentset.rs"]
mod tests;
