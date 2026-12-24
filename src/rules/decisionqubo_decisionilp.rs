//! Reduction from decision QUBO to binary decision ILP.
//!
//! Uses the McCormick linearization of [`super::qubo_ilp`]. Every feasible ILP point
//! has the QUBO's objective value, so the bound carries over unchanged. A QUBO whose
//! positive or negative coefficients sum past `i64` is rejected, so the two sides
//! never disagree on which assignments overflow.

use crate::models::algebraic::{ILP, QUBO};
use crate::models::decision::Decision;
use crate::rules::qubo_ilp::linearize_qubo;
use crate::rules::{ReduceTo, ReductionError, ReductionResult};

/// The first ILP variables are the QUBO variables; the rest are their products.
#[derive(Debug, Clone)]
pub struct ReductionDecisionQUBOToDecisionILP {
    target: Decision<ILP<bool>>,
    num_original: usize,
}

impl ReductionResult for ReductionDecisionQUBOToDecisionILP {
    type Source = Decision<QUBO<i64>>;
    type Target = Decision<ILP<bool>>;

    fn target_problem(&self) -> &Decision<ILP<bool>> {
        &self.target
    }

    fn extract_solution(&self, solution: &Vec<i64>) -> crate::rules::ExtractionResult<Vec<bool>> {
        crate::rules::traits::validate_target_witness(
            &self.target,
            solution,
            |value| value.0,
            "target assignment is infeasible or misses the objective bound",
        )?;
        Ok(solution[..self.num_original]
            .iter()
            .map(|&value| value == 1)
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionDecisionQUBOToDecisionILP {}

#[crate::reduction(transform = exact {
    max_constraint_magnitude_bits = "1",
    num_vars = "num_vars + num_quadratic_terms",
    num_constraints = "3 * num_quadratic_terms",
    num_nonzeros = "7 * num_quadratic_terms",
})]
impl ReduceTo<Decision<ILP<bool>>> for Decision<QUBO<i64>> {
    type Result = ReductionDecisionQUBOToDecisionILP;

    fn reduce_to(&self) -> Result<Self::Result, ReductionError> {
        let target = linearize_qubo::<Self, Decision<ILP<bool>>, _>(self.inner())?;
        Ok(ReductionDecisionQUBOToDecisionILP {
            target: Decision::new(target, *self.bound()),
            num_original: self.inner().num_vars(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    vec![crate::example_db::specs::RuleExampleSpec {
        id: "decision_qubo_to_decision_ilp",
        build: || {
            // x = (1, 0, 1) attains the bound; the products x0 x1 and x1 x2 are zero.
            crate::example_db::specs::rule_example_with_witness::<_, Decision<ILP<bool>>>(
                Decision::new(
                    QUBO::from_matrix(vec![vec![-1, 2, 0], vec![0, -1, 2], vec![0, 0, -1]])
                        .unwrap(),
                    -2,
                ),
                crate::export::SolutionPair {
                    source_config: serde_json::json!([true, false, true]),
                    target_config: serde_json::json!([1, 0, 1, 0, 0]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/decisionqubo_decisionilp.rs"]
mod tests;
