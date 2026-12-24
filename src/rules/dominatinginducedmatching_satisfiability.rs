//! Reduction from Dominating Induced Matching to Satisfiability.
//!
//! One variable per edge states that it is selected, and one per vertex that it
//! is matched, meaning that a selected edge contains it. A sequential counter
//! allows at most one selected edge per vertex. Every edge must have a matched
//! endpoint, and one with two matched endpoints must be selected.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::graph::DominatingInducedMatching;
use crate::reduction;
use crate::rules::sat_helpers::{SatVariableAllocator, at_most_one};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};

/// Result of reducing Dominating Induced Matching to Satisfiability.
///
/// The first `num_edges` target variables are the edge selections, followed by
/// one variable per vertex and the counter variables.
#[derive(Debug, Clone)]
pub struct ReductionDominatingInducedMatchingToSAT {
    target: Satisfiability,
    num_edges: usize,
}

impl ReductionResult for ReductionDominatingInducedMatchingToSAT {
    type Source = DominatingInducedMatching<SimpleGraph>;
    type Target = Satisfiability;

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
            "target assignment does not satisfy the induced-matching clauses",
        )?;
        Ok(target_solution[..self.num_edges].to_vec())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionDominatingInducedMatchingToSAT {}

// The degrees d sum to 2 * num_edges. A vertex adds at most d counter variables
// and 3d counter clauses, and d + 1 clauses defining its matched variable. Each
// edge adds two clauses with five literals.
#[reduction(transform = upper_bound {
    num_vars = "num_vertices + 3 * num_edges",
    num_clauses = "num_vertices + 10 * num_edges",
    num_literals = "num_vertices + 23 * num_edges",
})]
impl ReduceTo<Satisfiability> for DominatingInducedMatching<SimpleGraph> {
    type Result = ReductionDominatingInducedMatchingToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut variables = SatVariableAllocator::new("Dominating Induced Matching to SAT", 0)
            .map_err(Self::target_construction)?;
        let selected = variables
            .allocate_many(self.num_edges())
            .map_err(Self::target_construction)?;
        let matched = variables
            .allocate_many(self.num_vertices())
            .map_err(Self::target_construction)?;
        let edges = self.graph().edges();
        let mut incident = vec![Vec::new(); self.num_vertices()];
        for (&(u, v), &edge) in edges.iter().zip(&selected) {
            incident[u].push(edge);
            incident[v].push(edge);
        }

        let mut clauses = Vec::new();
        for (edges, &vertex) in incident.iter().zip(&matched) {
            clauses.extend(
                edges
                    .iter()
                    .map(|&edge| CNFClause::new(vec![-edge, vertex])),
            );
            clauses.push(CNFClause::new([&[-vertex], edges.as_slice()].concat()));
            clauses.extend(at_most_one(edges, &mut variables).map_err(Self::target_construction)?);
        }
        for (&(u, v), &edge) in edges.iter().zip(&selected) {
            clauses.push(CNFClause::new(vec![matched[u], matched[v]]));
            clauses.push(CNFClause::new(vec![-matched[u], -matched[v], edge]));
        }
        let target = Satisfiability::try_new(variables.num_vars(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionDominatingInducedMatchingToSAT {
            target,
            num_edges: self.num_edges(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "dominatinginducedmatching_to_satisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                DominatingInducedMatching::new(SimpleGraph::new(
                    7,
                    vec![(0, 1), (1, 2), (2, 3), (3, 4), (1, 5), (4, 6)],
                )),
                SolutionPair {
                    source_config: serde_json::json!([true, false, false, true, false, false]),
                    target_config: serde_json::json!([
                        true, false, false, true, false, false, true, true, false, true, true,
                        false, false, true, true, false, false, true
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/dominatinginducedmatching_satisfiability.rs"]
mod tests;
