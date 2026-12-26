//! Shared construction for reductions to decision MIS via conflict graphs.
//!
//! Each such reduction lists the candidate pieces of a source solution
//! (triangles, triples, local assignments, ...). One target vertex stands for
//! one piece, two vertices are adjacent when their pieces cannot be used
//! together, and the decision bound is the number of pieces a source solution
//! needs.

use crate::models::decision::Decision;
use crate::models::graph::MaximumIndependentSet;
use crate::rules::ReductionError;
use crate::rules::graph_helpers::unique_undirected_edges;
use crate::rules::traits::ReduceTo;
use crate::topology::SimpleGraph;
use crate::types::One;
use std::collections::BTreeMap;

/// Unweighted decision MIS, the common target of the conflict-graph rules.
pub(crate) type DecisionMis = Decision<MaximumIndependentSet<SimpleGraph, One>>;

/// Edges joining every two pieces that use a common resource.
///
/// `pieces[p]` lists the resources piece `p` occupies.
pub(crate) fn shared_resource_edges(pieces: &[Vec<usize>]) -> Vec<(usize, usize)> {
    let mut users: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (piece, resources) in pieces.iter().enumerate() {
        for &resource in resources {
            users.entry(resource).or_default().push(piece);
        }
    }
    let mut edges = Vec::new();
    for mut group in users.into_values() {
        // Pieces are pushed in increasing order, so a repeated resource is adjacent.
        group.dedup();
        for (i, &a) in group.iter().enumerate() {
            edges.extend(group[i + 1..].iter().map(|&b| (a, b)));
        }
    }
    edges
}

/// Edges joining every two pieces that give a common variable different values.
///
/// `pieces[p]` lists the `(variable, value)` pairs piece `p` fixes.
pub(crate) fn disagreeing_assignment_edges(pieces: &[Vec<(usize, bool)>]) -> Vec<(usize, usize)> {
    let mut fixing: BTreeMap<usize, [Vec<usize>; 2]> = BTreeMap::new();
    for (piece, assignment) in pieces.iter().enumerate() {
        for &(variable, value) in assignment {
            fixing.entry(variable).or_default()[usize::from(value)].push(piece);
        }
    }
    let mut edges = Vec::new();
    for [falses, trues] in fixing.into_values() {
        for &a in &falses {
            edges.extend(trues.iter().map(|&b| (a, b)));
        }
    }
    edges
}

/// Build the decision MIS instance "is there an independent set of size `bound`?".
///
/// Duplicate edges are merged; the edge list must not contain loops.
pub(crate) fn decision_mis<S: ReduceTo<DecisionMis>>(
    num_vertices: usize,
    edges: Vec<(usize, usize)>,
    bound: usize,
) -> Result<DecisionMis, ReductionError> {
    let bound = S::exact_i64(bound, "representing the independent-set bound")?;
    let graph = SimpleGraph::try_new(num_vertices, unique_undirected_edges(edges))
        .map_err(S::target_construction)?;
    Ok(Decision::new(
        MaximumIndependentSet::new(graph, vec![One; num_vertices]),
        bound,
    ))
}

/// Indices of the selected target vertices, in increasing order.
pub(crate) fn selected_vertices(target_solution: &[bool]) -> impl Iterator<Item = usize> + '_ {
    target_solution
        .iter()
        .enumerate()
        .filter_map(|(vertex, &selected)| selected.then_some(vertex))
}

/// Group index of every source vertex, from disjoint selected triples covering
/// all vertices.
pub(crate) fn groups_of_selected(triples: &[Vec<usize>], target_solution: &[bool]) -> Vec<usize> {
    let mut membership: Vec<(usize, usize)> = selected_vertices(target_solution)
        .enumerate()
        .flat_map(|(group, piece)| triples[piece].iter().map(move |&v| (v, group)))
        .collect();
    membership.sort_unstable();
    membership.into_iter().map(|(_, group)| group).collect()
}
