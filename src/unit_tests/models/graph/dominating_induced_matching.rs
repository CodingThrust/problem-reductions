use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

fn paper_example() -> DominatingInducedMatching<SimpleGraph> {
    DominatingInducedMatching::new(SimpleGraph::new(
        7,
        vec![(0, 1), (1, 2), (2, 3), (3, 4), (1, 5), (4, 6)],
    ))
}

fn solutions(graph: SimpleGraph) -> Vec<Vec<bool>> {
    let problem = DominatingInducedMatching::new(graph);
    BruteForce::new().find_all_witnesses(&problem).unwrap()
}

#[test]
fn test_dominating_induced_matching_creation() {
    let problem = paper_example();
    assert_eq!(problem.num_vertices(), 7);
    assert_eq!(problem.num_edges(), 6);
    assert_eq!(problem.dimensions(), [2; 6]);
}

#[test]
fn test_dominating_induced_matching_evaluate() {
    let problem = DominatingInducedMatching::new(SimpleGraph::path(5));
    for (selection, expected) in [
        ([true, false, false, true], true),
        // Edge 3 is not dominated.
        ([false, true, false, false], false),
        // Adjacent selected edges dominate each other.
        ([false, true, true, false], false),
        // Edge 1 is dominated from both ends.
        ([true, false, true, false], false),
    ] {
        assert_eq!(problem.evaluate(&selection.to_vec()).unwrap(), Or(expected));
    }
    assert!(matches!(
        problem.evaluate(&vec![true; 3]),
        Err(EvaluationError::InvalidConfiguration(_))
    ));
}

#[test]
fn test_dominating_induced_matching_is_line_graph_domination() {
    // On every graph with four vertices, compare with efficient domination of
    // the line graph.
    let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    for mask in 0..1usize << pairs.len() {
        let edges: Vec<_> = (0..pairs.len())
            .filter(|i| (mask >> i) & 1 == 1)
            .map(|i| pairs[i])
            .collect();
        let shares = |a: (usize, usize), b: (usize, usize)| {
            a.0 == b.0 || a.0 == b.1 || a.1 == b.0 || a.1 == b.1
        };
        let line_edges = (0..edges.len())
            .flat_map(|j| (0..j).map(move |i| (i, j)))
            .filter(|&(i, j)| shares(edges[i], edges[j]))
            .collect();
        let line_graph = SimpleGraph::new(edges.len(), line_edges);
        let line = crate::models::graph::EfficientDominatingSet::new(line_graph);
        assert_eq!(
            solutions(SimpleGraph::new(4, edges)),
            BruteForce::new().find_all_witnesses(&line).unwrap()
        );
    }
}

#[test]
fn test_dominating_induced_matching_small_graphs() {
    assert_eq!(solutions(SimpleGraph::empty(3)), vec![Vec::<bool>::new()]);
    assert_eq!(solutions(SimpleGraph::cycle(3)).len(), 3);
    assert!(solutions(SimpleGraph::cycle(4)).is_empty());
}

#[test]
fn test_dominating_induced_matching_paper_example() {
    let selection = vec![true, false, false, true, false, false];
    assert_eq!(paper_example().evaluate(&selection).unwrap(), Or(true));
}

#[test]
fn test_dominating_induced_matching_serialization() {
    let problem = paper_example();
    let json = serde_json::to_string(&problem).unwrap();
    let restored: DominatingInducedMatching<SimpleGraph> = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.graph(), problem.graph());
}
