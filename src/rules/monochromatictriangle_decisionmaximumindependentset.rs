//! Reduction from MonochromaticTriangle to decision MaximumIndependentSet.
//!
//! For every triangle, one target vertex per 2-colouring of its three edges
//! that is not monochromatic (six per triangle). Two vertices are adjacent when
//! they belong to the same triangle or colour a shared edge differently. A
//! valid edge colouring is a consistent choice of one colouring per triangle,
//! so the bound is the number of triangles.

use crate::models::decision::Decision;
use crate::models::graph::{MaximumIndependentSet, MonochromaticTriangle};
use crate::reduction;
use crate::rules::conflict_graph::{
    DecisionMis, decision_mis, disagreeing_assignment_edges, selected_vertices,
    shared_resource_edges,
};
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::SimpleGraph;
use crate::types::One;

/// Result of reducing MonochromaticTriangle to decision MIS.
#[derive(Debug, Clone)]
pub struct ReductionMonoTriToDecisionMIS {
    target: DecisionMis,
    /// The `(edge, colour)` pairs fixed by each target vertex.
    colourings: Vec<Vec<(usize, bool)>>,
    num_edges: usize,
}

impl ReductionResult for ReductionMonoTriToDecisionMIS {
    type Source = MonochromaticTriangle<SimpleGraph>;
    type Target = DecisionMis;

    fn target_problem(&self) -> &Self::Target {
        &self.target
    }

    /// The selected triangle colourings agree on shared edges, so they combine
    /// into one edge colouring. Edges in no triangle are unconstrained and get
    /// colour false.
    fn extract_solution(
        &self,
        target_solution: &<Self::Target as crate::traits::Problem>::Solution,
    ) -> crate::rules::ExtractionResult<<Self::Source as crate::traits::Problem>::Solution> {
        crate::rules::traits::validate_target_witness(
            self.target_problem(),
            target_solution,
            |value| value.0,
            "target independent set does not colour every triangle",
        )?;
        let mut colouring = vec![false; self.num_edges];
        for piece in selected_vertices(target_solution) {
            for &(edge, colour) in &self.colourings[piece] {
                colouring[edge] = colour;
            }
        }
        Ok(colouring)
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionMonoTriToDecisionMIS {}

#[reduction(
    transform = {
        exact {
            num_vertices = "6 * num_triangles",
        },
        upper_bound {
            num_edges = "9 * num_triangles^2 + 6 * num_triangles",
        },
    }
)]
impl ReduceTo<Decision<MaximumIndependentSet<SimpleGraph, One>>>
    for MonochromaticTriangle<SimpleGraph>
{
    type Result = ReductionMonoTriToDecisionMIS;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut triangle_of = Vec::new();
        let mut colourings = Vec::new();
        for (triangle_index, triangle) in self.triangles().iter().enumerate() {
            // Masks 0 and 7 colour all three edges alike.
            for mask in 1..7usize {
                triangle_of.push(vec![triangle_index]);
                colourings.push(
                    triangle
                        .iter()
                        .enumerate()
                        .map(|(position, &edge)| (edge, mask >> position & 1 == 1))
                        .collect(),
                );
            }
        }
        let mut edges = shared_resource_edges(&triangle_of);
        edges.extend(disagreeing_assignment_edges(&colourings));
        let target = decision_mis::<Self>(colourings.len(), edges, self.num_triangles())?;
        Ok(ReductionMonoTriToDecisionMIS {
            target,
            colourings,
            num_edges: self.num_edges(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "monochromatictriangle_to_decisionmaximumindependentset",
        build: || {
            // Triangles {0,1,2} and {1,2,3} share the edge {1,2}.
            let source = MonochromaticTriangle::new(SimpleGraph::new(
                4,
                vec![(0, 1), (0, 2), (1, 2), (1, 3), (2, 3)],
            ));
            let mut target_config = vec![false; 12];
            for piece in [1, 11] {
                target_config[piece] = true;
            }
            crate::example_db::specs::rule_example_with_witness::<_, DecisionMis>(
                source,
                SolutionPair {
                    source_config: serde_json::json!([false, true, false, true, true]),
                    target_config: serde_json::json!(target_config),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/monochromatictriangle_decisionmaximumindependentset.rs"]
mod tests;
