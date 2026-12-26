//! Reduction from Monochromatic Triangle to 3-SAT.
//!
//! An edge's variable is its color. Each triangle gives the clause of its three
//! edge literals and the clause of their negations, which exclude exactly the
//! two monochromatic colorings.

use crate::models::formula::{CNFClause, KSatisfiability};
use crate::models::graph::MonochromaticTriangle;
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::variant::K3;

/// Result of reducing Monochromatic Triangle to 3-SAT.
#[derive(Debug, Clone)]
pub struct ReductionMonochromaticTriangleTo3SAT {
    target: KSatisfiability<K3>,
}

impl ReductionResult for ReductionMonochromaticTriangleTo3SAT {
    type Source = MonochromaticTriangle<SimpleGraph>;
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
            "target assignment leaves a monochromatic triangle",
        )?;
        Ok(target_solution.clone())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionMonochromaticTriangleTo3SAT {}

#[reduction(transform = exact {
    num_vars = "num_edges",
    num_clauses = "2 * num_triangles",
    num_literals = "6 * num_triangles",
})]
impl ReduceTo<KSatisfiability<K3>> for MonochromaticTriangle<SimpleGraph> {
    type Result = ReductionMonochromaticTriangleTo3SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let construction = <Self as ReduceTo<KSatisfiability<K3>>>::target_construction;
        let color = SatVariableAllocator::new("Monochromatic Triangle to 3-SAT", 0)
            .and_then(|mut variables| variables.allocate_many(self.num_edges()))
            .map_err(construction)?;
        let mut clauses = Vec::with_capacity(2 * self.num_triangles());
        for triangle in self.triangles() {
            clauses.push(CNFClause::new(triangle.map(|edge| color[edge]).to_vec()));
            clauses.push(CNFClause::new(triangle.map(|edge| -color[edge]).to_vec()));
        }
        let target = KSatisfiability::try_new(self.num_edges(), clauses).map_err(construction)?;
        Ok(ReductionMonochromaticTriangleTo3SAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "monochromatictriangle_to_ksatisfiability",
        build: || {
            let colors = serde_json::json!([false, false, true, true, false, true]);
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K3>>(
                MonochromaticTriangle::new(SimpleGraph::complete(4)),
                SolutionPair {
                    source_config: colors.clone(),
                    target_config: colors,
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/monochromatictriangle_ksatisfiability.rs"]
mod tests;
