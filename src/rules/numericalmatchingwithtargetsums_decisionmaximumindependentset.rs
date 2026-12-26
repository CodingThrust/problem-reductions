//! Reduction from NumericalMatchingWithTargetSums to decision MaximumIndependentSet.
//!
//! One target vertex per index triple `(i, j, k)` with `x_i + y_j = B_k`; two
//! triples are adjacent when they share an `x`, `y`, or target index. Matching
//! the pair sums to the target multiset assigns every target index to one pair,
//! so a solution is m pairwise disjoint triples and the bound is m.

use crate::models::decision::Decision;
use crate::models::graph::MaximumIndependentSet;
use crate::models::misc::NumericalMatchingWithTargetSums;
use crate::reduction;
use crate::rules::conflict_graph::{
    DecisionMis, decision_mis, selected_vertices, shared_resource_edges,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::types::One;

/// Result of reducing NumericalMatchingWithTargetSums to decision MIS.
#[derive(Debug, Clone)]
pub struct ReductionNMTSToDecisionMIS {
    target: DecisionMis,
    /// The `(i, j)` pair of each target vertex.
    pairs: Vec<(usize, usize)>,
}

impl ReductionResult for ReductionNMTSToDecisionMIS {
    type Source = NumericalMatchingWithTargetSums;
    type Target = DecisionMis;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The selected triples use every `x` index exactly once; `x_i` is paired
    /// with the `y_j` of its triple.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target independent set does not match every element",
        )?;
        let mut matching: Vec<(usize, usize)> = selected_vertices(target_solution)
            .map(|piece| self.pairs[piece])
            .collect();
        matching.sort_unstable();
        Ok(matching.into_iter().map(|(_, j)| j).collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionNMTSToDecisionMIS {}

#[reduction(
    transform = upper_bound {
        num_vertices = "num_pairs^3",
        num_edges = "3 * num_pairs^5 / 2",
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>>
    for NumericalMatchingWithTargetSums
{
    type Result = ReductionNMTSToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let m = self.num_pairs();
        let mut pairs = Vec::new();
        // Resources: x index i, y index m + j, target index 2m + k.
        let mut triples = Vec::new();
        for (i, &x) in self.sizes_x().iter().enumerate() {
            for (j, &y) in self.sizes_y().iter().enumerate() {
                let sum = i128::from(x) + i128::from(y);
                for (k, &target) in self.targets().iter().enumerate() {
                    if sum == i128::from(target) {
                        pairs.push((i, j));
                        triples.push(vec![i, m + j, 2 * m + k]);
                    }
                }
            }
        }
        let edges = shared_resource_edges(&triples);
        let target = decision_mis::<Self>(triples.len(), edges, m)?;
        Ok(ReductionNMTSToDecisionMIS { target, pairs })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "numericalmatchingwithtargetsums_to_decisionmaximumindependentset",
        build: || {
            // Seven feasible triples; (0,1,0), (1,2,2), (2,0,1) is one disjoint choice.
            let source =
                NumericalMatchingWithTargetSums::new(vec![1, 2, 3], vec![1, 2, 3], vec![3, 4, 5]);
            crate::example_db::specs::rule_example_with_witness::<_, DecisionMis>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([1, 2, 0]),
                    target_config: serde_json::json!([
                        true, false, false, false, true, true, false
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/numericalmatchingwithtargetsums_decisionmaximumindependentset.rs"]
mod tests;
