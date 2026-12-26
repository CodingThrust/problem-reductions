use super::*;
use crate::rules::test_helpers::{
    all_simple_graphs, assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target, maximum_independent_set_by_ilp,
};
use crate::topology::Graph;
use crate::traits::Problem;

fn reduce(source: &MonochromaticTriangle<SimpleGraph>) -> ReductionMonoTriToDecisionMIS {
    ReduceTo::<DecisionMis>::reduce_to(source).unwrap()
}

fn diamond() -> MonochromaticTriangle<SimpleGraph> {
    MonochromaticTriangle::new(SimpleGraph::new(
        4,
        vec![(0, 1), (0, 2), (1, 2), (1, 3), (2, 3)],
    ))
}

fn complete(n: usize) -> MonochromaticTriangle<SimpleGraph> {
    MonochromaticTriangle::new(SimpleGraph::new(
        n,
        (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
            .collect(),
    ))
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_closed_loop() {
    let source = diamond();
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "MonochromaticTriangle->DecisionMIS closed loop",
    );
    let mut witness = vec![false; 12];
    witness[1] = true;
    witness[11] = true;
    assert_eq!(
        reduction.extract_solution(&witness).unwrap(),
        vec![false, true, false, true, true]
    );
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_exhaustive() {
    // Every graph on at most 5 vertices with at most two triangles.
    let mut checked = 0;
    for graph in (0..=5).flat_map(all_simple_graphs) {
        let source = MonochromaticTriangle::new(graph);
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        if source.num_triangles() > 2 {
            continue;
        }
        assert!(assert_feasibility_equivalence(&source, &reduction));
        checked += 1;
    }
    assert!(checked > 500);
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_complete_graphs() {
    // K5 has a valid colouring; K6 does not (Ramsey number R(3,3) = 6).
    for (n, colourable) in [(5, true), (6, false)] {
        let source = complete(n);
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        let independent =
            maximum_independent_set_by_ilp(reduction.target_problem().inner().graph());
        let certifies = reduction.target_problem().evaluate(&independent).unwrap().0;
        assert_eq!(certifies, colourable, "K{n}");
        if colourable {
            let colouring = reduction.extract_solution(&independent).unwrap();
            assert!(source.evaluate(&colouring).unwrap().0);
        } else {
            assert!(reduction.extract_solution(&independent).is_err());
        }
    }
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_structure() {
    let reduction = reduce(&diamond());
    let target = reduction.target_problem();
    assert_eq!(*target.bound(), 2);
    let graph = target.inner().graph();
    assert_eq!(graph.num_vertices(), 12);
    // 2 * 15 within triangles + 3 * 3 * 2 disagreements on the shared edge {1,2}.
    assert_eq!(graph.num_edges(), 48);
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_free_edges_false() {
    // Triangle {0,1,2} plus the pendant edge {2,3}.
    let source =
        MonochromaticTriangle::new(SimpleGraph::new(4, vec![(0, 1), (0, 2), (1, 2), (2, 3)]));
    let reduction = reduce(&source);
    let mut witness = vec![false; 6];
    witness[5] = true;
    assert_eq!(
        reduction.extract_solution(&witness).unwrap(),
        vec![false, true, true, false]
    );
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_rejects_missing_triangle() {
    let reduction = reduce(&diamond());
    let mut config = vec![false; 12];
    config[1] = true;
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_rejects_disagreement() {
    let reduction = reduce(&diamond());
    // Triangle 0 colours {1,2} false (mask 2); triangle 1 colours it true (mask 1).
    let mut config = vec![false; 12];
    config[1] = true;
    config[6] = true;
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_monochromatictriangle_to_decisionmaximumindependentset_rejects_wrong_length() {
    let reduction = reduce(&diamond());
    assert!(reduction.extract_solution(&vec![true; 5]).is_err());
}
