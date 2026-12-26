//! Reduction from Binary Constraint Satisfaction with at most three values per
//! variable to 3-SAT.
//!
//! These are the clauses of the reduction to Satisfiability. A shorter clause
//! repeats its last literal to reach width three, which changes no truth value.

use crate::models::formula::{CNFClause, KSatisfiability};
use crate::models::misc::BinaryConstraintSatisfaction;
use crate::reduction;
use crate::rules::binaryconstraintsatisfaction_satisfiability::{
    allowed_value_clauses, smallest_allowed_values,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::variant::K3;

/// Result of reducing Binary Constraint Satisfaction with K3 to 3-SAT.
#[derive(Debug, Clone)]
pub struct ReductionBinaryCSPTo3SAT {
    target: KSatisfiability<K3>,
    domain_sizes: Vec<usize>,
}

impl ReductionResult for ReductionBinaryCSPTo3SAT {
    type Source = BinaryConstraintSatisfaction<K3>;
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
            "target assignment does not allow a value choice without conflicts",
        )?;
        Ok(smallest_allowed_values(&self.domain_sizes, target_solution))
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionBinaryCSPTo3SAT {}

#[reduction(transform = exact {
    num_vars = "num_values",
    num_clauses = "num_variables + num_conflicts",
    num_literals = "3 * num_variables + 3 * num_conflicts",
})]
impl ReduceTo<KSatisfiability<K3>> for BinaryConstraintSatisfaction<K3> {
    type Result = ReductionBinaryCSPTo3SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let clauses = allowed_value_clauses(self)
            .map_err(Self::target_construction)?
            .into_iter()
            .map(|mut literals| {
                let last = *literals.last().expect("domains are nonempty");
                literals.resize(3, last);
                CNFClause::new(literals)
            })
            .collect();
        let target = KSatisfiability::try_new(self.num_values(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionBinaryCSPTo3SAT {
            target,
            domain_sizes: self.domain_sizes().to_vec(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "binaryconstraintsatisfaction_k3_to_ksatisfiability_k3",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K3>>(
                BinaryConstraintSatisfaction::<K3>::new(
                    vec![2, 3, 1],
                    vec![(0, 0, 1, 0), (0, 1, 1, 1), (1, 0, 2, 0), (1, 2, 2, 0)],
                ),
                SolutionPair {
                    source_config: serde_json::json!([0, 1, 0]),
                    target_config: serde_json::json!([true, false, false, true, false, true]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/binaryconstraintsatisfaction_ksatisfiability_k3.rs"]
mod tests;
