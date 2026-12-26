//! Pieces of the Subset Sum adder layouts on the King's and triangular lattices.
//!
//! A layout places gadgets and wire edges on a lattice. A site inside one piece
//! receives two points, and a pin shared by two pieces one point from each. When
//! every site has two points and every lattice edge lies inside a piece, twice the
//! size of an independent set is at most the sum of the pieces' bounds, with equality
//! exactly when every piece attains its bound.

use std::collections::{BTreeMap, BTreeSet, HashSet};

/// A lattice point. On the triangular lattice `(x, y)` are axial coordinates with
/// neighbors `(x +- 1, y)`, `(x, y +- 1)` and `+-(x + 1, y - 1)`.
pub(crate) type Site = (i64, i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lattice {
    Kings,
    Triangular,
}

impl Lattice {
    /// Neighbor offsets that, with their negatives, give every neighbor of a site.
    fn forward(self) -> &'static [Site] {
        match self {
            Lattice::Kings => &[(1, -1), (1, 0), (1, 1), (0, 1)],
            Lattice::Triangular => &[(1, -1), (1, 0), (0, 1)],
        }
    }

    pub(crate) fn adjacent(self, p: Site, q: Site) -> bool {
        let d = (q.0 - p.0, q.1 - p.1);
        self.forward()
            .iter()
            .any(|&(dx, dy)| d == (dx, dy) || d == (-dx, -dy))
    }
}

/// A gadget as rows of characters: `o` is a site with two points, a letter a pin
/// with one point, `.` no site. `bound` is the largest score of an independent set.
pub(crate) struct Gadget {
    pub(crate) art: &'static str,
    pub(crate) bound: usize,
}

/// Pieces placed on a lattice, with the points each site receives.
pub(crate) struct Layout {
    lattice: Lattice,
    points: BTreeMap<Site, u8>,
    /// Lattice edges inside some piece.
    links: HashSet<(Site, Site)>,
    deleted: BTreeSet<Site>,
    /// Sum of the bounds of all pieces.
    pub(crate) bound: usize,
}

impl Layout {
    pub(crate) fn new(lattice: Lattice) -> Self {
        Self {
            lattice,
            points: BTreeMap::new(),
            links: HashSet::new(),
            deleted: BTreeSet::new(),
            bound: 0,
        }
    }

    fn link(&mut self, p: Site, q: Site) {
        self.links.insert((p.min(q), p.max(q)));
    }

    /// Place `gadget` with the top-left corner of its art at `(x, y)`.
    pub(crate) fn piece(&mut self, gadget: &Gadget, x: i64, y: i64) {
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
                if self.lattice.adjacent(p, q) {
                    self.link(p, q);
                }
            }
        }
        self.bound += gadget.bound;
    }

    /// A path of wire edges through straight segments between corners.
    pub(crate) fn path(&mut self, corners: &[Site]) {
        for pair in corners.windows(2) {
            let (mut p, end) = (pair[0], pair[1]);
            let step = ((end.0 - p.0).signum(), (end.1 - p.1).signum());
            // A segment that is not along a lattice direction ends away from
            // `end`, and the resulting gap fails the layout check.
            for _ in 0..(end.0 - p.0).abs().max((end.1 - p.1).abs()) {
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
    pub(crate) fn force(&mut self, site: Site, occupied: bool) {
        *self.points.entry(site).or_default() += 1;
        if occupied {
            self.bound += 1;
        } else {
            self.deleted.insert(site);
        }
    }

    /// Whether every site has two points, every link is a lattice edge, and every
    /// lattice edge lies in a piece.
    pub(crate) fn is_double_cover(&self) -> bool {
        self.points.values().all(|&points| points == 2)
            && self.links.iter().all(|&(p, q)| self.lattice.adjacent(p, q))
            && self.points.keys().all(|&(x, y)| {
                self.lattice.forward().iter().all(|&(dx, dy)| {
                    let q = (x + dx, y + dy);
                    !self.points.contains_key(&q)
                        || self.links.contains(&((x, y).min(q), (x, y).max(q)))
                })
            })
    }

    /// The sites of the target graph: all sites except those of zero terminals.
    pub(crate) fn sites(&self) -> Vec<Site> {
        self.points
            .keys()
            .filter(|site| !self.deleted.contains(site))
            .copied()
            .collect()
    }
}

/// The index of every readout site among `sites`, or `None` if one is missing.
pub(crate) fn readout_indices(sites: &[Site], readout: &[Site]) -> Option<Vec<usize>> {
    let index: BTreeMap<Site, usize> = sites
        .iter()
        .enumerate()
        .map(|(k, &site)| (site, k))
        .collect();
    readout
        .iter()
        .map(|site| index.get(site).copied())
        .collect()
}

/// The pin patterns (bit `k` for the `k`-th letter in alphabetical order) of maximum
/// score, and that score.
#[cfg(test)]
pub(crate) fn maximizing_patterns(lattice: Lattice, gadget: &Gadget) -> (Vec<u32>, u32) {
    fn max_independent(mask: u64, neighbors: &[u64]) -> u32 {
        if mask == 0 {
            return 0;
        }
        let v = mask.trailing_zeros() as usize;
        let rest = mask & !(1 << v);
        max_independent(rest, neighbors).max(1 + max_independent(rest & !neighbors[v], neighbors))
    }
    let mut sites: Vec<(Site, Option<char>)> = Vec::new();
    for (y, row) in (0..).zip(gadget.art.lines()) {
        for (x, cell) in (0..).zip(row.chars()) {
            match cell {
                '.' => {}
                'o' => sites.push(((x, y), None)),
                letter => sites.push(((x, y), Some(letter))),
            }
        }
    }
    sites.sort_by_key(|&(_, letter)| letter.is_some());
    let private = sites.iter().filter(|(_, letter)| letter.is_none()).count();
    let mut pins: Vec<(usize, char)> = (private..sites.len())
        .map(|k| (k, sites[k].1.unwrap()))
        .collect();
    pins.sort_by_key(|&(_, letter)| letter);
    let neighbors: Vec<u64> = sites
        .iter()
        .map(|&(p, _)| {
            (0..sites.len())
                .filter(|&k| lattice.adjacent(p, sites[k].0))
                .fold(0, |mask, k| mask | 1 << k)
        })
        .collect();
    let mut best = (Vec::new(), 0);
    for pattern in 0..1u32 << pins.len() {
        let occupied = pins
            .iter()
            .enumerate()
            .filter(|&(bit, _)| pattern >> bit & 1 == 1)
            .fold(0u64, |mask, (_, &(k, _))| mask | 1 << k);
        if (0..sites.len()).any(|k| occupied >> k & 1 == 1 && neighbors[k] & occupied != 0) {
            continue;
        }
        let blocked = (0..sites.len())
            .filter(|&k| occupied >> k & 1 == 1)
            .fold(0, |mask, k| mask | neighbors[k]);
        let free = ((1u64 << private) - 1) & !blocked;
        let score = 2 * max_independent(free, &neighbors) + pattern.count_ones();
        if score > best.1 {
            best = (Vec::new(), score);
        }
        if score == best.1 {
            best.0.push(pattern);
        }
    }
    best
}
