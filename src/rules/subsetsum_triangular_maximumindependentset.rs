//! Reduction from Subset Sum to unit-weight MaximumIndependentSet on a triangular
//! subgraph.
//!
//! The construction follows the King's adder layout of
//! `subsetsum_kings_maximumindependentset` with triangular gadgets: a full adder whose
//! carry copy is complemented, an even parity gadget, a 26-site crossing and a
//! six-cycle tap. For three or more items one cell per item bit holds these pieces
//! and its wires; every site receives exactly two points and every lattice edge lies
//! inside a piece, so twice an independent set is at most the sum `2K` of the local
//! bounds and size `K` forces every piece into a legal state. A parity path through
//! all parity gadgets ends in a terminal fixed by the parity of the other bounds.
//!
//! One or two items use two even cycles whose phases select the items; two-site bumps
//! make the phases compatible exactly when `a0 x0 = t - a1 x1` modulo `2^(B+1)`.
//!
//! Sites are built in axial coordinates and stored as `(row, col)` with
//! `col = y` and `row = x + ceil(y / 2)`, which preserves adjacency.
//!
//! The construction and its proof are given in the paper entry for this rule.

use crate::models::graph::MaximumIndependentSet;
use crate::models::misc::SubsetSum;
use crate::reduction;
use crate::rules::ReductionError;
use crate::rules::adder_layout::{Gadget, Lattice, Layout, Site, readout_indices};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::TriangularSubgraph;
use crate::types::One;
use num_bigint::BigUint;

type Target = MaximumIndependentSet<TriangularSubgraph, One>;

/// Full adder: `E = 1 - F` and `A + B + (1 - C) = (1 - D) + 2F`.
const FULL_ADDER: Gadget = Gadget {
    art: "..C......\n.oooo....\nAoo.oo...\n.o...ooo.\n.oooo..oE\n.oo.ooo..\nBoo...o..\n..o...o..\n.o....ooF\n.D.......",
    bound: 29,
};
/// Parity gadget: `A + B + C + D` is even.
const PARITY: Gadget = Gadget {
    art: "........\n...ooooB\nAoo..oo.\n.....o..\n.....o..\n....oo..\n..ooooo.\n.C....D.",
    bound: 16,
};
/// Crossing: `A = B` and `C = 1 - D`.
const CROSSING: Gadget = Gadget {
    art: ".......C.\n...oooo..\n..o.ooo..\nAooo.oooB\n..ooo.o..\n..oooo...\n.D.......",
    bound: 19,
};
/// Tap: `A = B` and `C = D = 1 - A`.
const TAP: Gadget = Gadget {
    art: ".AC\no.B\noD.",
    bound: 4,
};

/// The adder array for `n >= 3` items of `bits` bits, with the site `r_i` of every
/// item; item `i` is selected when `r_i` is occupied.
pub(crate) fn adder_layout(sizes: &[BigUint], target: &BigUint, bits: i64) -> (Layout, Vec<Site>) {
    let mut m = Layout::new(Lattice::Triangular);
    let n = sizes.len();
    let right = 25 * (bits - 1);
    let mut readout = Vec::with_capacity(n);
    let mut last = (0, 0);
    for (i, (row, size)) in (0i64..).zip(sizes).enumerate() {
        let (x0, y) = (-19 * row, 38 * row);
        last = (x0, y);
        readout.push((x0 - 8, y - 6));
        for j in 0..bits {
            let x = x0 + 25 * j;
            let at = |u: i64, v: i64| (x + u, y + v);
            let bit = j.unsigned_abs();
            m.piece(&FULL_ADDER, x, y);
            m.piece(&PARITY, x - 10, y - 16);
            // The sum wire crosses the parity path and the selection strand.
            m.piece(&CROSSING, x + 7, y - 17);
            m.piece(&CROSSING, x + 1, y - 9);
            m.path(&[at(8, -11), at(8, -9)]);
            m.path(&[at(2, -3), at(2, 0)]);
            m.path(&[at(-3, -15), at(1, -15), at(1, -14), at(7, -14)]);
            if i == 0 {
                m.force(at(14, -17), false);
            }
            if i + 1 == n {
                m.force(at(1, 9), !target.bit(bit));
            } else {
                m.piece(&CROSSING, x - 6, y + 11);
                m.path(&[at(1, 9), at(1, 11)]);
                m.path(&[at(-5, 17), at(-5, 21)]);
            }
            if j == 0 {
                m.force(at(0, 6), false);
                m.force(at(-9, -9), false);
            } else {
                // Carry copy across the selection strand, and the carry with the
                // link of the parity path from the previous cell.
                m.piece(&CROSSING, x - 16, y - 9);
                m.path(&[at(-17, 4), at(-16, 4), at(-15, 3), at(-15, -3)]);
                m.path(&[
                    at(-17, 8),
                    at(-13, 8),
                    at(-10, 5),
                    at(-7, 5),
                    at(-7, 6),
                    at(0, 6),
                ]);
            }
            if j + 1 == bits {
                m.force(at(8, 4), true);
                m.force(at(8, 8), false);
            }
            if size.bit(bit) {
                m.piece(&TAP, x - 5, y - 6);
                m.path(&[at(-8, -6), at(-7, -7), at(-4, -7), at(-4, -6)]);
                m.path(&[at(-3, -5), at(-2, -5), at(0, -7), at(1, -7), at(1, -6)]);
                m.path(&[at(-3, -6), at(-2, -7), at(-2, -9), at(-4, -9)]);
                m.path(&[at(-4, -4), at(-4, 2), at(0, 2)]);
            } else {
                m.path(&[
                    at(-8, -6),
                    at(-6, -6),
                    at(-5, -7),
                    at(-3, -7),
                    at(-3, -6),
                    at(1, -6),
                ]);
                m.force(at(-4, -9), false);
                m.force(at(0, 2), false);
            }
        }
        // Close the selection loop through the return strand.
        let at = |u: i64, v: i64| (x0 + u, y + v);
        let d = 10 - bits % 2;
        m.path(&[at(-8, -6), at(-18, 4), at(-18, 14)]);
        m.path(&[
            at(right + 9, -6),
            at(right + 14, -6),
            at(right + 14, 14 - d),
            at(right + 14 - d, 14),
        ]);
        let mut previous = -18;
        if i + 1 < n {
            for j in 0..bits {
                m.path(&[at(previous, 14), at(25 * j - 6, 14)]);
                previous = 25 * j + 2;
            }
            // Turn the parity path to the next row, alternately right and left.
            if i % 2 == 0 {
                m.path(&[
                    at(right + 15, -14),
                    at(right + 21, -14),
                    at(right + 21, 5),
                    at(right + 2, 24),
                    at(right - 4, 24),
                ]);
            } else {
                m.path(&[
                    at(-10, -14),
                    at(-16, -14),
                    at(-35, 5),
                    at(-35, 24),
                    at(-29, 24),
                ]);
            }
        }
        m.path(&[at(previous, 14), at(right + 14 - d, 14)]);
    }
    m.force((-10, -14), false);
    let end = if n % 2 == 1 { right + 15 } else { -10 };
    let parity = m.bound % 2 == 1;
    m.force((last.0 + end, last.1 - 14), parity);
    debug_assert!(m.is_double_cover());
    (m, readout)
}

/// Two even cycles comparing `a0 x0` with `t - a1 x1` modulo `2^(bits + 1)`, with the
/// site `r_i` of each item; item `i` is selected when `r_i` is occupied.
fn comparator(sizes: &[BigUint], target: &BigUint, bits: i64) -> (Vec<Site>, usize, Vec<Site>) {
    let slots = 2 * (bits + 1);
    let width = 8 * slots + 4;
    let modulus = BigUint::from(1u8) << (bits + 1);
    let zero = BigUint::default();
    let second = sizes.get(1).unwrap_or(&zero);
    let upper_words = [zero.clone(), sizes[0].clone()];
    let lower_words = [target.clone(), (target + &modulus - second) % &modulus];
    // Each slot holds a bump of each cycle toward the other; the offsets choose which
    // pair of phases the bumps exclude.
    let (mut top, mut bottom) = (Vec::new(), Vec::new());
    for j in 0..=bits {
        let bit = j.unsigned_abs();
        let bad: Vec<(i64, i64)> = (0..2)
            .flat_map(|x| (0..2).map(move |y| (x, y)))
            .filter(|&(x, y)| upper_words[x].bit(bit) != lower_words[y].bit(bit))
            .map(|(x, y)| (i64::from(x == 1), i64::from(y == 1)))
            .collect();
        for slot in 2 * j..2 * j + 2 {
            let (u, v) = match bad.len() {
                0 => (4, 1),
                4 => (4, 4),
                _ => {
                    let (x, y) = bad[usize::from(slot % 2 == 1)];
                    let u = 4 + (y ^ 1 ^ (slot % 2));
                    (u, if x == y { u - 2 } else { u + 1 })
                }
            };
            top.push(8 * slot + 2 + u);
            bottom.push(8 * slot + 2 + v - 1);
        }
    }
    let strand = |ends: &[i64]| {
        let mut line = Vec::new();
        let mut x = 0;
        for &end in ends {
            line.extend((x..=end).map(|z| (z, 0)));
            line.extend([(end, 1), (end + 1, 1)]);
            x = end + 2;
        }
        line.extend((x..=width).map(|z| (z, 0)));
        line.push((width + 1, -1));
        line.extend((1..=width + 1).rev().map(|z| (z, -2)));
        line.push((0, -1));
        line
    };
    let mut sites = strand(&top);
    sites.extend(strand(&bottom).into_iter().map(|(x, y)| (x + y, 3 - y)));
    let readout = [(1, 0), (1, 3)][..sizes.len()].to_vec();
    // Each cycle has 2 * width + slots + 4 sites, so the threshold is half of all sites.
    let threshold = sites.len() / 2;
    (sites, threshold, readout)
}

/// The `(row, col)` position of an axial site.
fn position((x, y): Site) -> (i64, i64) {
    (x + (y + 1).div_euclid(2), y)
}

/// Result of reducing SubsetSum to unit-weight MIS on a triangular subgraph.
#[derive(Debug, Clone)]
pub struct ReductionSubsetSumToTriangularMIS {
    target: Target,
    /// Independent sets of this size certify a solution, and no larger ones exist.
    threshold: i64,
    /// Per item, the vertex whose occupation selects the item.
    readout: Vec<usize>,
}

impl ReductionResult for ReductionSubsetSumToTriangularMIS {
    type Source = SubsetSum;
    type Target = Target;

    fn target_problem(&self) -> &Target {
        &self.target
    }

    fn extract_solution(
        &self,
        target_solution: &<Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<SubsetSum as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| crate::rules::AggregateReductionResult::extract_value(self, value).0,
            "target independent set is smaller than the threshold",
        )?;
        Ok(self
            .readout
            .iter()
            .map(|&vertex| target_solution[vertex])
            .collect())
    }
}

#[crate::aggregate_reduction]
impl crate::rules::AggregateReductionResult for ReductionSubsetSumToTriangularMIS {
    type Source = SubsetSum;
    type Target = Target;

    fn target_problem(&self) -> &Target {
        &self.target
    }

    fn extract_value(&self, value: crate::types::Max<i64>) -> crate::types::Or {
        crate::types::Or(value.0.is_some_and(|size| size >= self.threshold))
    }
}

// For n >= 3 the target has exactly 222nB - 22B + 41n + 20w + r - 51 - h + e sites,
// with w <= nB set item bits, r = n (B mod 2) <= n, h >= 0 and e <= 1; for n <= 2 it
// has 68B + 92. A triangular site has at most three neighbors that follow it in
// row-major order.
#[reduction(transform = upper_bound {
    num_vertices = "242 * num_elements * max_numeric_magnitude_bits + 42 * num_elements + 68 * max_numeric_magnitude_bits + 92",
    num_edges = "726 * num_elements * max_numeric_magnitude_bits + 126 * num_elements + 204 * max_numeric_magnitude_bits + 276",
})]
impl ReduceTo<MaximumIndependentSet<TriangularSubgraph, One>> for SubsetSum {
    type Result = ReductionSubsetSumToTriangularMIS;

    fn reduce_to(&self) -> Result<Self::Result, ReductionError> {
        let (sizes, target) = (self.sizes(), self.target());
        let overflow = || {
            ReductionError::integer_overflow::<Self, Target>(
                "placing the adder array on the lattice",
            )
        };
        let bits = i64::try_from(self.max_numeric_magnitude_bits()).map_err(|_| overflow())?;
        let rows = i64::try_from(sizes.len()).map_err(|_| overflow())?;
        // Every coordinate, before and after conversion to (row, col), lies within this
        // extent of the origin.
        rows.checked_mul(76)
            .zip(bits.checked_mul(25))
            .and_then(|(height, width)| height.checked_add(width)?.checked_add(128))
            .ok_or_else(overflow)?;
        let (sites, threshold, readout) = match sizes.len() {
            0 => (
                Vec::new(),
                usize::from(*target != BigUint::default()),
                Vec::new(),
            ),
            1 | 2 => comparator(sizes, target, bits),
            _ => {
                let (layout, readout) = adder_layout(sizes, target, bits);
                (layout.sites(), layout.bound / 2, readout)
            }
        };
        // Every readout site is an undeleted wire or cycle site of the target.
        let readout = readout_indices(&sites, &readout).ok_or_else(|| {
            ReductionError::invalid_target::<Self, Target>(
                "a readout site is missing from the layout",
            )
        })?;
        // Shift to nonnegative positions; an even column shift preserves adjacency.
        let positions: Vec<(i64, i64)> = sites.into_iter().map(position).collect();
        let row_min = positions.iter().map(|p| p.0).min().unwrap_or(0);
        let col_min = positions.iter().map(|p| p.1).min().unwrap_or(0);
        let col_shift = col_min - col_min.rem_euclid(2);
        let positions: Vec<(i64, i64)> = positions
            .into_iter()
            .map(|(row, col)| (row - row_min, col - col_shift))
            .collect();
        Ok(ReductionSubsetSumToTriangularMIS {
            target: MaximumIndependentSet::new(
                TriangularSubgraph::new(positions.clone()),
                vec![One; positions.len()],
            ),
            threshold: <Self as ReduceTo<Target>>::exact_i64(
                threshold,
                "representing the independent-set threshold",
            )?,
            readout,
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    vec![crate::example_db::specs::RuleExampleSpec {
        id: "subsetsum_to_triangular_maximumindependentset",
        build: || {
            let source = SubsetSum::new(vec![1u32, 2], 2u32);
            let reduction =
                ReduceTo::<Target>::reduce_to(&source).expect("reduction should succeed");
            let target_config = crate::solvers::ILPSolver::new()
                .solve(ReductionResult::target_problem(&reduction))
                .expect("the example is a YES instance");
            let source_config = reduction
                .extract_solution(&target_config)
                .expect("an optimal independent set certifies the example");
            crate::example_db::specs::rule_example_with_witness::<_, Target>(
                source,
                crate::export::SolutionPair {
                    source_config: serde_json::json!(source_config),
                    target_config: serde_json::json!(target_config),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/subsetsum_triangular_maximumindependentset.rs"]
mod tests;
