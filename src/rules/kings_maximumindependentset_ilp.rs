//! Reduction from MaximumIndependentSet on a King's subgraph to binary ILP.
//!
//! Variables: one binary variable per vertex, equal to 1 when it is selected.
//! Constraints: at most one selected vertex in each 2 x 2 block of sites.
//! Objective: maximize the total selected weight.
//!
//! Two vertices are adjacent exactly when some 2 x 2 block contains both, so the
//! blocks express every edge. They are also the maximal cliques of the graph,
//! which makes the linear relaxation tighter than one row per edge.

use crate::models::algebraic::{ILP, LinearConstraint, ObjectiveSense};
use crate::models::graph::MaximumIndependentSet;
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::KingsSubgraph;
use crate::types::{One, WeightElement};
use crate::variant::VariantParam;
use std::collections::BTreeMap;
use std::marker::PhantomData;

/// Result of reducing King's-graph MIS to ILP; variable `v` selects vertex `v`.
#[derive(Debug, Clone)]
pub struct ReductionKingsISToILP<W> {
    target: ILP<bool>,
    _marker: PhantomData<W>,
}

impl<W> ReductionResult for ReductionKingsISToILP<W>
where
    W: WeightElement + VariantParam,
{
    type Source = MaximumIndependentSet<KingsSubgraph, W>;
    type Target = ILP<bool>;

    fn target_problem(&self) -> &ILP<bool> {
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
            "target assignment selects two vertices of one block",
        )?;

        Ok(target_solution.iter().map(|&value| value == 1).collect())
    }
}

/// Vertex sets of the 2 x 2 blocks holding at least two vertices, without blocks
/// whose vertices all lie in another kept block.
fn maximal_blocks(positions: &[(i64, i64)]) -> Vec<Vec<usize>> {
    // Block corners reach one below the smallest coordinate, so they need i128.
    let mut blocks = BTreeMap::<(i128, i128), Vec<usize>>::new();
    for (vertex, &(row, column)) in positions.iter().enumerate() {
        for (down, right) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            blocks
                .entry((i128::from(row) - down, i128::from(column) - right))
                .or_default()
                .push(vertex);
        }
    }
    blocks.retain(|_, block| block.len() > 1);

    // Blocks sharing a vertex have corners at most one apart. Of equal blocks,
    // the one with the smallest corner is kept.
    let is_redundant = |corner: &(i128, i128), block: &[usize]| {
        (-1..=1)
            .flat_map(|down| (-1..=1).map(move |right| (corner.0 + down, corner.1 + right)))
            .filter_map(|other| blocks.get_key_value(&other))
            .any(|(other, larger)| {
                (larger.len() > block.len() || (larger.len() == block.len() && other < corner))
                    && block.iter().all(|vertex| larger.contains(vertex))
            })
    };
    blocks
        .iter()
        .filter(|(corner, block)| !is_redundant(corner, block))
        .map(|(_, block)| block.clone())
        .collect()
}

#[rustfmt::skip]
macro_rules! impl_kings_mis_to_ilp {
    ($weight:ty) => {
        // Each vertex lies in four blocks, and each kept block has at least two vertices.
        #[reduction(transform = {
            exact {
                num_vars = "num_vertices",
            },
            upper_bound {
                max_constraint_magnitude_bits = "1",
                num_constraints = "2 * num_vertices",
                num_nonzeros = "4 * num_vertices",
            },
        })]
        impl ReduceTo<ILP<bool>> for MaximumIndependentSet<KingsSubgraph, $weight> {
            type Result = ReductionKingsISToILP<$weight>;

            fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
                let constraints = maximal_blocks(self.graph().positions())
                    .into_iter()
                    .map(|block| {
                        LinearConstraint::le(block.into_iter().map(|v| (v, 1)).collect(), 1)
                    })
                    .collect();
                let objective = self
                    .weights()
                    .iter()
                    .enumerate()
                    .map(|(vertex, weight)| (vertex, weight.to_sum()))
                    .collect();
                let target = ILP::new(
                    self.weights().len(),
                    constraints,
                    objective,
                    ObjectiveSense::Maximize,
                )
                .map_err(<Self as ReduceTo<ILP<bool>>>::target_construction)?;
                Ok(ReductionKingsISToILP {
                    target,
                    _marker: PhantomData,
                })
            }
        }
    };
}

impl_kings_mis_to_ilp!(One);
impl_kings_mis_to_ilp!(i64);

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::example_db::specs::{RuleExampleSpec, rule_example_via_ilp};

    // A plus shape with one extra corner site.
    fn sites() -> KingsSubgraph {
        KingsSubgraph::new(vec![(0, 1), (1, 0), (1, 1), (1, 2), (2, 1), (2, 2)])
    }
    vec![
        RuleExampleSpec {
            id: "kings_maximumindependentset_to_ilp",
            build: || {
                rule_example_via_ilp::<_, bool>(MaximumIndependentSet::new(sites(), vec![One; 6]))
            },
        },
        RuleExampleSpec {
            id: "weighted_kings_maximumindependentset_to_ilp",
            build: || {
                rule_example_via_ilp::<_, bool>(MaximumIndependentSet::new(
                    sites(),
                    vec![2, 3, 9, 4, 1, 5],
                ))
            },
        },
    ]
}

#[cfg(test)]
#[path = "../unit_tests/rules/kings_maximumindependentset_ilp.rs"]
mod tests;
