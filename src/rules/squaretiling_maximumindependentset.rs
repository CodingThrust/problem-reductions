//! Reduction from Square Tiling to the decision version of MaximumIndependentSet.
//!
//! Each board cell becomes a clique with one vertex per tile type, and choices in
//! neighboring cells are adjacent when their touching colors differ.
//!
//! Vertices are numbered cell by cell in row-major order. In this order at most
//! `t(L + 1)` vertices are live at once for `t` tiles on an `L x L` board, so passing
//! `0..num_vertices` to a copy-line mapping gives a narrow layout.

use crate::models::decision::Decision;
use crate::models::graph::MaximumIndependentSet;
use crate::models::misc::SquareTiling;
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::types::One;

/// Result of reducing SquareTiling to DecisionMaximumIndependentSet.
#[derive(Debug, Clone)]
pub struct ReductionSquareTilingToDecisionMIS {
    target: Decision<MaximumIndependentSet<SimpleGraph, One>>,
    num_tiles: usize,
}

impl ReductionResult for ReductionSquareTilingToDecisionMIS {
    type Source = SquareTiling;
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
            .map(|(choice, _)| choice % self.num_tiles)
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionSquareTilingToDecisionMIS {}

// L^2 cliques have at most t^2/2 edges each, and the fewer than 2L^2 neighboring
// pairs of cells have at most t^2 mismatches each.
#[reduction(
    transform = {
        exact { num_vertices = "num_tiles * grid_size^2" },
        upper_bound { num_edges = "5 * num_tiles^2 * grid_size^2 / 2" },
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>> for SquareTiling {
    type Result = ReductionSquareTilingToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let (size, tiles) = (self.grid_size(), self.tiles());
        let overflow = || {
            crate::rules::ReductionError::integer_overflow::<
                Self,
                Decision<MaximumIndependentSet<SimpleGraph, One>>,
            >("counting cell-tile choices")
        };
        let num_cells = size.checked_mul(size).ok_or_else(overflow)?;
        let num_choices = num_cells.checked_mul(tiles.len()).ok_or_else(overflow)?;
        let bound =
            <Self as ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>>>::exact_i64(
                num_cells,
                "representing the number of board cells",
            )?;

        let mut edges = Vec::new();
        for cell in 0..num_cells {
            for (index, tile) in tiles.iter().enumerate() {
                let choice = cell * tiles.len() + index;
                edges
                    .extend((index + 1..tiles.len()).map(|other| (choice, choice - index + other)));
                for (other, next) in tiles.iter().enumerate() {
                    if cell % size + 1 < size && tile.1 != next.3 {
                        edges.push((choice, (cell + 1) * tiles.len() + other));
                    }
                    if cell / size + 1 < size && tile.2 != next.0 {
                        edges.push((choice, (cell + size) * tiles.len() + other));
                    }
                }
            }
        }

        let target = MaximumIndependentSet::new(
            SimpleGraph::new(num_choices, edges),
            vec![One; num_choices],
        );
        Ok(ReductionSquareTilingToDecisionMIS {
            target: Decision::new(target, bound),
            num_tiles: tiles.len(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "squaretiling_to_decisionmaximumindependentset",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<
                _,
                Decision<MaximumIndependentSet<SimpleGraph, One>>,
            >(
                SquareTiling::new(2, vec![(0, 1, 1, 0), (1, 0, 0, 1)], 2),
                SolutionPair {
                    source_config: serde_json::json!(vec![0, 1, 1, 0]),
                    target_config: serde_json::json!(vec![
                        true, false, false, true, false, true, true, false
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/squaretiling_maximumindependentset.rs"]
mod tests;
