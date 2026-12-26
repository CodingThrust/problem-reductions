//! Reduction from PartitionIntoTriangles to decision MaximumIndependentSet.
//!
//! One target vertex per triangle of G; two triangles are adjacent when they
//! share a vertex. A partition of the 3q vertices into triangles is exactly q
//! pairwise disjoint triangles, so the bound is q = |V| / 3.

use crate::models::decision::Decision;
use crate::models::graph::{MaximumIndependentSet, PartitionIntoTriangles};
use crate::reduction;
use crate::rules::conflict_graph::{
    DecisionMis, decision_mis, groups_of_selected, shared_resource_edges,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::types::One;

/// Result of reducing PartitionIntoTriangles to decision MIS.
#[derive(Debug, Clone)]
pub struct ReductionPITToDecisionMIS {
    target: DecisionMis,
    /// Vertex triple of each target vertex.
    triangles: Vec<Vec<usize>>,
}

impl ReductionResult for ReductionPITToDecisionMIS {
    type Source = PartitionIntoTriangles<SimpleGraph>;
    type Target = DecisionMis;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The selected triangles are disjoint and cover every vertex; the i-th
    /// selected triangle becomes group i.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target independent set does not cover the vertices with triangles",
        )?;
        Ok(groups_of_selected(&self.triangles, target_solution))
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionPITToDecisionMIS {}

#[reduction(
    transform = upper_bound {
        num_vertices = "num_vertices^3 / 6",
        num_edges = "num_vertices^5 / 8",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>>
    for PartitionIntoTriangles<SimpleGraph>
{
    type Result = ReductionPITToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let graph = self.graph();
        let n = graph.num_vertices();
        let mut triangles = Vec::new();
        for u in 0..n {
            for v in (u + 1..n).filter(|&v| graph.has_edge(u, v)) {
                for w in (v + 1..n).filter(|&w| graph.has_edge(u, w) && graph.has_edge(v, w)) {
                    triangles.push(vec![u, v, w]);
                }
            }
        }
        let edges = shared_resource_edges(&triangles);
        let target = decision_mis::<Self>(triangles.len(), edges, n / 3)?;
        Ok(ReductionPITToDecisionMIS { target, triangles })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "partitionintotriangles_to_decisionmaximumindependentset",
        build: || {
            // Triangles {0,1,2}, {1,2,3}, {3,4,5}; only the outer two are disjoint.
            let source = PartitionIntoTriangles::new(SimpleGraph::new(
                6,
                vec![
                    (0, 1),
                    (0, 2),
                    (1, 2),
                    (1, 3),
                    (2, 3),
                    (3, 4),
                    (3, 5),
                    (4, 5),
                ],
            ));
            crate::example_db::specs::rule_example_with_witness::<_, DecisionMis>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([0, 0, 0, 1, 1, 1]),
                    target_config: serde_json::json!([true, false, true]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/partitionintotriangles_decisionmaximumindependentset.rs"]
mod tests;
