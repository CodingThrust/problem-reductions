//! Reduction from Boolean Cardinality Constraints to Satisfiability.
//!
//! The upper bound of a constraint is an at-most-k encoding of its literals. The
//! lower bound says that at most `len - lower` of them are false, so it is the
//! same encoding of their negations.

use crate::models::formula::{BooleanCardinalityConstraints, CNFClause, Satisfiability};
use crate::reduction;
use crate::rules::sat_helpers::{SatVariableAllocator, at_most};
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Result of reducing Boolean Cardinality Constraints to Satisfiability.
///
/// The first `num_source_vars` target variables are the source variables; the
/// counter variables follow.
#[derive(Debug, Clone)]
pub struct ReductionBooleanCardinalityConstraintsToSAT {
    target: Satisfiability,
    num_source_vars: usize,
}

impl ReductionResult for ReductionBooleanCardinalityConstraintsToSAT {
    type Source = BooleanCardinalityConstraints;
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
            "target assignment does not satisfy the cardinality clauses",
        )?;
        Ok(target_solution[..self.num_source_vars].to_vec())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionBooleanCardinalityConstraintsToSAT {}

// A constraint on d literals uses two at-most-k encodings of size at most 2d
// variables, 7d clauses and 25d literals. A lower bound above d gives one empty
// clause instead of the second.
#[reduction(transform = upper_bound {
    num_vars = "num_vars + 4 * num_literals",
    num_clauses = "num_constraints + 14 * num_literals",
    num_literals = "50 * num_literals",
})]
impl ReduceTo<Satisfiability> for BooleanCardinalityConstraints {
    type Result = ReductionBooleanCardinalityConstraintsToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut variables =
            SatVariableAllocator::new("Boolean Cardinality Constraints to SAT", self.num_vars())
                .map_err(Self::target_construction)?;
        let mut clauses = Vec::new();
        for (literals, lower, upper) in self.constraints() {
            clauses.extend(
                at_most(literals, upper, &mut variables).map_err(Self::target_construction)?,
            );
            match literals.len().checked_sub(lower) {
                Some(most_false) => {
                    let negated: Vec<i64> = literals.iter().map(|&literal| -literal).collect();
                    clauses.extend(
                        at_most(&negated, most_false, &mut variables)
                            .map_err(Self::target_construction)?,
                    );
                }
                None => clauses.push(CNFClause::new(Vec::new())),
            }
        }
        let target = Satisfiability::try_new(variables.num_vars(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionBooleanCardinalityConstraintsToSAT {
            target,
            num_source_vars: self.num_vars(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "booleancardinalityconstraints_to_satisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                BooleanCardinalityConstraints::new(
                    6,
                    vec![vec![1, 2, 3, 4, 5, 6], vec![1, -2, 3]],
                    vec![2, 0],
                    vec![3, 1],
                ),
                SolutionPair {
                    source_config: serde_json::json!([true, true, false, true, false, false]),
                    target_config: serde_json::json!([
                        true, true, false, true, false, false, false, true, true, false, true,
                        false, true, false, true, false, false, true, true, false, true, false,
                        true, true
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/booleancardinalityconstraints_satisfiability.rs"]
mod tests;
