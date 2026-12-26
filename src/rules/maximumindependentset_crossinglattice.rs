//! Unit-weight crossing-lattice mapping of MaximumIndependentSet onto the
//! triangular lattice.
//!
//! Each source vertex becomes an odd copy path. Every pair `i < j` gets one
//! cell in row `i` and column `j`: a crossing gadget for a nonedge and a
//! crossing-with-conflict gadget for an edge. Paths pass between adjacent cells
//! through one bridge site and turn once on the diagonal. All weights are one.
//!
//! The compact cell geometry and both gadgets are taken from
//! wuxian3/triangular-mis (Apache-2.0). Coordinates below are axial `(q, r)`,
//! with the six lattice neighbours `(±1, 0)`, `(0, ±1)`, `±(1, -1)`.

use crate::models::graph::MaximumIndependentSet;
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::rules::{ExtractionError, ReductionError};
use crate::topology::{Graph, SimpleGraph, TriangularSubgraph};
use crate::types::{Max, One};

type Axial = (i64, i64);
type Target = MaximumIndependentSet<TriangularSubgraph, One>;

/// Distance between neighbouring cell centres.
const PITCH: i64 = 14;

/// A crossing cell. The core realizes two crossing three-vertex channels
/// `p1 - a - p3` (vertical) and `p2 - b - p4` (horizontal), with an extra
/// `p1 - p4` conflict when `pin_conflict` holds, up to `offset` extra sites.
struct Gadget {
    /// Core sites relative to the cell centre: `p1, p2, p3, p4`, then the interior.
    core: &'static [Axial],
    /// For each pin, the arm sites after the pin, ending at the cell's port.
    arms: [&'static [Axial]; 4],
    offset: usize,
    pin_conflict: bool,
}

const CROSSING: Gadget = Gadget {
    core: &[
        (0, 2),
        (-4, 0),
        (0, -3),
        (4, -4),
        (-3, 0),
        (-3, 2),
        (-3, 1),
        (-2, 0),
        (-2, 2),
        (-1, 0),
        (-1, -1),
        (-1, 2),
        (-1, 1),
        (0, -1),
        (1, -2),
        (0, 1),
        (1, 0),
        (1, -1),
        (2, -2),
        (1, 1),
        (2, 0),
        (3, -2),
        (3, -1),
        (0, -2),
        (3, -3),
    ],
    arms: [
        &[(0, 3), (0, 4), (0, 5), (0, 6)],
        &[(-5, 0), (-6, 0)],
        &[(0, -4), (-1, -4), (-1, -5), (0, -6)],
        &[(5, -4), (5, -3), (5, -2), (5, -1), (5, 0), (6, 0)],
    ],
    offset: 7,
    pin_conflict: false,
};

const CROSSING_EDGE: Gadget = Gadget {
    core: &[
        (-1, 1),
        (-3, 0),
        (0, -1),
        (0, 0),
        (-2, -1),
        (-1, -1),
        (-3, 1),
        (-1, 0),
        (-2, 1),
    ],
    arms: [
        &[(-1, 2), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6)],
        &[(-4, 0), (-5, 1), (-6, 1), (-6, 0)],
        &[(1, -2), (1, -3), (0, -3), (0, -4), (0, -5), (0, -6)],
        &[(1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0)],
    ],
    offset: 1,
    pin_conflict: true,
};

/// The diagonal turn from the north port to the east port.
const TURN: [Axial; 11] = [
    (0, 6),
    (0, 5),
    (0, 4),
    (0, 3),
    (0, 2),
    (1, 1),
    (2, 0),
    (3, 0),
    (4, 0),
    (5, 0),
    (6, 0),
];

/// Part of a copy path whose two ends are the physical sites `ends`.
#[derive(Debug, Clone, Default)]
struct Segment {
    nodes: Vec<Node>,
    ends: (usize, usize),
}

/// A vertex of a logical copy path: a physical site, or the middle vertex of a
/// cell's vertical (0) or horizontal (1) channel.
#[derive(Debug, Clone, Copy)]
enum Node {
    Site(usize),
    Middle(usize, usize),
}

#[derive(Debug, Clone)]
struct Cell {
    /// Target index of the core's first site; pins occupy `base..base + 4`.
    base: usize,
    len: usize,
    offset: usize,
    pin_conflict: bool,
}

/// Sites in axial coordinates, the cells and the logical copy paths.
#[derive(Debug, Clone, Default)]
pub(crate) struct Layout {
    pub(crate) sites: Vec<Axial>,
    cells: Vec<Cell>,
    paths: Vec<Vec<Node>>,
}

impl Layout {
    fn add(&mut self, site: Axial) -> usize {
        self.sites.push(site);
        self.sites.len() - 1
    }

    fn cell(&mut self, gadget: &Gadget, center: Axial) -> [Segment; 2] {
        let shift = |(q, r): Axial| (q + center.0, r + center.1);
        let base = self.sites.len();
        for &site in gadget.core {
            self.add(shift(site));
        }
        let cell = self.cells.len();
        self.cells.push(Cell {
            base,
            len: gadget.core.len(),
            offset: gadget.offset,
            pin_conflict: gadget.pin_conflict,
        });
        let mut arms = [0, 1, 2, 3].map(|pin| vec![base + pin]);
        for (arm, sites) in arms.iter_mut().zip(gadget.arms) {
            arm.extend(sites.iter().map(|&site| self.add(shift(site))));
        }
        let [north, west, south, east] = arms;
        let channel = |outer: Vec<usize>, middle, inner: Vec<usize>| {
            let ends = (outer[outer.len() - 1], inner[inner.len() - 1]);
            let mut nodes: Vec<Node> = outer.into_iter().rev().map(Node::Site).collect();
            nodes.push(Node::Middle(cell, middle));
            nodes.extend(inner.into_iter().map(Node::Site));
            Segment { nodes, ends }
        };
        [channel(north, 0, south), channel(west, 1, east)]
    }

    /// Join two path segments through the site midway between their ends.
    fn bridge(&mut self, path: &mut Segment, segment: Segment) {
        let ((q0, r0), (q1, r1)) = (self.sites[path.ends.1], self.sites[segment.ends.0]);
        let middle = self.add(((q0 + q1) / 2, (r0 + r1) / 2));
        path.nodes.push(Node::Site(middle));
        path.nodes.extend(segment.nodes);
        path.ends.1 = segment.ends.1;
    }

    /// The source optimum plus this offset is the target optimum.
    pub(crate) fn offset(&self) -> usize {
        let paths: usize = self.paths.iter().map(|path| path.len() / 2).sum();
        paths + self.cells.iter().map(|cell| cell.offset).sum::<usize>()
    }

    /// Positions in the `(row, col)` convention of [`TriangularSubgraph`],
    /// shifted to start at zero.
    fn positions(&self) -> Vec<(i64, i64)> {
        let r_min = self.sites.iter().map(|site| site.1).min().unwrap_or(0);
        let offset: Vec<(i64, i64)> = self
            .sites
            .iter()
            .map(|&(q, r)| (q + (r - r_min + 1).div_euclid(2), r - r_min))
            .collect();
        let row_min = offset.iter().map(|site| site.0).min().unwrap_or(0);
        offset
            .into_iter()
            .map(|(row, col)| (row - row_min, col))
            .collect()
    }
}

/// Build the crossing grid for `n` vertices; `edge(i, j)` tells whether `i < j`
/// are adjacent. The caller guarantees `14 n + 14` fits `i64`.
pub(crate) fn layout(n: usize, edge: impl Fn(usize, usize) -> bool) -> Layout {
    let mut layout = Layout::default();
    let mut vertical = vec![Segment::default(); n * n];
    let mut horizontal = vec![Segment::default(); n * n];
    let centers: Vec<i64> = std::iter::successors(Some(0), |c| Some(c + PITCH))
        .take(n)
        .collect();
    let coordinate = |index: usize| centers[index];
    for i in 0..n {
        for j in i + 1..n {
            let gadget = if edge(i, j) {
                &CROSSING_EDGE
            } else {
                &CROSSING
            };
            let [down, across] = layout.cell(gadget, (coordinate(j), -coordinate(i)));
            vertical[i * n + j] = down;
            horizontal[i * n + j] = across;
        }
    }
    for i in 0..n {
        let mut segments: Vec<Segment> = (0..i)
            .map(|k| std::mem::take(&mut vertical[k * n + i]))
            .collect();
        if 0 < i && i + 1 < n {
            let center = (coordinate(i), -coordinate(i));
            let sites: Vec<usize> = TURN
                .iter()
                .map(|&(q, r)| layout.add((q + center.0, r + center.1)))
                .collect();
            segments.push(Segment {
                ends: (sites[0], sites[sites.len() - 1]),
                nodes: sites.into_iter().map(Node::Site).collect(),
            });
        }
        segments.extend((i + 1..n).map(|k| std::mem::take(&mut horizontal[i * n + k])));
        let mut segments = segments.into_iter();
        let mut path = segments.next().unwrap_or_else(|| {
            let site = layout.add((0, 0));
            Segment {
                nodes: vec![Node::Site(site)],
                ends: (site, site),
            }
        });
        for segment in segments {
            layout.bridge(&mut path, segment);
        }
        layout.paths.push(path.nodes);
    }
    layout
}

/// Logical states of a cell: bits `p1, p2, p3, p4, a, b`.
fn logical_independent(state: u8, pin_conflict: bool) -> bool {
    let bit = |k: u8| state >> k & 1 == 1;
    let conflict = |a, b| bit(a) && bit(b);
    !(conflict(0, 4)
        || conflict(4, 2)
        || conflict(1, 5)
        || conflict(5, 3)
        || (pin_conflict && conflict(0, 3)))
}

impl Layout {
    /// Replace every core by a logical state of the same size less its offset
    /// using only occupied pins, then read each copy path: `k + 1` selected
    /// vertices of a `2k + 1` path select its source vertex, `k` do not.
    fn decode(&self, selected: &[bool]) -> Result<Vec<bool>, ExtractionError> {
        let mut logical = selected.to_vec();
        let mut middles = Vec::with_capacity(self.cells.len());
        for cell in &self.cells {
            let core = &selected[cell.base..cell.base + cell.len];
            let pins = (0..4).fold(0u8, |mask, pin| mask | u8::from(core[pin]) << pin);
            let needed = core
                .iter()
                .filter(|&&site| site)
                .count()
                .checked_sub(cell.offset)
                .and_then(|needed| u32::try_from(needed).ok());
            let state = (0u8..64)
                .filter(|&state| {
                    logical_independent(state, cell.pin_conflict)
                        && state & 0b1111 & !pins == 0
                        && Some(state.count_ones()) == needed
                })
                .min_by_key(|&state| ((state & 0b1111).count_ones(), state))
                .ok_or_else(|| {
                    ExtractionError::invalid(
                        "a crossing cell holds fewer sites than any maximum independent set",
                    )
                })?;
            for pin in 0..4 {
                logical[cell.base + pin] = state >> pin & 1 == 1;
            }
            middles.push([state >> 4 & 1 == 1, state >> 5 & 1 == 1]);
        }
        self.paths
            .iter()
            .map(|path| {
                let count = path
                    .iter()
                    .filter(|&&node| match node {
                        Node::Site(site) => logical[site],
                        Node::Middle(cell, channel) => middles[cell][channel],
                    })
                    .count();
                match count.checked_sub(path.len() / 2) {
                    Some(0) => Ok(false),
                    Some(1) => Ok(true),
                    _ => Err(ExtractionError::invalid(
                        "a copy path holds fewer sites than any maximum independent set",
                    )),
                }
            })
            .collect()
    }
}

/// Result of the crossing-lattice reduction to unit-weight triangular MIS.
#[derive(Debug, Clone)]
pub struct ReductionISSimpleToTriangularOne {
    target: Target,
    layout: Layout,
    offset: i64,
}

impl ReductionResult for ReductionISSimpleToTriangularOne {
    type Source = MaximumIndependentSet<SimpleGraph, One>;
    type Target = MaximumIndependentSet<TriangularSubgraph, One>;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// Decodes a maximum independent set of the lattice graph; a feasible
    /// selection that is not maximum may be rejected.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_solution(self.target_problem(), target_solution)?;
        self.layout.decode(target_solution)
    }
}

#[crate::aggregate_reduction]
impl crate::rules::AggregateReductionResult for ReductionISSimpleToTriangularOne {
    type Source = MaximumIndependentSet<SimpleGraph, One>;
    type Target = MaximumIndependentSet<TriangularSubgraph, One>;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The lattice optimum exceeds the source optimum by the layout offset.
    fn extract_value(&self, target_value: Max<i64>) -> Max<i64> {
        Max(target_value.0.map(|value| value - self.offset))
    }
}

// With X nonedge cells, E edge cells and n >= 2: crossing cells have 41 sites
// and 57 edges, edge cells 31 and 35, the n - 2 turns 11 and 10, and the
// 2(X + E) - 2 bridges one site and two edges each. Hence exactly
// 43X + 33E + 11n - 24 sites and 61X + 39E + 10n - 24 edges, with
// X + E = n(n - 1)/2 and E = num_edges. Dropping -24 also covers n <= 1.
#[reduction(
    transform = upper_bound {
        num_vertices = "43 * num_vertices * (num_vertices - 1) / 2 - 10 * num_edges + 11 * num_vertices",
        num_edges = "61 * num_vertices * (num_vertices - 1) / 2 - 22 * num_edges + 10 * num_vertices",
    }
)]
impl ReduceTo<MaximumIndependentSet<TriangularSubgraph, One>>
    for MaximumIndependentSet<SimpleGraph, One>
{
    type Result = ReductionISSimpleToTriangularOne;

    fn reduce_to(&self) -> Result<Self::Result, ReductionError> {
        let n = self.graph().num_vertices();
        i64::try_from(n)
            .ok()
            .and_then(|n| n.checked_mul(PITCH)?.checked_add(PITCH))
            .ok_or_else(|| {
                ReductionError::integer_overflow::<Self, Target>("crossing-grid coordinates")
            })?;
        let layout = layout(n, |i, j| self.graph().has_edge(i, j));
        let target = MaximumIndependentSet::new(
            TriangularSubgraph::new(layout.positions()),
            vec![One; layout.sites.len()],
        );
        let offset =
            <Self as ReduceTo<Target>>::exact_i64(layout.offset(), "crossing-grid offset")?;
        Ok(ReductionISSimpleToTriangularOne {
            target,
            layout,
            offset,
        })
    }
}

#[cfg(test)]
#[path = "../unit_tests/rules/maximumindependentset_crossinglattice.rs"]
mod tests;
