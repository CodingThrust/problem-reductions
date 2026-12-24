use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

/// Fetch a key from B and open the door at A. Facts: at A, at B, has key, open.
fn paper_example(horizon: usize) -> BoundedPlanning {
    BoundedPlanning::new(
        4,
        vec![0],
        vec![3],
        vec![vec![0], vec![1], vec![1], vec![2, 0]],
        vec![vec![1], vec![0], vec![2], vec![3]],
        vec![vec![0], vec![1], vec![], vec![]],
        horizon,
    )
}

#[test]
fn test_bounded_planning_creation() {
    let problem = paper_example(4);
    assert_eq!(problem.num_facts(), 4);
    assert_eq!(problem.num_actions(), 4);
    assert_eq!(problem.num_goal_facts(), 1);
    assert_eq!(problem.num_action_facts(), 11);
    assert_eq!(problem.horizon(), 4);
    assert_eq!(problem.initial_state(), [0]);
    assert_eq!(problem.goal(), [3]);
    // Facts are stored in increasing order.
    assert_eq!(
        problem.actions().nth(3).unwrap(),
        (&[0, 2][..], &[3][..], &[][..])
    );
    assert_eq!(problem.dimensions(), [5; 4]);
}

#[test]
fn test_bounded_planning_rejects_invalid_instances() {
    type Lists = Vec<Vec<usize>>;
    let error = |initial: Vec<usize>, goal: Vec<usize>, lists: [Lists; 3]| {
        let [preconditions, added, deleted] = lists;
        BoundedPlanning::try_new(2, initial, goal, preconditions, added, deleted, 1)
            .unwrap_err()
            .to_string()
    };
    let none = || [vec![], vec![], vec![]];
    let one = |a: Vec<usize>, b: Vec<usize>, c: Vec<usize>| [vec![a], vec![b], vec![c]];
    assert!(error(vec![2], vec![], none()).contains("the initial state contains fact 2"));
    assert!(error(vec![], vec![1, 1], none()).contains("the goal contains a repeated fact"));
    assert!(
        error(vec![], vec![], one(vec![3], vec![], vec![]))
            .contains("the preconditions of action 0")
    );
    assert!(
        error(vec![], vec![], one(vec![], vec![0, 0], vec![]))
            .contains("the add effects of action 0")
    );
    assert!(
        error(vec![], vec![], one(vec![], vec![], vec![2]))
            .contains("the delete effects of action 0")
    );
    assert!(
        error(vec![], vec![], one(vec![], vec![0, 1], vec![1]))
            .contains("both adds and deletes fact 1")
    );
    assert!(error(vec![], vec![], [vec![], vec![vec![]], vec![]]).contains("1 add effects"));
    assert!(error(vec![], vec![], [vec![], vec![], vec![vec![]]]).contains("1 delete effects"));
    let horizon = |num_facts, horizon| {
        BoundedPlanning::try_new(num_facts, vec![], vec![], vec![], vec![], vec![], horizon)
    };
    assert!(
        horizon(0, usize::MAX)
            .unwrap_err()
            .to_string()
            .contains("i64::MAX")
    );
    assert!(
        horizon(2, 1 << 62)
            .unwrap_err()
            .to_string()
            .contains("i64::MAX")
    );
    assert!(horizon(1, (1 << 62) - 1).is_ok());
    let json = r#"{"num_facts":1,"initial_state":[1],"goal":[],"preconditions":[],"add_effects":[],"delete_effects":[],"horizon":0}"#;
    assert!(serde_json::from_str::<BoundedPlanning>(json).is_err());
}

#[test]
#[should_panic(expected = "outside 0..1")]
fn test_bounded_planning_new_panics_on_unknown_fact() {
    BoundedPlanning::new(1, vec![], vec![1], vec![], vec![], vec![], 0);
}

#[test]
fn test_bounded_planning_evaluate() {
    let problem = paper_example(4);
    for (plan, expected) in [
        ([Some(0), Some(2), Some(1), Some(3)], true),
        // The door stays closed.
        ([Some(0), Some(2), Some(1), None], false),
        // The key is not at A.
        ([Some(2), Some(0), Some(1), Some(3)], false),
        // Moving away deletes the precondition of opening.
        ([Some(0), Some(2), Some(3), Some(1)], false),
    ] {
        assert_eq!(problem.evaluate(&plan.to_vec()).unwrap(), Or(expected));
    }
    for malformed in [
        vec![None; 3],
        vec![None; 5],
        vec![None, None, None, Some(4)],
    ] {
        assert!(matches!(
            problem.evaluate(&malformed),
            Err(EvaluationError::InvalidConfiguration(_))
        ));
    }
}

#[test]
fn test_bounded_planning_paper_example() {
    let solver = BruteForce::new();
    let plan = vec![Some(0), Some(2), Some(1), Some(3)];
    assert_eq!(
        solver.find_all_witnesses(&paper_example(4)).unwrap(),
        vec![plan]
    );
    assert!(solver.solve(&paper_example(3)).unwrap().is_none());
    // A fifth step can idle at five places or repeat an action harmlessly.
    let longer = solver.find_all_witnesses(&paper_example(5)).unwrap();
    assert_eq!(longer.iter().filter(|plan| plan.contains(&None)).count(), 5);
}

#[test]
fn test_bounded_planning_without_steps() {
    let solve = |goal| {
        let problem = BoundedPlanning::new(2, vec![0], goal, vec![], vec![], vec![], 0);
        BruteForce::new().solve(&problem).unwrap()
    };
    assert_eq!(solve(vec![0]), Some(vec![]));
    assert_eq!(solve(vec![0, 1]), None);
}

#[test]
fn test_bounded_planning_serialization() {
    let problem = paper_example(4);
    let json = serde_json::to_string(&problem).unwrap();
    let restored: BoundedPlanning = serde_json::from_str(&json).unwrap();
    assert!(restored.actions().eq(problem.actions()));
    assert_eq!(restored.initial_state(), problem.initial_state());
    assert_eq!(restored.goal(), problem.goal());
    assert_eq!(restored.horizon(), 4);
}
