//! Reduction from PartitionIntoPathsOfLength2 to decision MaximumIndependentSet.
//!
//! One target vertex per vertex triple of G that induces at least two edges
//! (a path of length 2 or a triangle); two triples are adjacent when they share
//! a vertex. A valid partition of the 3q vertices is exactly q pairwise disjoint
//! such triples, so the bound is q = |V| / 3.

use crate::models::decision::Decision;
use crate::models::graph::{MaximumIndependentSet, PartitionIntoPathsOfLength2};
use crate::reduction;
use crate::rules::conflict_graph::{
    DecisionMis, decision_mis, groups_of_selected, shared_resource_edges,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::types::One;

/// Result of reducing PartitionIntoPathsOfLength2 to decision MIS.
#[derive(Debug, Clone)]
pub struct ReductionPPL2ToDecisionMIS {
    target: DecisionMis,
    /// Vertex triple of each target vertex.
    triples: Vec<Vec<usize>>,
}

impl ReductionResult for ReductionPPL2ToDecisionMIS {
    type Source = PartitionIntoPathsOfLength2<SimpleGraph>;
    type Target = DecisionMis;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The selected triples are disjoint and cover every vertex; the i-th
    /// selected triple becomes group i.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target independent set does not cover the vertices with paths",
        )?;
        Ok(groups_of_selected(&self.triples, target_solution))
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionPPL2ToDecisionMIS {}

#[reduction(
    transform = upper_bound {
        num_vertices = "num_edges * num_vertices",
        num_edges = "num_edges * num_vertices^3",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>>
    for PartitionIntoPathsOfLength2<SimpleGraph>
{
    type Result = ReductionPPL2ToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let graph = self.graph();
        let n = graph.num_vertices();
        let mut triples = Vec::new();
        for u in 0..n {
            for v in u + 1..n {
                for w in v + 1..n {
                    let induced = usize::from(graph.has_edge(u, v))
                        + usize::from(graph.has_edge(u, w))
                        + usize::from(graph.has_edge(v, w));
                    if induced >= 2 {
                        triples.push(vec![u, v, w]);
                    }
                }
            }
        }
        let edges = shared_resource_edges(&triples);
        let target = decision_mis::<Self>(triples.len(), edges, n / 3)?;
        Ok(ReductionPPL2ToDecisionMIS { target, triples })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "partitionintopathsoflength2_to_decisionmaximumindependentset",
        build: || {
            // The path 0-1-2-3-4-5 has the triples {0,1,2}, {1,2,3}, {2,3,4}, {3,4,5}.
            let source = PartitionIntoPathsOfLength2::new(SimpleGraph::new(
                6,
                vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)],
            ));
            crate::example_db::specs::rule_example_with_witness::<_, DecisionMis>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([0, 0, 0, 1, 1, 1]),
                    target_config: serde_json::json!([true, false, false, true]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/partitionintopathsoflength2_decisionmaximumindependentset.rs"]
mod tests;
