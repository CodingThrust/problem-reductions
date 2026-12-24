//! Reduction from 3-Coloring to 3-SAT.
//!
//! Variable `x_{v,c}` allows color `c` at vertex `v`. Every vertex needs an
//! allowed color, and an edge may not allow the same color at both endpoints.
//! A vertex may have several allowed colors, any of which is valid. An edge
//! clause repeats its last literal to reach width three.

use crate::models::formula::{CNFClause, KSatisfiability};
use crate::models::graph::KColoring;
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::variant::K3;

/// Result of reducing 3-Coloring to 3-SAT.
#[derive(Debug, Clone)]
pub struct Reduction3ColoringTo3SAT {
    target: KSatisfiability<K3>,
}

impl ReductionResult for Reduction3ColoringTo3SAT {
    type Source = KColoring<K3, SimpleGraph>;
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
            "target assignment does not allow a proper coloring",
        )?;
        Ok(target_solution
            .as_chunks::<3>()
            .0
            .iter()
            .map(|allowed| {
                allowed
                    .iter()
                    .position(|&color| color)
                    .expect("a satisfied vertex clause has a true literal")
            })
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for Reduction3ColoringTo3SAT {}

#[reduction(transform = exact {
    num_vars = "3 * num_vertices",
    num_clauses = "num_vertices + 3 * num_edges",
    num_literals = "3 * num_vertices + 9 * num_edges",
})]
impl ReduceTo<KSatisfiability<K3>> for KColoring<K3, SimpleGraph> {
    type Result = Reduction3ColoringTo3SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let construction = <Self as ReduceTo<KSatisfiability<K3>>>::target_construction;
        let mut variables =
            SatVariableAllocator::new("3-Coloring to 3-SAT", 0).map_err(construction)?;
        let allowed = (0..self.num_vertices())
            .map(|_| variables.allocate_many(3))
            .collect::<Result<Vec<_>, _>>()
            .map_err(construction)?;
        let mut clauses: Vec<_> = allowed.iter().cloned().map(CNFClause::new).collect();
        for (u, v) in self.graph().edges() {
            for (&a, &b) in allowed[u].iter().zip(&allowed[v]) {
                clauses.push(CNFClause::new(vec![-a, -b, -b]));
            }
        }
        let target =
            KSatisfiability::try_new(variables.num_vars(), clauses).map_err(construction)?;
        Ok(Reduction3ColoringTo3SAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "kcoloring_k3_to_ksatisfiability_k3",
        build: || {
            let colors = [0, 1, 1, 0, 2];
            let allowed: Vec<bool> = colors
                .iter()
                .flat_map(|&color| (0..3).map(move |c| c == color))
                .collect();
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K3>>(
                KColoring::<K3, _>::new(SimpleGraph::new(
                    5,
                    vec![(0, 1), (0, 2), (1, 3), (2, 3), (2, 4), (3, 4)],
                )),
                SolutionPair {
                    source_config: serde_json::json!(colors),
                    target_config: serde_json::json!(allowed),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/kcoloring_ksatisfiability_k3.rs"]
mod tests;
