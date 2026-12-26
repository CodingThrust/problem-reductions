//! Three-Edge-Coloring problem implementation.
//!
//! Given a graph, color its edges with three colors so that edges sharing an
//! endpoint get different colors.

use crate::registry::{FieldInfo, ProblemSchemaEntry, VariantDimension};
use crate::topology::{Graph, SimpleGraph};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use crate::variant::VariantParam;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "ThreeEdgeColoring",
        display_name: "Three-Edge-Coloring",
        aliases: &[],
        dimensions: &[
            VariantDimension::new("graph", "SimpleGraph", &["SimpleGraph"]),
        ],
        category: crate::registry::ProblemCategory::Graph,
        module_path: module_path!(),
        description: "Color edges with three colors so that edges sharing an endpoint differ",
        fields: &[
            FieldInfo { name: "graph", type_name: "G", description: "The underlying graph G=(V,E)" },
        ],
    }
}

/// Three-Edge-Coloring problem.
///
/// A solution gives edge `i` of `graph.edges()` a color in `0..3`. Edges that
/// share an endpoint must have different colors, so a vertex of degree four or
/// more makes the instance infeasible.
///
/// # Example
///
/// ```
/// use problemreductions::models::graph::ThreeEdgeColoring;
/// use problemreductions::topology::SimpleGraph;
/// use problemreductions::{BruteForce, Problem};
///
/// // The opposite edges of K4 form three matchings.
/// let problem = ThreeEdgeColoring::new(SimpleGraph::complete(4));
/// assert!(problem.evaluate(&vec![0, 1, 2, 2, 1, 0]).unwrap());
/// assert!(BruteForce::new().solve(&problem).unwrap().is_some());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreeEdgeColoring<G> {
    graph: G,
}

impl<G: Graph> ThreeEdgeColoring<G> {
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

impl<G> Problem for ThreeEdgeColoring<G>
where
    G: Graph + VariantParam,
{
    const NAME: &'static str = "ThreeEdgeColoring";
    type Solution = Vec<usize>;
    type Value = Or;

    crate::problem_parameters![("num_edges", num_edges), ("num_vertices", num_vertices),];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.num_edges() || config.iter().any(|&color| color >= 3) {
            return Err(EvaluationError::InvalidConfiguration(
                "edge coloring must give each edge a color in 0..3".into(),
            ));
        }
        let mut used = vec![[false; 3]; self.num_vertices()];
        Ok(Or(self.graph.edges().into_iter().zip(config).all(
            |((u, v), &color)| {
                !std::mem::replace(&mut used[u][color], true)
                    && !std::mem::replace(&mut used[v][color], true)
            },
        )))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![G]
    }
}

impl<G> crate::solvers::BruteForceProblem for ThreeEdgeColoring<G>
where
    G: Graph + VariantParam,
{
    fn dimensions(&self) -> Vec<usize> {
        vec![3; self.num_edges()]
    }
}

crate::declare_variants! {
    // Kowalik (2009).
    default ThreeEdgeColoring<SimpleGraph> => "1.344^num_vertices",
}

crate::register_brute_force! {
    ThreeEdgeColoring<SimpleGraph>,
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "three_edge_coloring_simplegraph",
        instance: Box::new(ThreeEdgeColoring::new(SimpleGraph::new(
            6,
            vec![
                (0, 1),
                (0, 2),
                (1, 2),
                (3, 4),
                (3, 5),
                (4, 5),
                (0, 3),
                (1, 4),
            ],
        ))),
        optimal_config: serde_json::json!([0, 1, 2, 0, 1, 2, 2, 1]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/graph/three_edge_coloring.rs"]
mod tests;
