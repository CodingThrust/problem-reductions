use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

/// The triangular prism without one of its rungs.
fn paper_example() -> ThreeEdgeColoring<SimpleGraph> {
    ThreeEdgeColoring::new(SimpleGraph::new(
        6,
        vec![
            (0, 1),
            (0, 2),
            (1, 2),
            (3, 4),
            (3, 5),
            (4, 5),
            (0, 3),
            (1, 4),
        ],
    ))
}

fn num_solutions(graph: SimpleGraph) -> usize {
    let problem = ThreeEdgeColoring::new(graph);
    BruteForce::new()
        .find_all_witnesses(&problem)
        .unwrap()
        .len()
}

#[test]
fn test_three_edge_coloring_creation() {
    let problem = paper_example();
    assert_eq!(problem.num_vertices(), 6);
    assert_eq!(problem.num_edges(), 8);
    assert_eq!(problem.dimensions(), [3; 8]);
}

#[test]
fn test_three_edge_coloring_evaluate() {
    let problem = ThreeEdgeColoring::new(SimpleGraph::path(4));
    for (coloring, expected) in [([0, 1, 0], true), ([0, 0, 1], false), ([2, 1, 1], false)] {
        assert_eq!(problem.evaluate(&coloring.to_vec()).unwrap(), Or(expected));
    }
    for malformed in [vec![0, 1], vec![0, 1, 0, 1], vec![0, 1, 3]] {
        assert!(matches!(
            problem.evaluate(&malformed),
            Err(EvaluationError::InvalidConfiguration(_))
        ));
    }
}

#[test]
fn test_three_edge_coloring_small_graphs() {
    assert_eq!(num_solutions(SimpleGraph::empty(2)), 1);
    assert_eq!(num_solutions(SimpleGraph::path(4)), 3 * 2 * 2);
    assert_eq!(num_solutions(SimpleGraph::cycle(3)), 6);
    assert_eq!(num_solutions(SimpleGraph::complete(4)), 6);
    // Five vertices allow two edges per color, which leaves one of seven over.
    let subdivided = vec![(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 4), (3, 4)];
    assert_eq!(num_solutions(SimpleGraph::new(5, subdivided)), 0);
}

#[test]
fn test_three_edge_coloring_degree_four_is_infeasible() {
    assert_eq!(num_solutions(SimpleGraph::star(4)), 6);
    assert_eq!(num_solutions(SimpleGraph::star(5)), 0);
}

#[test]
fn test_three_edge_coloring_paper_example() {
    let coloring = vec![0, 1, 2, 0, 1, 2, 2, 1];
    assert_eq!(paper_example().evaluate(&coloring).unwrap(), Or(true));
}

#[test]
fn test_three_edge_coloring_serialization() {
    let problem = paper_example();
    let json = serde_json::to_string(&problem).unwrap();
    let restored: ThreeEdgeColoring<SimpleGraph> = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.graph(), problem.graph());
}
