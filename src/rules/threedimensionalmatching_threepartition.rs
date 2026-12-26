//! Reduction from ThreeDimensionalMatching to ThreePartition.
//!
//! Direct linear construction (Dhar et al. 2026, Appendix A, Lemma A.1) with
//! small modulo-32 tags: every source triple contributes nine items and three
//! target groups.

use crate::models::misc::ThreePartition;
use crate::models::set::ThreeDimensionalMatching;
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Number of target items emitted for each source triple.
const ITEMS_PER_TRIPLE: usize = 9;
/// Slot of the H item within a triple's nine items.
const H_SLOT: usize = 3;
/// Slot of the W item within a triple's nine items.
const W_SLOT: usize = 2;

/// Result of reducing ThreeDimensionalMatching to ThreePartition.
///
/// In the regular case, the items of source triple `e` occupy target indices
/// `9e..9e+9` in the order U, V, W, H, X0, X1, Y0, Y1, P.
#[derive(Debug, Clone)]
pub struct ReductionThreeDimensionalMatchingToThreePartition {
    target: ThreePartition,
    num_source_triples: usize,
    /// Target indices of the flagged W items, one per W coordinate.
    flagged_w_items: Vec<usize>,
}

impl ReductionResult for ReductionThreeDimensionalMatchingToThreePartition {
    type Source = ThreeDimensionalMatching;
    type Target = ThreePartition;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// Select exactly the triples whose H item shares a group with a flagged
    /// W item.
    ///
    /// The fixed outputs never reach the decoder: for `q = 0` there are no
    /// triples, and the uncovered-coordinate instance has no feasible witness.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target assignment is not a feasible 3-partition",
        )?;

        let mut flagged_group = vec![false; self.target.num_groups()];
        for &item in &self.flagged_w_items {
            flagged_group[target_solution[item]] = true;
        }
        Ok((0..self.num_source_triples)
            .map(|triple| flagged_group[target_solution[ITEMS_PER_TRIPLE * triple + H_SLOT]])
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionThreeDimensionalMatchingToThreePartition {}

#[reduction(
    transform = upper_bound {
        // Regular case: 9m items, 3m groups, B = 384q^3 + 243 < 2^(3q+10).
        // Fixed YES/NO outputs: 3 or 6 items with bound 3 or 20.
        bound = "384 * universe_size^3 + 243",
        max_numeric_magnitude_bits = "3 * universe_size + 10",
        num_elements = "9 * num_triples + 6",
        num_groups = "3 * num_triples + 2",
    })]
impl ReduceTo<ThreePartition> for ThreeDimensionalMatching {
    type Result = ReductionThreeDimensionalMatchingToThreePartition;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let q = self.universe_size();
        let m = self.num_triples();
        let fixed = |sizes: Vec<i64>, bound| ReductionThreeDimensionalMatchingToThreePartition {
            target: ThreePartition::new(sizes, bound),
            num_source_triples: m,
            flagged_w_items: Vec::new(),
        };

        if q == 0 {
            // The empty matching covers the empty universe.
            return Ok(fixed(vec![1, 1, 1], 3));
        }

        // first[p][v] is the first triple whose coordinate in part p is v.
        let mut first = [vec![None; q], vec![None; q], vec![None; q]];
        for (triple, &(i, j, k)) in self.triples().iter().enumerate() {
            for (part, vertex) in [i, j, k].into_iter().enumerate() {
                first[part][vertex].get_or_insert(triple);
            }
        }
        if first.iter().flatten().any(Option::is_none) {
            return Ok(fixed(vec![6, 6, 6, 6, 7, 9], 20));
        }

        let overflow = |context| {
            crate::rules::ReductionError::integer_overflow::<ThreeDimensionalMatching, ThreePartition>(
                context,
            )
        };
        let q_num = i64::try_from(q).map_err(|_| overflow("converting q to i64"))?;
        let q2 = q_num
            .checked_mul(q_num)
            .ok_or_else(|| overflow("computing q^2"))?;
        let q3 = q2
            .checked_mul(q_num)
            .ok_or_else(|| overflow("computing q^3"))?;
        let shift = q3
            .checked_mul(128)
            .and_then(|value| value.checked_add(81))
            .ok_or_else(|| overflow("computing the shift S = 128q^3 + 81"))?;
        let bound = shift
            .checked_mul(3)
            .ok_or_else(|| overflow("computing the bound B = 3S"))?;
        i64::try_from(m)
            .ok()
            .and_then(|m| m.checked_mul(3))
            .and_then(|groups| groups.checked_mul(bound))
            .ok_or_else(|| overflow("computing the target total 3mB"))?;

        // Every payload has magnitude below q^3 and every tag below 64, so
        // each size lies in (B/4, B/2) and the checked B bounds the arithmetic.
        let item = |payload: i64, tag: i64| shift + 32 * payload + tag;
        let mut sizes = Vec::with_capacity(ITEMS_PER_TRIPLE * m);
        let mut flagged_w_items = Vec::with_capacity(q);
        for (triple, &(i, j, k)) in self.triples().iter().enumerate() {
            let is_first = |part: usize, vertex: usize| first[part][vertex] == Some(triple);
            let flag = |part, vertex| i64::from(is_first(part, vertex));
            let coord =
                |v: usize| i64::try_from(v).map_err(|_| overflow("converting a coordinate"));
            let (i_num, j_num, k_num) = (coord(i)?, coord(j)?, coord(k)?);
            let pair = i_num + q_num * j_num;
            if is_first(2, k) {
                flagged_w_items.push(ITEMS_PER_TRIPLE * triple + W_SLOT);
            }
            sizes.extend([
                item(i_num, 19 + 8 * flag(0, i)),
                item(q_num * j_num, 17 + 8 * flag(1, j)),
                item(q2 * k_num, 21 - 16 * flag(2, k)),
                item(-pair - q2 * k_num, 4),
                item(-pair, -36),
                item(-pair, -52),
                item(pair, -25),
                item(pair, -9),
                item(0, 61),
            ]);
        }

        Ok(ReductionThreeDimensionalMatchingToThreePartition {
            target: ThreePartition::try_new(sizes, bound)
                .map_err(<Self as ReduceTo<ThreePartition>>::target_construction)?,
            num_source_triples: m,
            flagged_w_items,
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "threedimensionalmatching_to_threepartition",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, ThreePartition>(
                ThreeDimensionalMatching::new(2, vec![(0, 0, 0), (0, 0, 1), (1, 1, 1)]),
                SolutionPair {
                    source_config: serde_json::json!(vec![true, false, true]),
                    // The flagged W items of triples 0 and 1 end up in groups
                    // 1 and 7, with the H items of triples 0 and 2.
                    target_config: serde_json::json!(vec![
                        0, 0, 1, 1, 2, 0, 2, 1, 2, 3, 3, 7, 4, 3, 5, 4, 5, 5, 6, 6, 4, 7, 8, 6, 8,
                        7, 8,
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/threedimensionalmatching_threepartition.rs"]
mod tests;
