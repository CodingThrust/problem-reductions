//! Reduction from Efficient Dominating Set to Satisfiability.
//!
//! One variable per vertex states that it is selected. Every closed neighborhood
//! gets a clause requiring a selected vertex and a sequential counter forbidding
//! two.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::graph::EfficientDominatingSet;
use crate::reduction;
use crate::rules::sat_helpers::{SatVariableAllocator, at_most_one};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};

/// Result of reducing Efficient Dominating Set to Satisfiability.
///
/// The first `num_vertices` target variables are the vertex selections; the
/// counter variables follow.
#[derive(Debug, Clone)]
pub struct ReductionEfficientDominatingSetToSAT {
    target: Satisfiability,
    num_vertices: usize,
}

impl ReductionResult for ReductionEfficientDominatingSetToSAT {
    type Source = EfficientDominatingSet<SimpleGraph>;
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
            "target assignment does not satisfy the unique-domination clauses",
        )?;
        Ok(target_solution[..self.num_vertices].to_vec())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionEfficientDominatingSetToSAT {}

// The closed neighborhoods have num_vertices + 2 * num_edges members in total. A
// vertex of degree d adds d counter variables and at most 3d counter clauses.
#[reduction(transform = {
    exact {
        num_vars = "num_vertices + 2 * num_edges",
    },
    upper_bound {
        num_clauses = "num_vertices + 6 * num_edges",
        num_literals = "num_vertices + 14 * num_edges",
    },
})]
impl ReduceTo<Satisfiability> for EfficientDominatingSet<SimpleGraph> {
    type Result = ReductionEfficientDominatingSetToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut variables = SatVariableAllocator::new("Efficient Dominating Set to SAT", 0)
            .map_err(Self::target_construction)?;
        let selected = variables
            .allocate_many(self.num_vertices())
            .map_err(Self::target_construction)?;
        let mut closed_neighborhoods: Vec<Vec<i64>> = selected.iter().map(|&v| vec![v]).collect();
        for (u, v) in self.graph().edges() {
            closed_neighborhoods[u].push(selected[v]);
            closed_neighborhoods[v].push(selected[u]);
        }

        let mut clauses = Vec::new();
        for mut literals in closed_neighborhoods {
            literals.sort_unstable();
            let counter =
                at_most_one(&literals, &mut variables).map_err(Self::target_construction)?;
            clauses.push(CNFClause::new(literals));
            clauses.extend(counter);
        }
        let target = Satisfiability::try_new(variables.num_vars(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionEfficientDominatingSetToSAT {
            target,
            num_vertices: self.num_vertices(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "efficientdominatingset_to_satisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                EfficientDominatingSet::new(SimpleGraph::new(
                    6,
                    vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (2, 5)],
                )),
                SolutionPair {
                    source_config: serde_json::json!([false, true, false, false, true, false]),
                    target_config: serde_json::json!([
                        false, true, false, false, true, false, false, false, true, true, true,
                        true, false, false, false, true, false, true
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/efficientdominatingset_satisfiability.rs"]
mod tests;
