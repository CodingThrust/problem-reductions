//! Reduction from Binary Constraint Satisfaction with at most two values per
//! variable to 2-SAT.
//!
//! A target variable is true when its source variable has value 1. A conflict
//! `(i, a, j, b)` becomes "`i` differs from `a` or `j` differs from `b`", and a
//! variable with a single value is fixed to 0.

use crate::models::formula::{CNFClause, KSatisfiability};
use crate::models::misc::BinaryConstraintSatisfaction;
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::variant::K2;

/// Result of reducing Binary Constraint Satisfaction with K2 to 2-SAT.
#[derive(Debug, Clone)]
pub struct ReductionBinaryCSPTo2SAT {
    target: KSatisfiability<K2>,
}

impl ReductionResult for ReductionBinaryCSPTo2SAT {
    type Source = BinaryConstraintSatisfaction<K2>;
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
            "target assignment violates a conflict or a single-value domain",
        )?;
        Ok(target_solution
            .iter()
            .map(|&bit| usize::from(bit))
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionBinaryCSPTo2SAT {}

// One clause per conflict and one per single-value domain.
#[reduction(transform = {
    exact { num_vars = "num_variables" },
    upper_bound {
        num_clauses = "num_variables + num_conflicts",
        num_literals = "2 * num_variables + 2 * num_conflicts",
    },
})]
impl ReduceTo<KSatisfiability<K2>> for BinaryConstraintSatisfaction<K2> {
    type Result = ReductionBinaryCSPTo2SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let is_one = SatVariableAllocator::new("Binary Constraint Satisfaction to 2-SAT", 0)
            .and_then(|mut variables| variables.allocate_many(self.num_variables()))
            .map_err(Self::target_construction)?;
        let differs = |variable: usize, value: usize| {
            if value == 0 {
                is_one[variable]
            } else {
                -is_one[variable]
            }
        };
        let fixed = self
            .domain_sizes()
            .iter()
            .zip(&is_one)
            .filter(|(size, _)| **size == 1)
            .map(|(_, &variable)| CNFClause::new(vec![-variable, -variable]));
        let separated = self
            .conflicts()
            .iter()
            .map(|&(i, a, j, b)| CNFClause::new(vec![differs(i, a), differs(j, b)]));
        let clauses = fixed.chain(separated).collect();
        let target = KSatisfiability::try_new(self.num_variables(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionBinaryCSPTo2SAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "binaryconstraintsatisfaction_k2_to_ksatisfiability_k2",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K2>>(
                BinaryConstraintSatisfaction::<K2>::new(
                    vec![2, 1, 2],
                    vec![(0, 0, 1, 0), (0, 1, 2, 1)],
                ),
                SolutionPair {
                    source_config: serde_json::json!([1, 0, 0]),
                    target_config: serde_json::json!([true, false, false]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/binaryconstraintsatisfaction_ksatisfiability_k2.rs"]
mod tests;
