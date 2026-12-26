//! Reduction from PartitionIntoCliques to KColoring via complement graphs.
//!
//! A vertex set is a clique of G exactly when it is independent in the
//! complement graph, so a partition of V into at most K cliques of G is a
//! proper colouring of the complement with K colours.

use crate::models::graph::{KColoring, PartitionIntoCliques};
use crate::reduction;
use crate::rules::graph_helpers::complement_edges;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::variant::KN;

/// Result of reducing PartitionIntoCliques to KColoring.
#[derive(Debug, Clone)]
pub struct ReductionPartitionIntoCliquesToKColoring {
    target: KColoring<KN, SimpleGraph>,
}

impl ReductionResult for ReductionPartitionIntoCliquesToKColoring {
    type Source = PartitionIntoCliques<SimpleGraph>;
    type Target = KColoring<KN, SimpleGraph>;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// Colour classes of the complement are the clique classes.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target colouring is not proper",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionPartitionIntoCliquesToKColoring {}

#[reduction(
    transform = {
        exact {
            num_vertices = "num_vertices",
            num_edges = "num_vertices * (num_vertices - 1) / 2 - num_edges",
        },
        upper_bound {
            num_colors = "num_vertices",
        },
    }
)]
impl ReduceTo<KColoring<KN, SimpleGraph>> for PartitionIntoCliques<SimpleGraph> {
    type Result = ReductionPartitionIntoCliquesToKColoring;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let graph =
            SimpleGraph::try_new(self.graph().num_vertices(), complement_edges(self.graph()))
                .map_err(<Self as ReduceTo<KColoring<KN, SimpleGraph>>>::target_construction)?;
        Ok(ReductionPartitionIntoCliquesToKColoring {
            target: KColoring::with_k(graph, self.num_cliques()),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "partitionintocliques_to_kcoloring",
        build: || {
            // Cliques {0,1,2} and {3,4}, joined by the edge {2,3}.
            let source = PartitionIntoCliques::new(
                SimpleGraph::new(5, vec![(0, 1), (0, 2), (1, 2), (2, 3), (3, 4)]),
                2,
            );
            crate::example_db::specs::rule_example_with_witness::<_, KColoring<KN, SimpleGraph>>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([0, 0, 0, 1, 1]),
                    target_config: serde_json::json!([0, 0, 0, 1, 1]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/partitionintocliques_kcoloring.rs"]
mod tests;
