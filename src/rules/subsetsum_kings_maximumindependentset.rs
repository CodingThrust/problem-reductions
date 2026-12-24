//! Reduction from Subset Sum to unit-weight MaximumIndependentSet on a King's subgraph.
//!
//! For three or more items the target lays out a ripple-carry adder array directly on
//! the grid, one cell per item bit. A cell holds a full adder, a parity gadget, up to
//! four crossings, a selection tap and wire paths. Every site receives exactly two
//! points from these pieces (two for a site inside one piece, one from each of the
//! two pieces sharing a pin), and every King's edge lies inside a piece. Hence twice
//! an independent set is at most the sum `2K` of the pieces' local bounds, and size
//! `K` forces every piece into a legal state. Those states are exactly the adder
//! computations whose rows add the selected sizes and whose last row reads the
//! target. A parity path through all parity gadgets ends in a terminal whose value is
//! fixed by the parity of the other bounds; it absorbs the parity defect that a full
//! adder with single-site interfaces cannot balance.
//!
//! One or two items use two even cycles whose phases select the items; protruding
//! sites make the phases compatible exactly when `a0 x0 = t - a1 x1` modulo
//! `2^(B+1)`.
//!
//! The construction and its proof are given in the paper entry for this rule.

use crate::models::graph::MaximumIndependentSet;
use crate::models::misc::SubsetSum;
use crate::reduction;
use crate::rules::ReductionError;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::KingsSubgraph;
use crate::types::One;
use num_bigint::BigUint;
use std::collections::{BTreeMap, BTreeSet, HashSet};

type Site = (i64, i64);
type Target = MaximumIndependentSet<KingsSubgraph, One>;

/// A gadget as rows of characters: `o` is a site with two points, a letter a pin
/// with one point, `.` no site. `bound` is the largest score of an independent set.
struct Gadget {
    art: &'static str,
    bound: usize,
}

/// Full adder: `E = F` and `A + B + (1 - C) = (1 - D) + 2E`.
const FULL_ADDER: Gadget = Gadget {
    art: ".......C.\nAooo...o.\n....ooo..\n....o.o..\n..ooo.oo.\nBo...oo.E\n.ooo..oo.\n.o..oo..F\n..D......",
    bound: 24,
};
/// Parity gadget: `A + B + C + D` is odd.
const PARITY: Gadget = Gadget {
    art: "........\n.o...o..\nA.ooo.oB\n..o.o.o.\n.o.oo.o.\n..oooo..\n..C..D..",
    bound: 15,
};
/// Crossing: `A = B` and `C = 1 - D`.
const CROSSING: Gadget = Gadget {
    art: "..C..\nAoooB\n.ooo.\n..D..",
    bound: 5,
};
/// Tap: `A = B` and `C = D = 1 - A`.
const TAP: Gadget = Gadget {
    art: ".C.\nA.B\n.D.",
    bound: 2,
};

fn adjacent(p: Site, q: Site) -> bool {
    p != q && (p.0 - q.0).abs() <= 1 && (p.1 - q.1).abs() <= 1
}

/// Pieces placed on the grid, with the points each site receives.
#[derive(Default)]
pub(crate) struct Layout {
    points: BTreeMap<Site, u8>,
    /// King's edges inside some piece.
    links: HashSet<(Site, Site)>,
    deleted: BTreeSet<Site>,
    /// Sum of the bounds of all pieces.
    bound: usize,
}

impl Layout {
    fn link(&mut self, p: Site, q: Site) {
        self.links.insert((p.min(q), p.max(q)));
    }

    fn piece(&mut self, gadget: &Gadget, x: i64, y: i64) {
        let mut sites = Vec::new();
        for (dy, row) in (0..).zip(gadget.art.lines()) {
            for (dx, cell) in (0..).zip(row.chars()) {
                let points = match cell {
                    '.' => continue,
                    'o' => 2,
                    _ => 1,
                };
                let site = (x + dx, y + dy);
                *self.points.entry(site).or_default() += points;
                sites.push(site);
            }
        }
        for (k, &p) in sites.iter().enumerate() {
            for &q in &sites[..k] {
                if adjacent(p, q) {
                    self.link(p, q);
                }
            }
        }
        self.bound += gadget.bound;
    }

    /// A path of wire edges through straight or diagonal segments between corners.
    fn path(&mut self, corners: &[Site]) {
        for pair in corners.windows(2) {
            let (mut p, end) = (pair[0], pair[1]);
            let step = ((end.0 - p.0).signum(), (end.1 - p.1).signum());
            while p != end {
                let q = (p.0 + step.0, p.1 + step.1);
                *self.points.entry(p).or_default() += 1;
                *self.points.entry(q).or_default() += 1;
                self.link(p, q);
                self.bound += 1;
                p = q;
            }
        }
    }

    /// A terminal fixing the occupation of a pin; a zero terminal deletes the site.
    fn force(&mut self, site: Site, occupied: bool) {
        *self.points.entry(site).or_default() += 1;
        if occupied {
            self.bound += 1;
        } else {
            self.deleted.insert(site);
        }
    }

    /// Whether every site has two points and every King's edge lies in a piece.
    pub(crate) fn is_double_cover(&self) -> bool {
        self.points.values().all(|&points| points == 2)
            && self.points.keys().all(|&(x, y)| {
                [(1, -1), (1, 0), (1, 1), (0, 1)].iter().all(|&(dx, dy)| {
                    let q = (x + dx, y + dy);
                    !self.points.contains_key(&q)
                        || self.links.contains(&((x, y).min(q), (x, y).max(q)))
                })
            })
    }

    fn sites(&self) -> Vec<Site> {
        self.points
            .keys()
            .filter(|site| !self.deleted.contains(site))
            .copied()
            .collect()
    }
}

/// The adder array for `n >= 3` items of `bits` bits, with the site `r_i` of every
/// item; item `i` is selected when `r_i` is unoccupied.
pub(crate) fn adder_layout(sizes: &[BigUint], target: &BigUint, bits: i64) -> (Layout, Vec<Site>) {
    let mut m = Layout::default();
    let n = sizes.len();
    let mut last = 0;
    let right = 20 * (bits - 1);
    let mut readout = Vec::with_capacity(n);
    for (i, (row, size)) in (0i64..).zip(sizes).enumerate() {
        let y = 28 * row;
        last = y - 10;
        readout.push((-10, y - 3));
        for (j, x) in (0..bits).map(|j| (j, 20 * j)) {
            let bit = j.unsigned_abs();
            m.piece(&FULL_ADDER, x, y);
            m.piece(&PARITY, x - 10, y - 12);
            // The sum wire crosses the parity path and the selection strand.
            m.piece(&CROSSING, x + 5, y - 11);
            m.piece(&CROSSING, x + 5, y - 4);
            m.path(&[(x + 7, y - 8), (x + 7, y - 4)]);
            m.path(&[(x + 7, y - 1), (x + 7, y)]);
            if i == 0 {
                m.force((x + 7, y - 11), false);
            }
            if i + 1 == n {
                m.force((x + 2, y + 8), !target.bit(bit));
            } else {
                m.piece(&CROSSING, x + 1, y + 10);
                m.path(&[(x + 2, y + 8), (x + 2, y + 9), (x + 3, y + 10)]);
                m.path(&[(x + 3, y + 13), (x + 7, y + 17)]);
            }
            if j == 0 {
                m.force((x, y + 5), false);
                m.force((x - 8, y - 6), false);
                m.path(&[(x - 10, y - 3), (x - 5, y - 3)]);
            } else {
                // Carry, carry copy across the selection strand, and the links of
                // the selection strand and the parity path from the previous cell.
                m.path(&[(x - 12, y + 7), (x - 9, y + 7), (x - 7, y + 5), (x, y + 5)]);
                m.piece(&CROSSING, x - 10, y - 4);
                m.path(&[
                    (x - 12, y + 5),
                    (x - 11, y + 5),
                    (x - 8, y + 2),
                    (x - 8, y - 1),
                ]);
                m.path(&[(x - 8, y - 4), (x - 8, y - 6)]);
                m.path(&[(x - 11, y - 3), (x - 10, y - 3)]);
                m.path(&[(x - 6, y - 3), (x - 5, y - 3)]);
                m.path(&[(x - 11, y - 10), (x - 10, y - 10)]);
            }
            if j + 1 == bits {
                m.force((x + 8, y + 5), false);
                m.force((x + 8, y + 7), false);
            }
            if size.bit(bit) {
                m.piece(&TAP, x - 5, y - 4);
                m.path(&[(x - 5, y - 6), (x - 4, y - 5), (x - 4, y - 4)]);
                m.path(&[(x - 4, y - 2), (x - 4, y - 1), (x - 2, y + 1), (x, y + 1)]);
            } else {
                m.path(&[(x - 5, y - 3), (x - 3, y - 3)]);
                m.force((x - 5, y - 6), false);
                m.force((x, y + 1), false);
            }
            m.path(&[(x - 3, y - 3), (x + 5, y - 3)]);
            m.path(&[(x - 3, y - 10), (x + 5, y - 10)]);
        }
        // Close the selection loop through the return strand.
        let z = y + 11;
        m.path(&[
            (-10, y - 3),
            (-11, y - 3),
            (-12, y - 2),
            (-12, z - 1),
            (-11, z),
        ]);
        m.path(&[
            (right + 9, y - 3),
            (right + 11, y - 3),
            (right + 12, y - 2),
            (right + 12, z - 1),
            (right + 11, z),
        ]);
        if i + 1 == n {
            m.path(&[(-11, z), (right + 11, z)]);
        } else {
            let mut previous = -11;
            for x in (0..bits).map(|j| 20 * j) {
                m.path(&[(previous, z), (x + 1, z)]);
                previous = x + 5;
            }
            m.path(&[(previous, z), (right + 11, z)]);
            // Turn the parity path to the next row, alternately right and left.
            let (from, turn, side) = if i % 2 == 0 {
                (right + 9, right + 16, 1)
            } else {
                (-10, -16, -1)
            };
            m.path(&[
                (from, y - 10),
                (turn - side, y - 10),
                (turn, y - 9),
                (turn, y + 17),
                (turn - side, y + 18),
                (from, y + 18),
            ]);
        }
    }
    m.force((-10, -10), false);
    let end = if n % 2 == 1 {
        (right + 9, last)
    } else {
        (-10, last)
    };
    let parity = m.bound % 2 == 1;
    m.force(end, parity);
    debug_assert!(m.is_double_cover());
    (m, readout)
}

/// Two even cycles comparing `a0 x0` with `t - a1 x1` modulo `2^(bits + 1)`, with the
/// site `r_i` of each item; item `i` is selected when `r_i` is occupied.
fn comparator(sizes: &[BigUint], target: &BigUint, bits: i64) -> (Vec<Site>, usize, Vec<Site>) {
    let width = 6 * (bits + 1) + 1;
    let modulus = BigUint::from(1u8) << (bits + 1);
    let zero = BigUint::default();
    let second = sizes.get(1).unwrap_or(&zero);
    // Facing sites of even and odd columns test the words for phases 0 and 1.
    let words = [
        [zero.clone(), sizes[0].clone()],
        [target.clone(), (target + &modulus - second) % &modulus],
    ];
    let mut sites = Vec::new();
    for (cycle, word) in (0i64..).zip(&words) {
        let (y, side) = (3 * cycle, 1 - 2 * cycle);
        sites.extend([(0, y - side), (width + 1, y - side)]);
        for x in 1..=width {
            let (window, offset) = ((x - 2).div_euclid(6), (x - 2).rem_euclid(6));
            let parity = usize::from(x % 2 == 1);
            let protrudes = (0..=bits).contains(&window)
                && offset % 3 < 2
                && word[parity].bit(window.unsigned_abs()) == ((offset >= 3) != (cycle == 1));
            sites.extend([(x, y + side * i64::from(protrudes)), (x, y - 2 * side)]);
        }
    }
    let readout = (0i64..).zip(sizes).map(|(i, _)| (1, 3 * i)).collect();
    // Each cycle has 2 * width + 2 sites, so the threshold is half of all sites.
    let threshold = sites.len() / 2;
    (sites, threshold, readout)
}

/// Result of reducing SubsetSum to unit-weight MIS on a King's subgraph.
#[derive(Debug, Clone)]
pub struct ReductionSubsetSumToKingsMIS {
    target: Target,
    /// Independent sets of this size certify a solution, and no larger ones exist.
    threshold: i64,
    /// Per item, the vertex read and the occupation that selects the item.
    readout: Vec<(usize, bool)>,
}

impl ReductionResult for ReductionSubsetSumToKingsMIS {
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
            .map(|&(vertex, selects)| target_solution[vertex] == selects)
            .collect())
    }
}

#[crate::aggregate_reduction]
impl crate::rules::AggregateReductionResult for ReductionSubsetSumToKingsMIS {
    type Source = SubsetSum;
    type Target = Target;

    fn target_problem(&self) -> &Target {
        &self.target
    }

    fn extract_value(&self, value: crate::types::Max<i64>) -> crate::types::Or {
        crate::types::Or(value.0.is_some_and(|size| size >= self.threshold))
    }
}

// For n >= 3 the target has exactly 147nB - 10B + 4n + 8w + L - 1 - h + e sites, with
// w <= nB set item bits, h >= 0, e <= 1 and L <= 39n; for n <= 2 it has 24B + 32.
// A King's site has at most four neighbors that follow it in row-major order.
#[reduction(transform = upper_bound {
    num_vertices = "155 * num_elements * max_numeric_magnitude_bits + 43 * num_elements + 24 * max_numeric_magnitude_bits + 32",
    num_edges = "620 * num_elements * max_numeric_magnitude_bits + 172 * num_elements + 96 * max_numeric_magnitude_bits + 128",
})]
impl ReduceTo<MaximumIndependentSet<KingsSubgraph, One>> for SubsetSum {
    type Result = ReductionSubsetSumToKingsMIS;

    fn reduce_to(&self) -> Result<Self::Result, ReductionError> {
        let (sizes, target) = (self.sizes(), self.target());
        let overflow = || {
            ReductionError::integer_overflow::<Self, Target>("placing the adder array on the grid")
        };
        let bits = i64::try_from(self.max_numeric_magnitude_bits()).map_err(|_| overflow())?;
        let rows = i64::try_from(sizes.len()).map_err(|_| overflow())?;
        // Every coordinate lies within this extent of the origin.
        rows.checked_mul(28)
            .zip(bits.checked_mul(20))
            .and_then(|(height, width)| height.checked_add(width)?.checked_add(64))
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
        let index: BTreeMap<Site, usize> = sites
            .iter()
            .enumerate()
            .map(|(k, &site)| (site, k))
            .collect();
        let readout = readout
            .iter()
            .map(|site| {
                index
                    .get(site)
                    .map(|&vertex| (vertex, sizes.len() <= 2))
                    .ok_or_else(|| {
                        ReductionError::invalid_target::<Self, Target>(
                            "a readout site is missing from the layout",
                        )
                    })
            })
            .collect::<Result<_, _>>()?;
        Ok(ReductionSubsetSumToKingsMIS {
            target: MaximumIndependentSet::new(
                KingsSubgraph::new(sites.clone()),
                vec![One; sites.len()],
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
        id: "subsetsum_to_kings_maximumindependentset",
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
#[path = "../unit_tests/rules/subsetsum_kings_maximumindependentset.rs"]
mod tests;
