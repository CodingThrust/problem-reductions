//! Reduction from runtime K-Coloring to the decision version of MaximumIndependentSet.
//!
//! Each vertex becomes a clique with one vertex per color, and equal colors are
//! adjacent across every edge. A coloring is an independent set meeting every clique.

use crate::models::decision::Decision;
use crate::models::graph::{KColoring, MaximumIndependentSet};
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::types::One;
use crate::variant::KN;

/// Result of reducing KColoring to DecisionMaximumIndependentSet.
#[derive(Debug, Clone)]
pub struct ReductionKColoringToDecisionMIS {
    target: Decision<MaximumIndependentSet<SimpleGraph, One>>,
    /// Palette size after dropping colors no coloring needs.
    num_colors: usize,
}

impl ReductionResult for ReductionKColoringToDecisionMIS {
    type Source = KColoring<KN, SimpleGraph>;
    type Target = Decision<MaximumIndependentSet<SimpleGraph, One>>;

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
            "target independent set does not choose once in every group",
        )?;
        Ok(target_solution
            .iter()
            .enumerate()
            .filter(|&(_, &selected)| selected)
            .map(|(choice, _)| choice % self.num_colors)
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionKColoringToDecisionMIS {}

// With k' = min(k, n): nk' vertices, nk'(k' - 1)/2 clique edges and one edge per
// source edge and color.
#[reduction(
    transform = upper_bound {
        num_vertices = "num_vertices * num_colors",
        num_edges = "num_vertices * num_colors^2 / 2 + num_edges * num_colors",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>> for KColoring<KN, SimpleGraph> {
    type Result = ReductionKColoringToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let num_vertices = self.num_vertices();
        // A coloring uses at most n colors, so a larger palette never helps.
        let num_colors = self.num_colors().min(num_vertices);
        let bound =
            <Self as ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>>>::exact_i64(
                num_vertices,
                "representing the number of colored vertices",
            )?;
        let num_choices = num_vertices.checked_mul(num_colors).ok_or_else(|| {
            crate::rules::ReductionError::integer_overflow::<
                Self,
                Decision<MaximumIndependentSet<SimpleGraph, One>>,
            >("counting vertex-color choices")
        })?;

        let choice = |vertex: usize, color: usize| vertex * num_colors + color;
        let mut edges = Vec::new();
        for vertex in 0..num_vertices {
            for first in 0..num_colors {
                for second in first + 1..num_colors {
                    edges.push((choice(vertex, first), choice(vertex, second)));
                }
            }
        }
        for (u, v) in self.graph().edges() {
            edges.extend((0..num_colors).map(|color| (choice(u, color), choice(v, color))));
        }

        let target = MaximumIndependentSet::new(
            SimpleGraph::new(num_choices, edges),
            vec![One; num_choices],
        );
        Ok(ReductionKColoringToDecisionMIS {
            target: Decision::new(target, bound),
            num_colors,
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "kcoloring_to_decisionmaximumindependentset",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<
                _,
                Decision<MaximumIndependentSet<SimpleGraph, One>>,
            >(
                KColoring::<KN, _>::with_k(
                    SimpleGraph::new(4, vec![(0, 1), (1, 2), (2, 3), (0, 3)]),
                    2,
                ),
                SolutionPair {
                    source_config: serde_json::json!(vec![0, 1, 0, 1]),
                    target_config: serde_json::json!(vec![
                        true, false, false, true, true, false, false, true
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/kcoloring_maximumindependentset.rs"]
mod tests;
