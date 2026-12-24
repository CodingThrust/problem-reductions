//! Reduction from Non-Tautology to Satisfiability via negation.
//!
//! By De Morgan's law, a DNF formula is false exactly when the CNF formula with
//! every literal negated is true. This reverses the Satisfiability to
//! Non-Tautology rule.

use crate::models::formula::{CNFClause, NonTautology, Satisfiability};
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Result of reducing Non-Tautology to Satisfiability.
#[derive(Debug, Clone)]
pub struct ReductionNonTautologyToSAT {
    target: Satisfiability,
}

impl ReductionResult for ReductionNonTautologyToSAT {
    type Source = NonTautology;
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
            "target assignment does not falsify every disjunct",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionNonTautologyToSAT {}

#[reduction(transform = exact {
    num_vars = "num_vars",
    num_clauses = "num_disjuncts",
    num_literals = "num_literals",
})]
impl ReduceTo<Satisfiability> for NonTautology {
    type Result = ReductionNonTautologyToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let clauses = self
            .disjuncts()
            .iter()
            .map(|disjunct| CNFClause::new(disjunct.iter().map(|&literal| -literal).collect()))
            .collect();
        let target =
            Satisfiability::try_new(self.num_vars(), clauses).map_err(Self::target_construction)?;
        Ok(ReductionNonTautologyToSAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "nontautology_to_satisfiability",
        build: || {
            let assignment = serde_json::json!([true, false, true]);
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                NonTautology::new(3, vec![vec![1, 2], vec![-1, 3], vec![-2, -3]])
                    .expect("canonical non-tautology instance must be valid"),
                SolutionPair {
                    source_config: assignment.clone(),
                    target_config: assignment,
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/nontautology_satisfiability.rs"]
mod tests;
