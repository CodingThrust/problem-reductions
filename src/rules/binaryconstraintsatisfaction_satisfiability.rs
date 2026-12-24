//! Reduction from Binary Constraint Satisfaction to Satisfiability.
//!
//! Variable `x_{i,a}` allows value `a` for variable `i`. Every variable needs an
//! allowed value, and a conflict may not have both of its values allowed. A
//! variable may have several allowed values, any of which is valid.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::misc::BinaryConstraintSatisfaction;
use crate::reduction;
use crate::registry::ConstructionError;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::variant::{KN, KValue};

/// One clause per variable listing its allowed values, then one clause per
/// conflict, over one target variable per domain value.
pub(crate) fn allowed_value_clauses<K: KValue>(
    source: &BinaryConstraintSatisfaction<K>,
) -> Result<Vec<Vec<i64>>, ConstructionError> {
    let mut variables = SatVariableAllocator::new("Binary Constraint Satisfaction to SAT", 0)?;
    let allowed = source
        .domain_sizes()
        .iter()
        .map(|&size| variables.allocate_many(size))
        .collect::<Result<Vec<_>, _>>()?;
    let excluded = source
        .conflicts()
        .iter()
        .map(|&(i, a, j, b)| vec![-allowed[i][a], -allowed[j][b]])
        .collect::<Vec<_>>();
    Ok(allowed.into_iter().chain(excluded).collect())
}

/// The smallest allowed value of each variable in a satisfying assignment.
pub(crate) fn smallest_allowed_values(domain_sizes: &[usize], assignment: &[bool]) -> Vec<usize> {
    let mut remaining = assignment;
    domain_sizes
        .iter()
        .map(|&size| {
            let (allowed, rest) = remaining.split_at(size);
            remaining = rest;
            allowed
                .iter()
                .position(|&value| value)
                .expect("a satisfied domain clause has a true literal")
        })
        .collect()
}

/// Result of reducing Binary Constraint Satisfaction to Satisfiability.
#[derive(Debug, Clone)]
pub struct ReductionBinaryCSPToSAT {
    target: Satisfiability,
    domain_sizes: Vec<usize>,
}

impl ReductionResult for ReductionBinaryCSPToSAT {
    type Source = BinaryConstraintSatisfaction<KN>;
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
            "target assignment does not allow a value choice without conflicts",
        )?;
        Ok(smallest_allowed_values(&self.domain_sizes, target_solution))
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionBinaryCSPToSAT {}

#[reduction(transform = exact {
    num_vars = "num_values",
    num_clauses = "num_variables + num_conflicts",
    num_literals = "num_values + 2 * num_conflicts",
})]
impl ReduceTo<Satisfiability> for BinaryConstraintSatisfaction<KN> {
    type Result = ReductionBinaryCSPToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let clauses = allowed_value_clauses(self).map_err(Self::target_construction)?;
        let clauses = clauses.into_iter().map(CNFClause::new).collect();
        let target = Satisfiability::try_new(self.num_values(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionBinaryCSPToSAT {
            target,
            domain_sizes: self.domain_sizes().to_vec(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "binaryconstraintsatisfaction_to_satisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                BinaryConstraintSatisfaction::<KN>::new(
                    vec![2, 4, 3],
                    vec![
                        (0, 0, 1, 0),
                        (0, 0, 1, 1),
                        (1, 2, 2, 0),
                        (1, 2, 2, 2),
                        (0, 0, 2, 1),
                    ],
                ),
                SolutionPair {
                    source_config: serde_json::json!([0, 3, 0]),
                    target_config: serde_json::json!([
                        true, false, false, false, false, true, true, false, false
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/binaryconstraintsatisfaction_satisfiability.rs"]
mod tests;
