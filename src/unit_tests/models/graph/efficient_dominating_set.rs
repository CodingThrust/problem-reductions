use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

fn paper_example() -> EfficientDominatingSet<SimpleGraph> {
    EfficientDominatingSet::new(SimpleGraph::new(
        6,
        vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (2, 5)],
    ))
}

fn solutions(graph: SimpleGraph) -> Vec<Vec<bool>> {
    let problem = EfficientDominatingSet::new(graph);
    BruteForce::new().find_all_witnesses(&problem).unwrap()
}

#[test]
fn test_efficient_dominating_set_creation() {
    let problem = paper_example();
    assert_eq!(problem.num_vertices(), 6);
    assert_eq!(problem.num_edges(), 6);
    assert_eq!(problem.dimensions(), [2; 6]);
}

#[test]
fn test_efficient_dominating_set_evaluate() {
    let problem = EfficientDominatingSet::new(SimpleGraph::path(4));
    for (selection, expected) in [
        ([true, false, false, true], true),
        // Vertex 3 is not dominated.
        ([false, true, false, false], false),
        // Vertices 1 and 2 are dominated twice.
        ([false, true, true, false], false),
        // Vertex 1 is dominated by both of its neighbors.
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
fn test_efficient_dominating_set_small_graphs() {
    assert_eq!(solutions(SimpleGraph::empty(0)), vec![Vec::<bool>::new()]);
    assert_eq!(solutions(SimpleGraph::empty(2)), vec![vec![true, true]]);
    // Any single vertex of a complete graph dominates everything once.
    assert_eq!(solutions(SimpleGraph::complete(4)).len(), 4);
    // Cycles have a solution exactly when their length is divisible by three.
    assert!(solutions(SimpleGraph::cycle(4)).is_empty());
    assert_eq!(solutions(SimpleGraph::cycle(6)).len(), 3);
}

#[test]
fn test_efficient_dominating_set_paper_example() {
    assert_eq!(
        solutions(paper_example().graph().clone()),
        vec![vec![false, true, false, false, true, false]]
    );
}

#[test]
fn test_efficient_dominating_set_serialization() {
    let problem = paper_example();
    let json = serde_json::to_string(&problem).unwrap();
    let restored: EfficientDominatingSet<SimpleGraph> = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.graph(), problem.graph());
}
