//! Reduction from One-in-Three Satisfiability to 3-SAT.
//!
//! Each source clause `(a, b, c)` is kept, which forces at least one true
//! position, and every pair of positions is forbidden from being true together:
//! `(¬a ∨ ¬b)`, `(¬a ∨ ¬c)`, `(¬b ∨ ¬c)`. A pair clause repeats its last literal
//! to reach width three, which changes no truth value and adds no variable.

use crate::models::formula::{CNFClause, KSatisfiability, OneInThreeSatisfiability};
use crate::reduction;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::variant::K3;

/// Result of reducing One-in-Three Satisfiability to 3-SAT.
#[derive(Debug, Clone)]
pub struct ReductionOneInThreeSATTo3SAT {
    target: KSatisfiability<K3>,
}

impl ReductionResult for ReductionOneInThreeSATTo3SAT {
    type Source = OneInThreeSatisfiability;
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
            "target assignment does not satisfy the exactly-one clauses",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionOneInThreeSATTo3SAT {}

#[reduction(transform = exact {
    num_vars = "num_vars",
    num_clauses = "4 * num_clauses",
    num_literals = "12 * num_clauses",
})]
impl ReduceTo<KSatisfiability<K3>> for OneInThreeSatisfiability {
    type Result = ReductionOneInThreeSATTo3SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let not_both = |a: i64, b: i64| CNFClause::new(vec![-a, -b, -b]);
        let clauses = self
            .clauses()
            .iter()
            .flat_map(|clause| {
                let (a, b, c) = (clause.literals[0], clause.literals[1], clause.literals[2]);
                [
                    clause.clone(),
                    not_both(a, b),
                    not_both(a, c),
                    not_both(b, c),
                ]
            })
            .collect();
        let target = KSatisfiability::<K3>::try_new(self.num_vars(), clauses)
            .map_err(<Self as ReduceTo<KSatisfiability<K3>>>::target_construction)?;
        Ok(ReductionOneInThreeSATTo3SAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "oneinthreesatisfiability_to_ksatisfiability",
        build: || {
            let assignment = serde_json::json!([true, false, false, true]);
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K3>>(
                OneInThreeSatisfiability::new(
                    4,
                    vec![
                        CNFClause::new(vec![1, 2, 3]),
                        CNFClause::new(vec![-1, 3, 4]),
                        CNFClause::new(vec![2, -3, -4]),
                    ],
                ),
                SolutionPair {
                    source_config: assignment.clone(),
                    target_config: assignment,
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/oneinthreesatisfiability_ksatisfiability.rs"]
mod tests;
