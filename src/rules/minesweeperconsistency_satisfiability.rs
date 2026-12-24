//! Reduction from Minesweeper Consistency to Satisfiability.
//!
//! One variable per unknown cell says that it has a mine. A clue `k` with `d`
//! unknown neighbors forbids `k + 1` mines and `d - k + 1` safe cells among them,
//! which needs no auxiliary variables because `d` is at most eight.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::misc::MinesweeperConsistency;
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Result of reducing Minesweeper Consistency to Satisfiability.
///
/// The target variables are the unknown cells.
#[derive(Debug, Clone)]
pub struct ReductionMinesweeperConsistencyToSAT {
    target: Satisfiability,
}

impl ReductionResult for ReductionMinesweeperConsistencyToSAT {
    type Source = MinesweeperConsistency;
    type Target = Satisfiability;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target assignment does not meet every clue",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionMinesweeperConsistencyToSAT {}

/// All sublists of `items` with `size` entries, in lexicographic order.
fn subsets(items: &[i64], size: usize) -> Vec<Vec<i64>> {
    if size == 0 {
        return vec![Vec::new()];
    }
    let Some((&first, rest)) = items.split_first() else {
        return Vec::new();
    };
    let with_first = subsets(rest, size - 1)
        .into_iter()
        .map(|subset| [&[first], subset.as_slice()].concat());
    with_first.chain(subsets(rest, size)).collect()
}

// A clue k with d >= k unknown neighbors gives C(d, k + 1) + C(d, k - 1) clauses
// with d * C(d, k) literals. The largest values are 112 and 560, at d = 8, k = 4.
#[reduction(transform = {
    exact {
        num_vars = "num_unknown_cells",
    },
    upper_bound {
        num_clauses = "112 * num_clues",
        num_literals = "560 * num_clues",
    },
})]
impl ReduceTo<Satisfiability> for MinesweeperConsistency {
    type Result = ReductionMinesweeperConsistencyToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mine = SatVariableAllocator::new("Minesweeper Consistency to SAT", 0)
            .and_then(|mut variables| variables.allocate_many(self.num_unknown_cells()))
            .map_err(Self::target_construction)?;
        let mut clauses = Vec::new();
        for (cells, count) in self.neighborhoods() {
            let Some(num_safe) = cells.len().checked_sub(count) else {
                clauses.push(CNFClause::new(Vec::new()));
                continue;
            };
            let mines: Vec<i64> = cells.iter().map(|&cell| mine[cell]).collect();
            let safe: Vec<i64> = mines.iter().map(|&mine| -mine).collect();
            clauses.extend(subsets(&safe, count + 1).into_iter().map(CNFClause::new));
            clauses.extend(
                subsets(&mines, num_safe + 1)
                    .into_iter()
                    .map(CNFClause::new),
            );
        }
        let target = Satisfiability::try_new(self.num_unknown_cells(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionMinesweeperConsistencyToSAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "minesweeperconsistency_to_satisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                MinesweeperConsistency::new(3, 3, vec![(0, 0, 1), (1, 1, 3), (2, 2, 1)]),
                SolutionPair {
                    source_config: serde_json::json!([true, true, false, true, false, false]),
                    target_config: serde_json::json!([true, true, false, true, false, false]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/minesweeperconsistency_satisfiability.rs"]
mod tests;
