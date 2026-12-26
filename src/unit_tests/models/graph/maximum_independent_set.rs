#[test]
fn test_json_enforces_construction_constraints() {
    let valid =
        serde_json::json!({"graph":{"num_vertices":3,"edges":[[0,1],[1,2]]},"weights":[1,1,1]});
    let problem: MaximumIndependentSet<SimpleGraph, i64> =
        serde_json::from_value(valid.clone()).unwrap();
    let encoded = serde_json::to_value(&problem).unwrap();
    let restored: MaximumIndependentSet<SimpleGraph, i64> =
        serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(serde_json::to_value(&restored).unwrap(), encoded);
    let mut data = valid.clone();
    data["weights"] = serde_json::json!([]);
    assert!(
        serde_json::from_value::<MaximumIndependentSet<SimpleGraph, i64>>(data.clone()).is_err(),
        "accepted {data}"
    );
}

use super::*;
use crate::solvers::BruteForceProblem as _;
#[test]
fn create_spec_defaults_simple_weights() {
    let problem = MaximumIndependentSet::try_from(MaximumIndependentSetSimpleI64CreateSpec {
        graph: vec![(0, 1)],
        num_vertices: Some(3),
        weights: None,
    })
    .unwrap();
    assert_eq!(problem.weights(), &[1, 1, 1]);
}
use crate::solvers::BruteForce;
use crate::topology::SimpleGraph;
use crate::traits::Problem;
include!("../../jl_helpers.rs");

#[test]
fn test_independent_set_creation() {
    let problem = MaximumIndependentSet::new(
        SimpleGraph::new(4, vec![(0, 1), (1, 2), (2, 3)]),
        vec![1i64; 4],
    );
    assert_eq!(problem.graph().num_vertices(), 4);
    assert_eq!(problem.graph().num_edges(), 3);
    assert_eq!(problem.dimensions().len(), 4);
}

#[test]
fn test_evaluate_reports_non_finite_weight_sum() {
    let problem = MaximumIndependentSet::new(SimpleGraph::new(2, vec![]), vec![f64::MAX, f64::MAX]);

    assert!(matches!(
        problem.evaluate(&vec![true, true]),
        Err(crate::traits::EvaluationError::NonFiniteResult(_))
    ));
}

#[test]
fn test_evaluate_rejects_invalid_configurations() {
    let problem = MaximumIndependentSet::new(SimpleGraph::new(2, vec![]), vec![1_i64, 1]);
    for solution in [vec![true], vec![true, false, false]] {
        assert!(matches!(
            problem.evaluate(&solution),
            Err(crate::traits::EvaluationError::InvalidConfiguration(_))
        ));
    }
    assert!(
        crate::registry::DynProblem::evaluate_dyn(&problem, &serde_json::json!([2, false]))
            .is_err()
    );
}

#[test]
fn test_independent_set_with_weights() {
    let problem = MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1)]), vec![1, 2, 3]);
    assert_eq!(problem.weights().to_vec(), vec![1, 2, 3]);
    assert!(problem.is_weighted());
}

#[test]
fn test_independent_set_unweighted() {
    // i64 type is always considered weighted, even with uniform values
    let problem = MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1)]), vec![1i64; 3]);
    assert!(problem.is_weighted());
}

#[test]
fn test_has_edge() {
    let problem =
        MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1), (1, 2)]), vec![1i64; 3]);
    assert!(problem.graph().has_edge(0, 1));
    assert!(problem.graph().has_edge(1, 0)); // Undirected
    assert!(problem.graph().has_edge(1, 2));
    assert!(!problem.graph().has_edge(0, 2));
}

#[test]
fn test_is_independent_set_function() {
    assert!(is_independent_set(
        &SimpleGraph::new(3, vec![(0, 1)]),
        &[true, false, true]
    ));
    assert!(is_independent_set(
        &SimpleGraph::new(3, vec![(0, 1)]),
        &[false, true, true]
    ));
    assert!(!is_independent_set(
        &SimpleGraph::new(3, vec![(0, 1)]),
        &[true, true, false]
    ));
    assert!(is_independent_set(
        &SimpleGraph::new(3, vec![(0, 1), (1, 2)]),
        &[true, false, true]
    ));
    assert!(!is_independent_set(
        &SimpleGraph::new(3, vec![(0, 1), (1, 2)]),
        &[false, true, true]
    ));
}

#[test]
fn test_edges() {
    let problem =
        MaximumIndependentSet::new(SimpleGraph::new(4, vec![(0, 1), (2, 3)]), vec![1i64; 4]);
    let edges = problem.graph().edges();
    assert_eq!(edges.len(), 2);
    assert!(edges.contains(&(0, 1)) || edges.contains(&(1, 0)));
    assert!(edges.contains(&(2, 3)) || edges.contains(&(3, 2)));
}

#[test]
fn test_with_custom_weights() {
    let problem = MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1)]), vec![5, 10, 15]);
    assert_eq!(problem.weights().to_vec(), vec![5, 10, 15]);
}

#[test]
fn test_from_graph() {
    let graph = SimpleGraph::new(3, vec![(0, 1), (1, 2)]);
    let problem = MaximumIndependentSet::new(graph.clone(), vec![1, 2, 3]);
    assert_eq!(problem.graph().num_vertices(), 3);
    assert_eq!(problem.weights().to_vec(), vec![1, 2, 3]);
}

#[test]
fn test_from_graph_with_unit_weights() {
    let graph = SimpleGraph::new(3, vec![(0, 1), (1, 2)]);
    let problem = MaximumIndependentSet::new(graph, vec![1i64; 3]);
    assert_eq!(problem.graph().num_vertices(), 3);
    assert_eq!(problem.weights().to_vec(), vec![1, 1, 1]);
}

#[test]
fn test_graph_accessor() {
    let problem = MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1)]), vec![1i64; 3]);
    let graph = problem.graph();
    assert_eq!(graph.num_vertices(), 3);
    assert_eq!(graph.num_edges(), 1);
}

#[test]
fn test_weights() {
    let problem = MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1)]), vec![5, 10, 15]);
    assert_eq!(problem.weights(), &[5, 10, 15]);
}

#[test]
fn test_problem_name() {
    assert_eq!(
        <MaximumIndependentSet<SimpleGraph, i64> as Problem>::NAME,
        "MaximumIndependentSet"
    );
}

#[test]
fn test_jl_parity_evaluation() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/data/jl/independentset.json"
    ))
    .unwrap();
    for instance in data["instances"].as_array().unwrap() {
        let nv = instance["instance"]["num_vertices"].as_u64().unwrap() as usize;
        let edges = jl_parse_edges(&instance["instance"]);
        let weights = jl_parse_i64_vec(&instance["instance"]["weights"]);
        let problem = MaximumIndependentSet::new(SimpleGraph::new(nv, edges), weights);
        for eval in instance["evaluations"].as_array().unwrap() {
            let config = jl_parse_bool_config(&eval["config"]);
            let result = problem.evaluate(&config).unwrap();
            let jl_valid = eval["is_valid"].as_bool().unwrap();
            assert_eq!(
                result.is_valid(),
                jl_valid,
                "IS validity mismatch for config {:?}",
                config
            );
            if jl_valid {
                let jl_size = eval["size"].as_i64().unwrap();
                assert_eq!(
                    result.unwrap(),
                    jl_size,
                    "IS size mismatch for config {:?}",
                    config
                );
            }
        }
        let best = BruteForce::new().find_all_witnesses(&problem).unwrap();
        let jl_best = jl_parse_bool_configs_set(&instance["best_solutions"]);
        let rust_best: HashSet<Vec<bool>> = best.into_iter().collect();
        assert_eq!(rust_best, jl_best, "IS best solutions mismatch");
    }
}

#[test]
fn test_is_valid_solution() {
    // Path graph: 0-1-2
    let problem =
        MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1), (1, 2)]), vec![1i64; 3]);
    // Valid: {0, 2} is independent
    assert!(problem.is_valid_solution(&[true, false, true]));
    // Invalid: {0, 1} are adjacent
    assert!(!problem.is_valid_solution(&[true, true, false]));
}

#[test]
fn test_parameter_getters() {
    let problem = MaximumIndependentSet::new(
        SimpleGraph::new(4, vec![(0, 1), (1, 2), (2, 3)]),
        vec![1i64; 4],
    );
    assert_eq!(problem.num_vertices(), 4);
    assert_eq!(problem.num_edges(), 3);
}

#[test]
fn test_mis_paper_example() {
    // Paper: Petersen graph, MIS = {v_1, v_3, v_5, v_9}, weight = 4
    let graph = SimpleGraph::new(
        10,
        vec![
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 4),
            (4, 0), // outer
            (5, 7),
            (7, 9),
            (9, 6),
            (6, 8),
            (8, 5), // inner
            (0, 5),
            (1, 6),
            (2, 7),
            (3, 8),
            (4, 9), // spokes
        ],
    );
    let problem = MaximumIndependentSet::new(graph, vec![1i64; 10]);
    // MIS = {1,3,5,9} -> config
    let config = vec![
        false, true, false, true, false, true, false, false, false, true,
    ];
    let result = problem.evaluate(&config).unwrap();
    assert!(result.is_valid());
    assert_eq!(result.unwrap(), 4);

    let solver = BruteForce::new();
    let best = solver.solve(&problem).unwrap().unwrap();
    assert_eq!(problem.evaluate(&best).unwrap().unwrap(), 4);
}

#[test]
fn test_unweighted_triangular_lattice() {
    use crate::rules::{ReduceTo, ReductionResult};
    use crate::topology::TriangularSubgraph;
    use crate::types::{Max, One};

    // A triangle of lattice neighbours and one isolated site.
    let graph = TriangularSubgraph::new(vec![(0, 0), (1, 0), (1, 1), (5, 5)]);
    let problem = MaximumIndependentSet::new(graph, vec![One; 4]);
    assert_eq!(problem.num_edges(), 3);
    assert_eq!(
        MaximumIndependentSet::<TriangularSubgraph, One>::variant(),
        vec![("graph", "TriangularSubgraph"), ("weight", "One")]
    );
    let best = BruteForce::new().solve(&problem).unwrap().unwrap();
    assert_eq!(problem.evaluate(&best).unwrap(), Max(Some(2)));

    let weighted =
        ReduceTo::<MaximumIndependentSet<TriangularSubgraph, i64>>::reduce_to(&problem).unwrap();
    assert_eq!(weighted.target_problem().weights(), &[1, 1, 1, 1]);
    assert_eq!(weighted.extract_solution(&best).unwrap(), best);
}
