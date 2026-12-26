use super::*;

#[test]
fn test_sat_variable_allocator_numeric_boundaries() {
    let mut allocator = SatVariableAllocator::new("test reduction", i64::MAX as usize - 1)
        .expect("largest valid starting count");
    assert_eq!(allocator.allocate().unwrap(), i64::MAX);
    assert_eq!(allocator.num_vars(), i64::MAX as usize);

    let error = allocator.allocate().unwrap_err();
    let error = error.to_string();
    assert!(error.contains("test reduction"));
    assert!(error.contains(&format!("limited to {}", i64::MAX)));
}

#[test]
fn test_sat_variable_allocator_batch_numeric_boundaries() {
    let mut exact = SatVariableAllocator::new("exact batch", i64::MAX as usize - 2).unwrap();
    assert_eq!(
        exact.allocate_many(2).unwrap(),
        vec![i64::MAX - 1, i64::MAX]
    );
    assert_eq!(exact.num_vars(), i64::MAX as usize);

    let mut overflow = SatVariableAllocator::new("overflow batch", i64::MAX as usize - 1).unwrap();
    let error = overflow.allocate_many(2).unwrap_err();
    let error = error.to_string();
    assert!(error.contains("cannot allocate 2 auxiliary variables"));
    assert_eq!(overflow.num_vars(), i64::MAX as usize - 1);
}

fn counter(literals: &[i64], num_inputs: usize) -> (usize, Vec<Vec<i64>>) {
    let mut variables = SatVariableAllocator::new("counter", num_inputs).unwrap();
    let clauses = at_most_one(literals, &mut variables).unwrap();
    (
        variables.num_vars(),
        clauses.into_iter().map(|clause| clause.literals).collect(),
    )
}

fn holds(literal: i64, assignment: usize) -> bool {
    ((assignment >> (literal.unsigned_abs() - 1)) & 1 == 1) == (literal > 0)
}

/// Whether the fresh variables can be chosen so that every clause holds.
fn extends(num_inputs: usize, num_vars: usize, clauses: &[Vec<i64>], inputs: usize) -> bool {
    (0..1usize << (num_vars - num_inputs)).any(|fresh| {
        let assignment = inputs | fresh << num_inputs;
        clauses
            .iter()
            .all(|clause| clause.iter().any(|&literal| holds(literal, assignment)))
    })
}

#[test]
fn test_at_most_one_matches_direct_count() {
    for d in 0..=7usize {
        let positive: Vec<i64> = (1..=d as i64).collect();
        let negative: Vec<i64> = positive.iter().map(|x| -x).collect();
        let mixed: Vec<i64> = positive
            .iter()
            .map(|x| if x % 2 == 0 { -x } else { *x })
            .collect();
        for literals in [positive, negative, mixed] {
            let (num_vars, clauses) = counter(&literals, d);
            assert_eq!(num_vars - d, d.saturating_sub(1));
            assert_eq!(clauses.len(), if d < 2 { 0 } else { 3 * d - 4 });
            assert!(clauses.iter().all(|clause| clause.len() == 2));
            for inputs in 0..1usize << d {
                let count = literals.iter().filter(|&&l| holds(l, inputs)).count();
                assert_eq!(
                    extends(d, num_vars, &clauses, inputs),
                    count <= 1,
                    "{literals:?} under {inputs:b}"
                );
            }
        }
    }
}

#[test]
fn test_at_most_one_structure() {
    assert_eq!(counter(&[1, 2], 2), (3, vec![vec![-1, 3], vec![-2, -3]]));
    assert_eq!(
        counter(&[1, -2, 3, 4], 4),
        (
            7,
            vec![
                vec![-1, 5],
                vec![2, 6],
                vec![-5, 6],
                vec![2, -5],
                vec![-3, 7],
                vec![-6, 7],
                vec![-3, -6],
                vec![-4, -7],
            ]
        )
    );
}

#[test]
fn test_at_most_one_counts_repeated_occurrences() {
    // x1 fills two positions, so it must be false; x1 and ¬x1 never coincide.
    let (num_vars, clauses) = counter(&[1, 1], 1);
    assert!(extends(1, num_vars, &clauses, 0));
    assert!(!extends(1, num_vars, &clauses, 1));
    let (num_vars, clauses) = counter(&[1, -1], 1);
    assert!(extends(1, num_vars, &clauses, 0));
    assert!(extends(1, num_vars, &clauses, 1));
}

#[test]
fn test_at_most_one_calls_use_disjoint_fresh_variables() {
    let mut variables = SatVariableAllocator::new("counter", 3).unwrap();
    let mut fresh = Vec::new();
    for _ in 0..2 {
        let clauses = at_most_one(&[1, 2, 3], &mut variables).unwrap();
        fresh.push(
            clauses
                .iter()
                .flat_map(|clause| &clause.literals)
                .map(|literal| literal.unsigned_abs())
                .filter(|&variable| variable > 3)
                .collect::<std::collections::BTreeSet<_>>(),
        );
    }
    assert_eq!(fresh, vec![[4, 5].into(), [6, 7].into()]);
    assert_eq!(variables.num_vars(), 7);
}

#[test]
fn test_at_most_one_reports_variable_overflow() {
    let mut variables = SatVariableAllocator::new("full counter", i64::MAX as usize - 1).unwrap();
    let error = at_most_one(&[1, 2, 3], &mut variables).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("cannot allocate 2 auxiliary variables")
    );
    assert!(at_most_one(&[1], &mut variables).unwrap().is_empty());
}

fn bounded_counter(literals: &[i64], bound: usize, num_inputs: usize) -> (usize, Vec<Vec<i64>>) {
    let mut variables = SatVariableAllocator::new("counter", num_inputs).unwrap();
    let clauses = at_most(literals, bound, &mut variables).unwrap();
    (
        variables.num_vars(),
        clauses.into_iter().map(|clause| clause.literals).collect(),
    )
}

#[test]
fn test_at_most_matches_direct_count() {
    for d in 0..=7usize {
        let positive: Vec<i64> = (1..=d as i64).collect();
        let mixed: Vec<i64> = positive
            .iter()
            .map(|x| if x % 2 == 0 { -x } else { *x })
            .collect();
        for literals in [positive, mixed] {
            for bound in 0..=d + 1 {
                let (num_vars, clauses) = bounded_counter(&literals, bound, d);
                for inputs in 0..1usize << d {
                    let count = literals.iter().filter(|&&l| holds(l, inputs)).count();
                    assert_eq!(
                        extends(d, num_vars, &clauses, inputs),
                        count <= bound,
                        "at most {bound} of {literals:?} under {inputs:b}"
                    );
                }
            }
        }
    }
}

#[test]
fn test_at_most_structure() {
    assert_eq!(bounded_counter(&[1, 2, 3], 3, 3), (3, vec![]));
    assert_eq!(
        bounded_counter(&[1, -2, 3], 0, 3),
        (3, vec![vec![-1], vec![2], vec![-3]])
    );
    assert_eq!(
        bounded_counter(&[1, -2, 3], 2, 3),
        (3, vec![vec![-1, 2, -3]])
    );
    assert_eq!(
        bounded_counter(&[1, 2, 3, 4], 1, 4),
        counter(&[1, 2, 3, 4], 4)
    );
    assert_eq!(
        bounded_counter(&[1, 2, 3, 4], 2, 4),
        (
            10,
            vec![
                // Full adder: 1 + 2 + 3 = 5 + 2 * 6.
                vec![-1, -2, 6],
                vec![-1, -3, 6],
                vec![-2, -3, 6],
                vec![-1, 2, 3, 5],
                vec![1, -2, 3, 5],
                vec![1, 2, -3, 5],
                vec![-1, -2, -3, 5],
                // Half adder: 4 + 5 = 7 + 2 * 8.
                vec![-4, -5, 8],
                vec![-4, 5, 7],
                vec![4, -5, 7],
                // Half adder on the carries: 6 + 8 = 9 + 2 * 10.
                vec![-6, -8, 10],
                vec![-6, 8, 9],
                vec![6, -8, 9],
                // The output 7 + 2 * 9 + 4 * 10 is at most 2.
                vec![-7, -9],
                vec![-10],
            ]
        )
    );
}

#[test]
fn test_at_most_size_bounds() {
    for d in 4..=70usize {
        let literals: Vec<i64> = (1..=d as i64).collect();
        for bound in 2..=d - 2 {
            let (num_vars, clauses) = bounded_counter(&literals, bound, d);
            assert_eq!(num_vars - d, 2 * (d - d.count_ones() as usize));
            assert!(clauses.len() <= 7 * d);
            assert!(clauses.iter().map(Vec::len).sum::<usize>() <= 25 * d);
        }
    }
}

#[test]
fn test_at_most_counts_repeated_occurrences() {
    // x1 counts twice and x2, ¬x2 contribute exactly one, so x1 must be false.
    let (num_vars, clauses) = bounded_counter(&[1, 1, 2, -2, 3], 2, 3);
    for inputs in 0..8 {
        assert_eq!(extends(3, num_vars, &clauses, inputs), inputs & 1 == 0);
    }
}

#[test]
fn test_at_most_reports_variable_overflow() {
    for spare in 0..2 {
        let used = i64::MAX as usize - spare;
        let mut variables = SatVariableAllocator::new("full counter", used).unwrap();
        let error = at_most(&[1, 2, 3, 4], 2, &mut variables).unwrap_err();
        assert!(error.to_string().contains("cannot allocate 1 auxiliary"));
    }
}
