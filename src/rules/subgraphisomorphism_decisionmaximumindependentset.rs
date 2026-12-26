//! Reduction from SubgraphIsomorphism to decision MaximumIndependentSet.
//!
//! One target vertex `(u, a)` stands for "pattern vertex u maps to host vertex
//! a". Two pairs conflict when they map one pattern vertex twice, use one host
//! vertex twice, or send a pattern edge to a host non-edge. An embedding is a
//! conflict-free choice of one pair per pattern vertex, so the bound is the
//! number of pattern vertices.

use crate::models::decision::Decision;
use crate::models::graph::{MaximumIndependentSet, SubgraphIsomorphism};
use crate::reduction;
use crate::rules::conflict_graph::{
    DecisionMis, decision_mis, selected_vertices, shared_resource_edges,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::types::One;

/// Result of reducing SubgraphIsomorphism to decision MIS.
///
/// Target vertex `u * num_host_vertices + a` is the pair `(u, a)`.
#[derive(Debug, Clone)]
pub struct ReductionSubIsoToDecisionMIS {
    target: DecisionMis,
    num_host_vertices: usize,
}

impl ReductionResult for ReductionSubIsoToDecisionMIS {
    type Source = SubgraphIsomorphism;
    type Target = DecisionMis;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// A certifying independent set holds exactly one pair per pattern vertex.
    /// Pairs are numbered pattern-vertex-major, so the selected vertices list
    /// the images of pattern vertices 0, 1, ... in order.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target independent set does not map every pattern vertex",
        )?;
        Ok(selected_vertices(target_solution)
            .map(|pair| pair % self.num_host_vertices)
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionSubIsoToDecisionMIS {}

#[reduction(
    transform = exact {
        num_vertices = "num_pattern_vertices * num_host_vertices",
        num_edges = "num_pattern_vertices * num_host_vertices * (num_host_vertices - 1) / 2 + num_host_vertices * num_pattern_vertices * (num_pattern_vertices - 1) / 2 + num_pattern_edges * (num_host_vertices * (num_host_vertices - 1) - 2 * num_host_edges)",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>> for SubgraphIsomorphism {
    type Result = ReductionSubIsoToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let (host, pattern) = (self.host_graph(), self.pattern_graph());
        let (n_host, n_pattern) = (host.num_vertices(), pattern.num_vertices());
        let pair = |u: usize, a: usize| u * n_host + a;
        // Pattern vertex u is resource u; host vertex a is resource n_pattern + a.
        let pieces: Vec<Vec<usize>> = (0..n_pattern)
            .flat_map(|u| (0..n_host).map(move |a| vec![u, n_pattern + a]))
            .collect();
        let mut edges = shared_resource_edges(&pieces);
        for (u, v) in pattern.edges() {
            for a in 0..n_host {
                for b in (0..n_host).filter(|&b| b != a && !host.has_edge(a, b)) {
                    edges.push((pair(u, a), pair(v, b)));
                }
            }
        }
        let target = decision_mis::<Self>(pieces.len(), edges, n_pattern)?;
        Ok(ReductionSubIsoToDecisionMIS {
            target,
            num_host_vertices: n_host,
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "subgraphisomorphism_to_decisionmaximumindependentset",
        build: || {
            // Embed the path 0-1-2 into the 4-cycle 0-1-2-3-0.
            let source = SubgraphIsomorphism::new(
                SimpleGraph::new(4, vec![(0, 1), (1, 2), (2, 3), (0, 3)]),
                SimpleGraph::new(3, vec![(0, 1), (1, 2)]),
            );
            let mut target_config = vec![false; 12];
            for pair in [0, 5, 10] {
                target_config[pair] = true;
            }
            crate::example_db::specs::rule_example_with_witness::<_, DecisionMis>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([0, 1, 2]),
                    target_config: serde_json::json!(target_config),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/subgraphisomorphism_decisionmaximumindependentset.rs"]
mod tests;
