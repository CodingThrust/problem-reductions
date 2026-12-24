//! Reduction from Maximum 2-Satisfiability to MaximumIndependentSet.
//!
//! Each clause contributes its two literal occurrences as an edge, and complementary
//! occurrences are adjacent. An independent set selects one true literal from each
//! clause it meets, so its maximum size is the maximum number of satisfied clauses.

use crate::models::formula::Maximum2Satisfiability;
use crate::models::graph::MaximumIndependentSet;
use crate::reduction;
use crate::rules::sat_maximumindependentset::{
    BoolVar, assignment_from_selected_literals, literal_conflict_mis,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::types::One;

/// Result of reducing Maximum2Satisfiability to MaximumIndependentSet.
#[derive(Debug, Clone)]
pub struct ReductionMaximum2SatisfiabilityToMIS {
    target: MaximumIndependentSet<SimpleGraph, One>,
    literals: Vec<BoolVar>,
    num_vars: usize,
}

impl ReductionResult for ReductionMaximum2SatisfiabilityToMIS {
    type Source = Maximum2Satisfiability;
    type Target = MaximumIndependentSet<SimpleGraph, One>;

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
            |value| value.0.is_some(),
            "target selection is not an independent set",
        )?;
        Ok(assignment_from_selected_literals(
            self.num_vars,
            &self.literals,
            target_solution,
        ))
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionMaximum2SatisfiabilityToMIS {}

// With p positive and 2m - p negative occurrences there are at most p(2m - p) <= m^2
// complementary pairs, plus one edge per clause.
#[reduction(
    transform = {
        exact { num_vertices = "2 * num_clauses" },
        upper_bound { num_edges = "num_clauses^2 + num_clauses" },
    }
)]
impl ReduceTo<MaximumIndependentSet<SimpleGraph, One>> for Maximum2Satisfiability {
    type Result = ReductionMaximum2SatisfiabilityToMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let (literals, target) = literal_conflict_mis(self.clauses());
        Ok(ReductionMaximum2SatisfiabilityToMIS {
            target,
            literals,
            num_vars: self.num_vars(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;
    use crate::models::formula::CNFClause;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "maximum2satisfiability_to_maximumindependentset",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<
                _,
                MaximumIndependentSet<SimpleGraph, One>,
            >(
                Maximum2Satisfiability::new(
                    2,
                    vec![
                        CNFClause::new(vec![1, 2]),
                        CNFClause::new(vec![1, -2]),
                        CNFClause::new(vec![-1, 2]),
                        CNFClause::new(vec![-1, -2]),
                    ],
                ),
                SolutionPair {
                    source_config: serde_json::json!(vec![true, true]),
                    target_config: serde_json::json!(vec![
                        true, false, true, false, false, true, false, false
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/maximum2satisfiability_maximumindependentset.rs"]
mod tests;
