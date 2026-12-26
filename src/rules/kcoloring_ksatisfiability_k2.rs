//! Reduction from 2-Coloring to 2-SAT.
//!
//! A vertex's variable is true when it has color 1. Each edge `(u, v)` gives
//! `(u ∨ v)` and `(¬u ∨ ¬v)`, which together say that its endpoints differ.

use crate::models::formula::{CNFClause, KSatisfiability};
use crate::models::graph::KColoring;
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::variant::K2;

/// Result of reducing 2-Coloring to 2-SAT.
#[derive(Debug, Clone)]
pub struct Reduction2ColoringTo2SAT {
    target: KSatisfiability<K2>,
}

impl ReductionResult for Reduction2ColoringTo2SAT {
    type Source = KColoring<K2, SimpleGraph>;
    type Target = KSatisfiability<K2>;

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
            "target assignment gives both endpoints of an edge the same color",
        )?;
        Ok(target_solution
            .iter()
            .map(|&bit| usize::from(bit))
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for Reduction2ColoringTo2SAT {}

#[reduction(transform = exact {
    num_vars = "num_vertices",
    num_clauses = "2 * num_edges",
    num_literals = "4 * num_edges",
})]
impl ReduceTo<KSatisfiability<K2>> for KColoring<K2, SimpleGraph> {
    type Result = Reduction2ColoringTo2SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let construction = <Self as ReduceTo<KSatisfiability<K2>>>::target_construction;
        let color = SatVariableAllocator::new("2-Coloring to 2-SAT", 0)
            .and_then(|mut variables| variables.allocate_many(self.num_vertices()))
            .map_err(construction)?;
        let mut clauses = Vec::with_capacity(2 * self.num_edges());
        for (u, v) in self.graph().edges() {
            clauses.push(CNFClause::new(vec![color[u], color[v]]));
            clauses.push(CNFClause::new(vec![-color[u], -color[v]]));
        }
        let target =
            KSatisfiability::try_new(self.num_vertices(), clauses).map_err(construction)?;
        Ok(Reduction2ColoringTo2SAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "kcoloring_k2_to_ksatisfiability_k2",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K2>>(
                KColoring::<K2, _>::new(SimpleGraph::cycle(4)),
                SolutionPair {
                    source_config: serde_json::json!([0, 1, 0, 1]),
                    target_config: serde_json::json!([false, true, false, true]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/kcoloring_ksatisfiability_k2.rs"]
mod tests;
