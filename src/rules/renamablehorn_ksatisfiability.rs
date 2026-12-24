//! Reduction from Renamable Horn to 2-SAT.
//!
//! Target variable `r_i` flips variable `i`. A positive literal stays positive
//! when `¬r_i` holds and a negative one becomes positive when `r_i` holds. Each
//! clause gets a sequential counter allowing at most one of its distinct
//! literals to be positive. All counter clauses have width two.

use crate::models::formula::renamable_horn::distinct_literals;
use crate::models::formula::{KSatisfiability, RenamableHorn};
use crate::reduction;
use crate::rules::sat_helpers::{SatVariableAllocator, at_most_one};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::variant::K2;

/// Result of reducing Renamable Horn to 2-SAT.
///
/// The first `num_vars` target variables are the flips; the counter variables
/// follow.
#[derive(Debug, Clone)]
pub struct ReductionRenamableHornTo2SAT {
    target: KSatisfiability<K2>,
    num_vars: usize,
}

impl ReductionResult for ReductionRenamableHornTo2SAT {
    type Source = RenamableHorn;
    type Target = KSatisfiability<K2>;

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
            "target assignment leaves a clause with two positive literals",
        )?;
        Ok(target_solution[..self.num_vars].to_vec())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionRenamableHornTo2SAT {}

// A clause with d distinct literals adds at most d counter variables and 3d
// counter clauses, and the values of d sum to at most num_literals.
#[reduction(transform = upper_bound {
    num_vars = "num_vars + num_literals",
    num_clauses = "3 * num_literals",
    num_literals = "6 * num_literals",
})]
impl ReduceTo<KSatisfiability<K2>> for RenamableHorn {
    type Result = ReductionRenamableHornTo2SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut variables = SatVariableAllocator::new("Renamable Horn to 2-SAT", self.num_vars())
            .map_err(Self::target_construction)?;
        let mut clauses = Vec::new();
        for clause in self.clauses() {
            let becomes_positive: Vec<_> = distinct_literals(clause)
                .into_iter()
                .map(|literal| -literal)
                .collect();
            clauses.extend(
                at_most_one(&becomes_positive, &mut variables)
                    .map_err(Self::target_construction)?,
            );
        }
        let target = KSatisfiability::try_new(variables.num_vars(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionRenamableHornTo2SAT {
            target,
            num_vars: self.num_vars(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;
    use crate::models::formula::CNFClause;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "renamablehorn_to_ksatisfiability",
        build: || {
            // Flips of x1 and x3, then the counters of the three clauses.
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K2>>(
                RenamableHorn::new(
                    3,
                    vec![
                        CNFClause::new(vec![1, 2]),
                        CNFClause::new(vec![-1, 3]),
                        CNFClause::new(vec![1, -2, -3]),
                    ],
                ),
                SolutionPair {
                    source_config: serde_json::json!([true, false, true]),
                    target_config: serde_json::json!([true, false, true, false, true, true, true]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/renamablehorn_ksatisfiability.rs"]
mod tests;
