use super::*;
use crate::models::formula::Satisfiability;
use crate::rules::AggregateReductionResult;
use crate::solvers::BruteForce;
use crate::traits::Problem;
use crate::types::Or;

fn decision(num_vars: usize, entries: Vec<(usize, usize, i64)>, bound: i64) -> Decision<QUBO<i64>> {
    Decision::new(QUBO::from_entries(num_vars, entries).unwrap(), bound)
}

fn reduce(source: &Decision<QUBO<i64>>) -> ReductionDecisionQUBOToDecisionILP {
    ReduceTo::<Decision<ILP<bool>>>::reduce_to(source).unwrap()
}

#[test]
fn test_decisionqubo_to_decisionilp_closed_loop() {
    // All coefficients in -2..=2 on two variables, at every bound around the range.
    for code in 0..125_i64 {
        let entries = vec![
            (0, 0, code % 5 - 2),
            (0, 1, code / 5 % 5 - 2),
            (1, 1, code / 25 - 2),
        ];
        for bound in -7..=3 {
            let source = decision(2, entries.clone(), bound);
            let reduction = reduce(&source);
            let target = ReductionResult::target_problem(&reduction);
            let expected = BruteForce::new().solve(&source).unwrap();
            let witnesses = BruteForce::new().find_all_witnesses(target).unwrap();
            assert_eq!(expected.is_some(), !witnesses.is_empty(), "{source:?}");
            for witness in &witnesses {
                let decoded = reduction.extract_solution(witness).unwrap();
                assert_eq!(source.evaluate(&decoded).unwrap(), Or(true));
            }
        }
    }
}

#[test]
fn test_decisionqubo_to_decisionilp_structure_and_values() {
    let source = decision(3, vec![(0, 0, 4), (0, 2, -3), (1, 2, 5)], -3);
    let reduction = reduce(&source);
    let target = ReductionResult::target_problem(&reduction);
    assert_eq!(*target.bound(), -3);
    let ilp = target.inner();
    assert_eq!(ilp.num_variables(), 5);
    assert_eq!(ilp.objective(), &[(0, 4), (3, -3), (4, 5)]);
    assert_eq!(ilp.constraints().len(), 6);
    assert_eq!(reduction.extract_value(Or(true)), Or(true));
    assert_eq!(reduction.extract_value(Or(false)), Or(false));

    // No variables: the objective is zero.
    for (bound, answer) in [(0, true), (-1, false)] {
        let source = decision(0, vec![], bound);
        let reduction = reduce(&source);
        let target = ReductionResult::target_problem(&reduction);
        assert_eq!(target.evaluate(&vec![]).unwrap(), Or(answer));
        assert_eq!(reduction.extract_solution(&vec![]).is_ok(), answer);
    }
}

#[test]
fn test_decisionqubo_to_decisionilp_rejects_invalid_witnesses() {
    // Only x = (1, 1) meets the bound, with product 1.
    let reduction = reduce(&decision(2, vec![(0, 1, -1)], -1));
    assert_eq!(
        reduction.extract_solution(&vec![1, 1, 1]).unwrap(),
        vec![true, true]
    );
    for invalid in [
        vec![1, 1],       // wrong length
        vec![1, 1, 2],    // not binary
        vec![1, 0, 1],    // violates the product constraints
        vec![0, 0, 0],    // misses the bound
        vec![1, 1, 1, 0], // wrong length
    ] {
        assert!(reduction.extract_solution(&invalid).is_err(), "{invalid:?}");
    }
}

#[test]
fn test_decisionqubo_overflow_is_an_error_not_a_no_answer() {
    // x = (1, 1) sums past i64. The linearization is still well defined, but the
    // next step cannot bound its arithmetic and must say so.
    let source = decision(2, vec![(0, 0, i64::MAX), (1, 1, 1)], 0);
    assert!(source.evaluate(&vec![true, true]).is_err());
    let reduction = reduce(&source);
    let target = ReductionResult::target_problem(&reduction);
    assert!(target.evaluate(&vec![1, 1]).is_err());
    assert!(matches!(
        ReduceTo::<Satisfiability>::reduce_to(target),
        Err(ReductionError::IntegerOverflow { .. })
    ));
}
