use super::*;
use crate::rules::test_helpers::{
    all_simple_graphs, assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::topology::Graph;

fn reduce(source: &SubgraphIsomorphism) -> ReductionSubIsoToDecisionMIS {
    ReduceTo::<DecisionMis>::reduce_to(source).unwrap()
}

fn cycle4() -> SimpleGraph {
    SimpleGraph::new(4, vec![(0, 1), (1, 2), (2, 3), (0, 3)])
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_closed_loop() {
    let source = SubgraphIsomorphism::new(cycle4(), SimpleGraph::new(3, vec![(0, 1), (1, 2)]));
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "SubgraphIsomorphism->DecisionMIS closed loop",
    );
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_exhaustive() {
    let (mut feasible, mut infeasible) = (0, 0);
    // Every host on at most 3 vertices against every pattern on at most 3
    // vertices, and every 4-vertex host against every pattern on at most 2.
    let cases = (0..=3)
        .flat_map(|host| (0..=3).map(move |pattern| (host, pattern)))
        .chain((0..=2).map(|pattern| (4, pattern)));
    for (host_size, pattern_size) in cases {
        for host in all_simple_graphs(host_size) {
            for pattern in all_simple_graphs(pattern_size) {
                let source = SubgraphIsomorphism::new(host.clone(), pattern);
                let reduction = reduce(&source);
                assert_parameter_predictions(&source, &reduction);
                if assert_feasibility_equivalence(&source, &reduction) {
                    feasible += 1;
                } else {
                    infeasible += 1;
                }
            }
        }
    }
    assert!(feasible > 300 && infeasible > 50);
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_structure() {
    // Pattern: one edge; host: path 0-1-2.
    let source = SubgraphIsomorphism::new(
        SimpleGraph::new(3, vec![(0, 1), (1, 2)]),
        SimpleGraph::new(2, vec![(0, 1)]),
    );
    let reduction = reduce(&source);
    let target = reduction.target_problem();
    assert_eq!(*target.bound(), 2);
    let graph = target.inner().graph();
    assert_eq!(graph.num_vertices(), 6);
    // 2 * 3 row edges + 3 column edges + 2 ordered host non-edges (0,2), (2,0).
    assert_eq!(graph.num_edges(), 11);
    // (u=0, a=0) and (u=1, b=2) send the pattern edge to the host non-edge {0, 2}.
    assert!(graph.has_edge(0, 5));
    // (u=0, a=0) and (u=1, b=1) are compatible.
    assert!(!graph.has_edge(0, 4));
    // Same pattern vertex, same host vertex.
    assert!(graph.has_edge(0, 1) && graph.has_edge(0, 3));
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_infeasible() {
    // A triangle does not embed in the 4-cycle.
    let source =
        SubgraphIsomorphism::new(cycle4(), SimpleGraph::new(3, vec![(0, 1), (1, 2), (0, 2)]));
    let reduction = reduce(&source);
    assert!(BruteForce::new().solve(&source).unwrap().is_none());
    assert!(
        BruteForce::new()
            .find_all_witnesses(reduction.target_problem())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_rejects_unmapped_vertex() {
    let source = SubgraphIsomorphism::new(cycle4(), SimpleGraph::new(3, vec![(0, 1), (1, 2)]));
    let reduction = reduce(&source);
    let mut config = vec![false; 12];
    config[0] = true;
    config[5] = true;
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_rejects_non_injective_map() {
    let source = SubgraphIsomorphism::new(cycle4(), SimpleGraph::new(3, vec![(0, 1), (1, 2)]));
    let reduction = reduce(&source);
    // Pattern vertices 0 and 2 both use host vertex 0.
    let mut config = vec![false; 12];
    for pair in [0, 5, 8] {
        config[pair] = true;
    }
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_rejects_double_image() {
    let source = SubgraphIsomorphism::new(cycle4(), SimpleGraph::new(2, vec![(0, 1)]));
    let reduction = reduce(&source);
    // Pattern vertex 0 maps to host vertices 0 and 2.
    let mut config = vec![false; 8];
    for pair in [0, 2, 5] {
        config[pair] = true;
    }
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_rejects_broken_edge() {
    let source = SubgraphIsomorphism::new(cycle4(), SimpleGraph::new(2, vec![(0, 1)]));
    let reduction = reduce(&source);
    // Pattern edge {0,1} sent to the host non-edge {0,2}.
    let mut config = vec![false; 8];
    for pair in [0, 6] {
        config[pair] = true;
    }
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_subgraphisomorphism_to_decisionmaximumindependentset_rejects_wrong_length() {
    let source = SubgraphIsomorphism::new(cycle4(), SimpleGraph::new(2, vec![(0, 1)]));
    let reduction = reduce(&source);
    assert!(reduction.extract_solution(&vec![true; 3]).is_err());
}
