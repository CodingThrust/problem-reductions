//! Reduction from KClique to decision MaximumIndependentSet.
//!
//! A vertex set is a clique of G exactly when it is independent in the
//! complement graph, so G has a clique of size at least k iff the complement
//! has an independent set of size at least k.

use crate::models::decision::Decision;
use crate::models::graph::{KClique, MaximumIndependentSet};
use crate::reduction;
use crate::rules::conflict_graph::{DecisionMis, decision_mis};
use crate::rules::graph_helpers::complement_edges;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::types::One;

/// Result of reducing KClique to decision MIS on the complement graph.
#[derive(Debug, Clone)]
pub struct ReductionKCliqueToDecisionMIS {
    target: DecisionMis,
}

impl ReductionResult for ReductionKCliqueToDecisionMIS {
    type Source = KClique<SimpleGraph>;
    type Target = DecisionMis;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The independent set of the complement is the clique itself.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target independent set is smaller than k",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionKCliqueToDecisionMIS {}

#[reduction(
    transform = exact {
        num_vertices = "num_vertices",
        num_edges = "num_vertices * (num_vertices - 1) / 2 - num_edges",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>> for KClique<SimpleGraph> {
    type Result = ReductionKCliqueToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let target = decision_mis::<Self>(
            self.num_vertices(),
            complement_edges(self.graph()),
            self.k(),
        )?;
        Ok(ReductionKCliqueToDecisionMIS { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "kclique_to_decisionmaximumindependentset",
        build: || {
            let source = KClique::new(
                SimpleGraph::new(5, vec![(0, 1), (0, 2), (1, 2), (1, 3), (2, 3), (3, 4)]),
                3,
            );
            crate::example_db::specs::rule_example_with_witness::<_, DecisionMis>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([false, true, true, true, false]),
                    target_config: serde_json::json!([false, true, true, true, false]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/kclique_decisionmaximumindependentset.rs"]
mod tests;
