//! Reduction from Kernel to Satisfiability.
//!
//! One variable `x_v` per vertex states that `v` is selected. Each arc `(u, v)`
//! gives the independence clause `(¬x_u ∨ ¬x_v)`, and each vertex `u` gives the
//! absorption clause `x_u ∨ ⋁_{(u,v) ∈ A} x_v`. Satisfying assignments are
//! exactly the indicator vectors of kernels.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::graph::Kernel;
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Result of reducing Kernel to Satisfiability.
#[derive(Debug, Clone)]
pub struct ReductionKernelToSAT {
    target: Satisfiability,
}

impl ReductionResult for ReductionKernelToSAT {
    type Source = Kernel;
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
            "target assignment does not satisfy the kernel clauses",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionKernelToSAT {}

#[reduction(transform = exact {
    num_vars = "num_vertices",
    num_clauses = "num_vertices + num_arcs",
    num_literals = "num_vertices + 3 * num_arcs",
})]
impl ReduceTo<Satisfiability> for Kernel {
    type Result = ReductionKernelToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let selected = SatVariableAllocator::new("Kernel -> Satisfiability", 0)
            .and_then(|mut variables| variables.allocate_many(self.num_vertices()))
            .map_err(<Self as ReduceTo<Satisfiability>>::target_construction)?;

        let mut clauses = Vec::new();
        let mut absorption: Vec<Vec<i64>> = selected.iter().map(|&x| vec![x]).collect();
        for (u, v) in self.graph().arcs() {
            clauses.push(CNFClause::new(vec![-selected[u], -selected[v]]));
            absorption[u].push(selected[v]);
        }
        clauses.extend(absorption.into_iter().map(CNFClause::new));

        let target = Satisfiability::try_new(self.num_vertices(), clauses)
            .map_err(<Self as ReduceTo<Satisfiability>>::target_construction)?;
        Ok(ReductionKernelToSAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;
    use crate::topology::SimpleDigraph;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "kernel_to_satisfiability",
        build: || {
            let kernel = serde_json::json!([true, false, false, true, false]);
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                Kernel::new(SimpleDigraph::new(
                    5,
                    vec![(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (4, 0), (4, 1)],
                )),
                SolutionPair {
                    source_config: kernel.clone(),
                    target_config: kernel,
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/kernel_satisfiability.rs"]
mod tests;
