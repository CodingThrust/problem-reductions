//! Reduction from Maximum 2 x 2 Square Packing to MIS on a King's subgraph.
//!
//! Each legal square becomes the King's site at its top-left cell. Two squares share
//! a cell exactly when both coordinates of their corners differ by at most one,
//! which is King's adjacency. Packings and independent sets therefore correspond
//! one to one, with equal sizes.

use crate::models::graph::MaximumIndependentSet;
use crate::models::misc::Maximum2x2SquarePacking;
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::KingsSubgraph;
use crate::types::One;

/// Vertex `v` is the square at position index `positions[v]` of the source.
#[derive(Debug, Clone)]
pub struct ReductionSquarePackingToKingsMIS {
    target: MaximumIndependentSet<KingsSubgraph, One>,
    positions: Vec<usize>,
    num_positions: usize,
}

impl ReductionResult for ReductionSquarePackingToKingsMIS {
    type Source = Maximum2x2SquarePacking;
    type Target = MaximumIndependentSet<KingsSubgraph, One>;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            &self.target,
            target_solution,
            |value| value.is_valid(),
            "target sites are not independent",
        )?;
        let mut packing = vec![false; self.num_positions];
        for (&position, &selected) in self.positions.iter().zip(target_solution) {
            packing[position] = selected;
        }
        Ok(packing)
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionSquarePackingToKingsMIS {}

// Every site has at most eight neighbors.
#[reduction(transform = {
    exact {
        num_vertices = "num_legal_squares",
    },
    upper_bound {
        num_edges = "4 * num_legal_squares",
    },
})]
impl ReduceTo<MaximumIndependentSet<KingsSubgraph, One>> for Maximum2x2SquarePacking {
    type Result = ReductionSquarePackingToKingsMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let squares = self.legal_squares();
        // A legal square needs at least two columns.
        let width = self.num_cols().saturating_sub(1);
        let positions = squares
            .iter()
            .map(|&(row, column)| row * width + column)
            .collect();
        let sites = squares
            .iter()
            .map(|&(row, column)| {
                Ok((
                    Self::exact_i64(row, "converting a bitmap row to a site coordinate")?,
                    Self::exact_i64(column, "converting a bitmap column to a site coordinate")?,
                ))
            })
            .collect::<Result<Vec<_>, crate::rules::ReductionError>>()?;
        let count = sites.len();
        Ok(ReductionSquarePackingToKingsMIS {
            target: MaximumIndependentSet::new(KingsSubgraph::new(sites), vec![One; count]),
            positions,
            num_positions: self.num_positions(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    vec![crate::example_db::specs::RuleExampleSpec {
        id: "maximum2x2squarepacking_to_kings_maximumindependentset",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<
                _,
                MaximumIndependentSet<KingsSubgraph, One>,
            >(
                crate::models::misc::maximum_2x2_square_packing::canonical_example(),
                crate::export::SolutionPair {
                    source_config: serde_json::json!([
                        true, false, false, false, false, false, true, false
                    ]),
                    target_config: serde_json::json!([true, false, false, false, true, false]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/maximum2x2squarepacking_maximumindependentset.rs"]
mod tests;
