//! Reduction from Exact Cover by 3-Sets to Satisfiability.
//!
//! One variable per subset states that it is selected. Each universe element
//! contributes one clause requiring some incident subset and a sequential
//! counter forbidding two of them. An element in no subset gives an empty,
//! hence false, clause.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::set::ExactCoverBy3Sets;
use crate::reduction;
use crate::rules::sat_helpers::{SatVariableAllocator, at_most_one};
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Result of reducing Exact Cover by 3-Sets to Satisfiability.
///
/// The first `num_subsets` target variables are the subset selections; the
/// counter variables follow.
#[derive(Debug, Clone)]
pub struct ReductionX3CToSAT {
    target: Satisfiability,
    num_subsets: usize,
}

impl ReductionResult for ReductionX3CToSAT {
    type Source = ExactCoverBy3Sets;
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
        Ok(target_solution[..self.num_subsets].to_vec())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionX3CToSAT {}

// The element degrees d sum to 3 * num_subsets. An element adds at most d
// counter variables and 3d binary counter clauses besides its d-literal clause.
#[reduction(transform = upper_bound {
    num_vars = "4 * num_subsets",
    num_clauses = "universe_size + 9 * num_subsets",
    num_literals = "21 * num_subsets",
})]
impl ReduceTo<Satisfiability> for ExactCoverBy3Sets {
    type Result = ReductionX3CToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let construction = <Self as ReduceTo<Satisfiability>>::target_construction;
        let mut variables = SatVariableAllocator::new("ExactCoverBy3Sets -> Satisfiability", 0)
            .map_err(construction)?;
        let selected = variables
            .allocate_many(self.num_subsets())
            .map_err(construction)?;

        let mut incident = vec![Vec::new(); self.universe_size()];
        for (subset, &variable) in self.subsets().iter().zip(&selected) {
            for &element in subset {
                incident[element].push(variable);
            }
        }

        let mut clauses = Vec::new();
        for literals in incident {
            let counter = at_most_one(&literals, &mut variables).map_err(construction)?;
            clauses.push(CNFClause::new(literals));
            clauses.extend(counter);
        }

        let target =
            Satisfiability::try_new(variables.num_vars(), clauses).map_err(construction)?;
        Ok(ReductionX3CToSAT {
            target,
            num_subsets: self.num_subsets(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "exactcoverby3sets_to_satisfiability",
        build: || {
            // Element 0 lies in three subsets; its counter variables come first.
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                ExactCoverBy3Sets::new(6, vec![[0, 1, 2], [3, 4, 5], [0, 3, 4], [0, 1, 5]]),
                SolutionPair {
                    source_config: serde_json::json!([true, true, false, false]),
                    target_config: serde_json::json!([
                        true, true, false, false, true, true, true, true, true, true
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/exactcoverby3sets_satisfiability.rs"]
mod tests;
