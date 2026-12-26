//! Dominating Induced Matching problem implementation.
//!
//! Given a graph, select edges so that every edge is dominated exactly once,
//! where an edge dominates itself and the edges sharing an endpoint with it.

use crate::registry::{FieldInfo, ProblemSchemaEntry, VariantDimension};
use crate::topology::{Graph, SimpleGraph};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use crate::variant::VariantParam;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "DominatingInducedMatching",
        display_name: "Dominating Induced Matching",
        aliases: &[],
        dimensions: &[
            VariantDimension::new("graph", "SimpleGraph", &["SimpleGraph"]),
        ],
        category: crate::registry::ProblemCategory::Graph,
        module_path: module_path!(),
        description: "Select edges so that every edge is dominated by exactly one of them",
        fields: &[
            FieldInfo { name: "graph", type_name: "G", description: "The underlying graph G=(V,E)" },
        ],
    }
}

/// Dominating Induced Matching problem, also called Efficient Edge Domination.
///
/// A solution marks the selected edges of `graph.edges()`. Every edge must be
/// dominated by exactly one selected edge, so the selected edges form an
/// induced matching.
///
/// # Example
///
/// ```
/// use problemreductions::models::graph::DominatingInducedMatching;
/// use problemreductions::topology::SimpleGraph;
/// use problemreductions::{BruteForce, Problem};
///
/// // The middle edge of a path on four vertices dominates all three edges.
/// let problem = DominatingInducedMatching::new(SimpleGraph::path(4));
/// assert!(problem.evaluate(&vec![false, true, false]).unwrap());
/// // A cycle on four vertices has none.
/// let cycle = DominatingInducedMatching::new(SimpleGraph::cycle(4));
/// assert!(BruteForce::new().solve(&cycle).unwrap().is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DominatingInducedMatching<G> {
    graph: G,
}

impl<G: Graph> DominatingInducedMatching<G> {
    /// Create a new problem from a graph.
    pub fn new(graph: G) -> Self {
        Self { graph }
    }

    /// Get a reference to the underlying graph.
    pub fn graph(&self) -> &G {
        &self.graph
    }

    /// Get the number of vertices.
    pub fn num_vertices(&self) -> usize {
        self.graph.num_vertices()
    }

    /// Get the number of edges.
    pub fn num_edges(&self) -> usize {
        self.graph.num_edges()
    }
}

impl<G> Problem for DominatingInducedMatching<G>
where
    G: Graph + VariantParam,
{
    const NAME: &'static str = "DominatingInducedMatching";
    type Solution = Vec<bool>;
    type Value = Or;

    crate::problem_parameters![("num_edges", num_edges), ("num_vertices", num_vertices),];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.num_edges() {
            return Err(EvaluationError::InvalidConfiguration(
                "edge-selection length does not match the graph".into(),
            ));
        }
        let edges = self.graph.edges();
        let mut selected_degree = vec![0usize; self.num_vertices()];
        for (&(u, v), _) in edges.iter().zip(config).filter(|(_, selected)| **selected) {
            selected_degree[u] += 1;
            selected_degree[v] += 1;
        }
        // A selected edge is counted at both of its endpoints.
        Ok(Or(edges.iter().zip(config).all(|(&(u, v), &selected)| {
            selected_degree[u] + selected_degree[v] == 1 + usize::from(selected)
        })))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![G]
    }
}

impl<G> crate::solvers::BruteForceProblem for DominatingInducedMatching<G>
where
    G: Graph + VariantParam,
{
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.num_edges()]
    }
}

crate::declare_variants! {
    // Xiao and Nagamochi (2015).
    default DominatingInducedMatching<SimpleGraph> => "1.1467^num_vertices",
}

crate::register_brute_force! {
    DominatingInducedMatching<SimpleGraph> decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "dominating_induced_matching_simplegraph",
        instance: Box::new(DominatingInducedMatching::new(SimpleGraph::new(
            7,
            vec![(0, 1), (1, 2), (2, 3), (3, 4), (1, 5), (4, 6)],
        ))),
        optimal_config: serde_json::json!([true, false, false, true, false, false]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/graph/dominating_induced_matching.rs"]
mod tests;
