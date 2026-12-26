//! Reduction from Subset Sum to the decision version of MaximumIndependentSet.
//!
//! A ripple-carry adder grid has one row per item and one column per bit. Each cell
//! is a clique over the legal rows of the full-adder table
//! `sum_in + bit * selected + carry_in = sum_out + 2 * carry_out`,
//! and choices in neighboring cells are adjacent when a shared wire disagrees.
//!
//! Vertices are numbered cell by cell, item after item from the least significant
//! bit. In this order at most `8(B + 1)` vertices are live at once for `B` bits, so
//! passing `0..num_vertices` to a copy-line mapping gives a narrow layout.

use crate::models::decision::Decision;
use crate::models::graph::MaximumIndependentSet;
use crate::models::misc::SubsetSum;
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::types::One;
use num_traits::Zero;
use std::ops::Range;

/// Result of reducing SubsetSum to DecisionMaximumIndependentSet.
#[derive(Debug, Clone)]
pub struct ReductionSubsetSumToDecisionMIS {
    target: Decision<MaximumIndependentSet<SimpleGraph, One>>,
    /// The item selected by a vertex, recorded in the least significant column.
    selected_item: Vec<Option<usize>>,
    num_items: usize,
}

impl ReductionResult for ReductionSubsetSumToDecisionMIS {
    type Source = SubsetSum;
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
        let mut selection = vec![false; self.num_items];
        for (item, _) in self
            .selected_item
            .iter()
            .zip(target_solution)
            .filter(|&(_, &chosen)| chosen)
        {
            if let Some(item) = *item {
                selection[item] = true;
            }
        }
        Ok(selection)
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionSubsetSumToDecisionMIS {}

/// One row of the full-adder table.
#[derive(Debug, Clone, Copy)]
struct AdderChoice {
    sum_in: bool,
    selected: bool,
    carry_in: bool,
    sum_out: bool,
    carry_out: bool,
}

/// The eight legal rows for a fixed item bit; the outputs are determined by the inputs.
fn adder_table(bit: bool) -> impl Iterator<Item = AdderChoice> {
    (0..8u8).map(move |inputs| {
        let [sum_in, selected, carry_in] = [1, 2, 4].map(|mask| inputs & mask != 0);
        let total = u8::from(sum_in) + u8::from(bit && selected) + u8::from(carry_in);
        AdderChoice {
            sum_in,
            selected,
            carry_in,
            sum_out: total % 2 == 1,
            carry_out: total >= 2,
        }
    })
}

// Each of the nB cells has at most 8 choices: 28 clique edges, and 64 conflicts with
// each of its right and lower neighbors.
#[reduction(
    transform = upper_bound {
        num_vertices = "8 * num_elements * max_numeric_magnitude_bits",
        num_edges = "156 * num_elements * max_numeric_magnitude_bits",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>> for SubsetSum {
    type Result = ReductionSubsetSumToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let (sizes, target_sum) = (self.sizes(), self.target());
        let bits = 0..self.max_numeric_magnitude_bits();
        let mut choices: Vec<AdderChoice> = Vec::new();
        let mut selected_item = Vec::new();
        let mut edges = Vec::new();
        let mut row_above: Vec<Range<usize>> = Vec::new();
        for (item, size) in sizes.iter().enumerate() {
            let mut row: Vec<Range<usize>> = Vec::new();
            for bit in bits.clone() {
                let start = choices.len();
                choices.extend(adder_table(size.bit(bit)).filter(|choice| {
                    !(item == 0 && choice.sum_in
                        || bit == 0 && choice.carry_in
                        || bit + 1 == bits.end && choice.carry_out
                        || item + 1 == sizes.len() && choice.sum_out != target_sum.bit(bit))
                }));
                let cell = start..choices.len();
                for vertex in cell.clone() {
                    let choice = choices[vertex];
                    selected_item.push((bit == 0 && choice.selected).then_some(item));
                    edges.extend((start..vertex).map(|other| (other, vertex)));
                    if let Some(left) = row.last() {
                        edges.extend(left.clone().filter_map(|other| {
                            let left = choices[other];
                            (left.selected != choice.selected || left.carry_out != choice.carry_in)
                                .then_some((other, vertex))
                        }));
                    }
                    if let Some(above) = row_above.get(row.len()) {
                        edges.extend(above.clone().filter_map(|other| {
                            (choices[other].sum_out != choice.sum_in).then_some((other, vertex))
                        }));
                    }
                }
                row.push(cell);
            }
            row_above = row;
        }

        // One choice per cell. Without items the sum is zero, so a positive target
        // needs a bound the empty graph cannot meet.
        let num_cells = if sizes.is_empty() {
            usize::from(!target_sum.is_zero())
        } else {
            sizes.len().checked_mul(row_above.len()).ok_or_else(|| {
                crate::rules::ReductionError::integer_overflow::<
                    Self,
                    Decision<MaximumIndependentSet<SimpleGraph, One>>,
                >("counting adder cells")
            })?
        };
        let bound =
            <Self as ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>>>::exact_i64(
                num_cells,
                "representing the number of adder cells",
            )?;
        let target = MaximumIndependentSet::new(
            SimpleGraph::new(choices.len(), edges),
            vec![One; choices.len()],
        );
        Ok(ReductionSubsetSumToDecisionMIS {
            target: Decision::new(target, bound),
            selected_item,
            num_items: sizes.len(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "subsetsum_to_decisionmaximumindependentset",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<
                _,
                Decision<MaximumIndependentSet<SimpleGraph, One>>,
            >(
                SubsetSum::new(vec![1u32, 2], 2u32),
                SolutionPair {
                    source_config: serde_json::json!(vec![false, true]),
                    target_config: serde_json::json!(vec![
                        true, false, true, false, false, false, false, true, false, true, false
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/subsetsum_maximumindependentset.rs"]
mod tests;
