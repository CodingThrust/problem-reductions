//! Reduction from Generalized Exact Cover to Satisfiability.
//!
//! One variable per row states that it is selected. Every column gets a
//! sequential counter forbidding two selected rows that cover it, and every
//! primary column also gets a clause requiring one. A primary column in no row
//! gives an empty, hence false, clause.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::set::GeneralizedExactCover;
use crate::reduction;
use crate::rules::sat_helpers::{SatVariableAllocator, at_most_one};
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Result of reducing Generalized Exact Cover to Satisfiability.
///
/// The first `num_rows` target variables are the row selections; the counter
/// variables follow.
#[derive(Debug, Clone)]
pub struct ReductionGeneralizedExactCoverToSAT {
    target: Satisfiability,
    num_rows: usize,
}

impl ReductionResult for ReductionGeneralizedExactCoverToSAT {
    type Source = GeneralizedExactCover;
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
            "target assignment does not satisfy the exact-cover clauses",
        )?;
        Ok(target_solution[..self.num_rows].to_vec())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionGeneralizedExactCoverToSAT {}

// The column degrees d sum to num_entries. A column adds at most d counter
// variables and 3d binary counter clauses, and a primary one a d-literal clause.
#[reduction(transform = upper_bound {
    num_vars = "num_rows + num_entries",
    num_clauses = "num_primary_columns + 3 * num_entries",
    num_literals = "7 * num_entries",
})]
impl ReduceTo<Satisfiability> for GeneralizedExactCover {
    type Result = ReductionGeneralizedExactCoverToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut variables = SatVariableAllocator::new("Generalized Exact Cover to SAT", 0)
            .map_err(Self::target_construction)?;
        let selected = variables
            .allocate_many(self.num_rows())
            .map_err(Self::target_construction)?;

        let num_columns = self.num_primary_columns() + self.num_secondary_columns();
        let mut covering = vec![Vec::new(); num_columns];
        for (row, &variable) in self.rows().iter().zip(&selected) {
            for &column in row {
                covering[column].push(variable);
            }
        }

        let mut clauses = Vec::new();
        for (column, literals) in covering.into_iter().enumerate() {
            let counter =
                at_most_one(&literals, &mut variables).map_err(Self::target_construction)?;
            if column < self.num_primary_columns() {
                clauses.push(CNFClause::new(literals));
            }
            clauses.extend(counter);
        }

        let target = Satisfiability::try_new(variables.num_vars(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionGeneralizedExactCoverToSAT {
            target,
            num_rows: self.num_rows(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "generalizedexactcover_to_satisfiability",
        build: || {
            // Rows 0 and 1 are selected; the counter variables follow in column order.
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                GeneralizedExactCover::new(
                    3,
                    1,
                    vec![vec![0, 3], vec![1, 2], vec![0, 1], vec![2, 3], vec![1]],
                ),
                SolutionPair {
                    source_config: serde_json::json!([true, true, false, false, false]),
                    target_config: serde_json::json!([
                        true, true, false, false, false, true, true, true, true, true
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/generalizedexactcover_satisfiability.rs"]
mod tests;
