//! Efficient Dominating Set problem implementation.
//!
//! Given a graph, select vertices so that every vertex is dominated exactly
//! once, where a vertex dominates itself and its neighbors.

use crate::registry::{FieldInfo, ProblemSchemaEntry, VariantDimension};
use crate::topology::{Graph, SimpleGraph};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use crate::variant::VariantParam;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "EfficientDominatingSet",
        display_name: "Efficient Dominating Set",
        aliases: &[],
        dimensions: &[
            VariantDimension::new("graph", "SimpleGraph", &["SimpleGraph"]),
        ],
        category: crate::registry::ProblemCategory::Graph,
        module_path: module_path!(),
        description: "Select vertices so that every closed neighborhood contains exactly one of them",
        fields: &[
            FieldInfo { name: "graph", type_name: "G", description: "The underlying graph G=(V,E)" },
        ],
    }
}

/// Efficient Dominating Set problem, also called Perfect Code.
///
/// A solution marks the selected vertices. The closed neighborhood of every
/// vertex must contain exactly one of them.
///
/// # Example
///
/// ```
/// use problemreductions::models::graph::EfficientDominatingSet;
/// use problemreductions::topology::SimpleGraph;
/// use problemreductions::{BruteForce, Problem};
///
/// // The two ends of a path on four vertices.
/// let problem = EfficientDominatingSet::new(SimpleGraph::path(4));
/// assert!(problem.evaluate(&vec![true, false, false, true]).unwrap());
/// // A cycle on four vertices has none.
/// let cycle = EfficientDominatingSet::new(SimpleGraph::cycle(4));
/// assert!(BruteForce::new().solve(&cycle).unwrap().is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EfficientDominatingSet<G> {
    graph: G,
}

impl<G: Graph> EfficientDominatingSet<G> {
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

impl<G> Problem for EfficientDominatingSet<G>
where
    G: Graph + VariantParam,
{
    const NAME: &'static str = "EfficientDominatingSet";
    type Solution = Vec<bool>;
    type Value = Or;

    crate::problem_parameters![("num_edges", num_edges), ("num_vertices", num_vertices),];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.num_vertices() {
            return Err(EvaluationError::InvalidConfiguration(
                "vertex-selection length does not match the graph".into(),
            ));
        }
        let mut dominators: Vec<usize> = config.iter().map(|&selected| selected.into()).collect();
        for (u, v) in self.graph.edges() {
            dominators[u] += usize::from(config[v]);
            dominators[v] += usize::from(config[u]);
        }
        Ok(Or(dominators.into_iter().all(|count| count == 1)))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![G]
    }
}

impl<G> crate::solvers::BruteForceProblem for EfficientDominatingSet<G>
where
    G: Graph + VariantParam,
{
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.num_vertices()]
    }
}

crate::declare_variants! {
    // Exact satisfiability in O(1.1674^n) (Hoi, 2020): one variable per vertex
    // and one clause per closed neighborhood.
    default EfficientDominatingSet<SimpleGraph> => "1.1674^num_vertices",
}

crate::register_brute_force! {
    EfficientDominatingSet<SimpleGraph> decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "efficient_dominating_set_simplegraph",
        instance: Box::new(EfficientDominatingSet::new(SimpleGraph::new(
            6,
            vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (2, 5)],
        ))),
        optimal_config: serde_json::json!([false, true, false, false, true, false]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/graph/efficient_dominating_set.rs"]
mod tests;
