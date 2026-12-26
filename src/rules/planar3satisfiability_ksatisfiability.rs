//! Reduction from Planar 3-Satisfiability to 3-Satisfiability.
//!
//! Planar 3-SAT restricts the incidence graph of a 3-CNF formula, so every instance is
//! already a 3-SAT instance with the same variables and clauses.

use crate::models::formula::{KSatisfiability, Planar3Satisfiability};
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::variant::K3;

/// Result of reducing Planar3Satisfiability to KSatisfiability/K3.
#[derive(Debug, Clone)]
pub struct ReductionPlanar3SatisfiabilityToKSatisfiability {
    target: KSatisfiability<K3>,
}

impl ReductionResult for ReductionPlanar3SatisfiabilityToKSatisfiability {
    type Source = Planar3Satisfiability;
    type Target = KSatisfiability<K3>;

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
            "target assignment is not satisfying",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionPlanar3SatisfiabilityToKSatisfiability {}

#[reduction(
    transform = exact {
        num_clauses = "num_clauses",
        num_vars = "num_vars",
        num_literals = "3 * num_clauses",
    }
)]
impl ReduceTo<KSatisfiability<K3>> for Planar3Satisfiability {
    type Result = ReductionPlanar3SatisfiabilityToKSatisfiability;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let target = KSatisfiability::try_new(self.num_vars(), self.clauses().to_vec())
            .map_err(<Self as ReduceTo<KSatisfiability<K3>>>::target_construction)?;
        Ok(ReductionPlanar3SatisfiabilityToKSatisfiability { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;
    use crate::models::formula::CNFClause;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "planar3satisfiability_to_ksatisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K3>>(
                Planar3Satisfiability::new(
                    3,
                    vec![
                        CNFClause::new(vec![1, 2, 3]),
                        CNFClause::new(vec![-1, -2, 3]),
                        CNFClause::new(vec![1, -2, -3]),
                    ],
                ),
                SolutionPair {
                    source_config: serde_json::json!(vec![true, false, true]),
                    target_config: serde_json::json!(vec![true, false, true]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/planar3satisfiability_ksatisfiability.rs"]
mod tests;
