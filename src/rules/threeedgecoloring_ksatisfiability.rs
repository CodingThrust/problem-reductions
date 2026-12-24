//! Reduction from Three-Edge-Coloring to 3-SAT.
//!
//! Variable `(edge, color)` allows an edge to use a color. Each edge needs an
//! allowed color, and two edges sharing an endpoint may not both allow the same
//! one. A vertex of degree four or more is infeasible and gives a fixed
//! contradiction, which keeps the size linear.

use crate::models::formula::{CNFClause, KSatisfiability};
use crate::models::graph::ThreeEdgeColoring;
use crate::reduction;
use crate::rules::sat_helpers::SatVariableAllocator;
use crate::rules::traits::{ReduceTo, ReductionResult};
use crate::topology::{Graph, SimpleGraph};
use crate::variant::K3;

/// Result of reducing Three-Edge-Coloring to 3-SAT.
///
/// Target variables `3 * edge + color` (from zero) come in triples per edge.
#[derive(Debug, Clone)]
pub struct ReductionThreeEdgeColoringTo3SAT {
    target: KSatisfiability<K3>,
}

impl ReductionResult for ReductionThreeEdgeColoringTo3SAT {
    type Source = ThreeEdgeColoring<SimpleGraph>;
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
            "target assignment does not satisfy the edge-coloring clauses",
        )?;
        // The edge clauses guarantee an allowed color; the smallest one is used.
        Ok(target_solution
            .chunks(3)
            .map(|allowed| {
                allowed
                    .iter()
                    .position(|&allowed| allowed)
                    .expect("a satisfied edge clause has a true literal")
            })
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionThreeEdgeColoringTo3SAT {}

// With degrees d <= 3 there are num_edges + 3 * sum(d * (d - 1) / 2) clauses,
// and d * (d - 1) / 2 <= d. A larger degree needs four edges and gives one
// variable and two clauses.
#[reduction(transform = upper_bound {
    num_vars = "3 * num_edges",
    num_clauses = "7 * num_edges",
    num_literals = "21 * num_edges",
})]
impl ReduceTo<KSatisfiability<K3>> for ThreeEdgeColoring<SimpleGraph> {
    type Result = ReductionThreeEdgeColoringTo3SAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut incident = vec![Vec::new(); self.num_vertices()];
        for (edge, (u, v)) in self.graph().edges().into_iter().enumerate() {
            incident[u].push(edge);
            incident[v].push(edge);
        }
        let (num_vars, clauses) = if incident.iter().any(|edges| edges.len() > 3) {
            (
                1,
                vec![CNFClause::new(vec![1; 3]), CNFClause::new(vec![-1; 3])],
            )
        } else {
            let mut variables = SatVariableAllocator::new("Three-Edge-Coloring to 3-SAT", 0)
                .map_err(Self::target_construction)?;
            let mut allowed = Vec::with_capacity(self.num_edges());
            for _ in 0..self.num_edges() {
                allowed.push(
                    variables
                        .allocate_many(3)
                        .map_err(Self::target_construction)?,
                );
            }
            let mut clauses: Vec<CNFClause> = allowed.iter().cloned().map(CNFClause::new).collect();
            for edges in &incident {
                for (position, &first) in edges.iter().enumerate() {
                    for &second in &edges[position + 1..] {
                        for (&a, &b) in allowed[first].iter().zip(&allowed[second]) {
                            clauses.push(CNFClause::new(vec![-a, -b, -b]));
                        }
                    }
                }
            }
            (variables.num_vars(), clauses)
        };
        let target =
            KSatisfiability::try_new(num_vars, clauses).map_err(Self::target_construction)?;
        Ok(ReductionThreeEdgeColoringTo3SAT { target })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "threeedgecoloring_to_ksatisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, KSatisfiability<K3>>(
                ThreeEdgeColoring::new(SimpleGraph::new(
                    6,
                    vec![
                        (0, 1),
                        (0, 2),
                        (1, 2),
                        (3, 4),
                        (3, 5),
                        (4, 5),
                        (0, 3),
                        (1, 4),
                    ],
                )),
                SolutionPair {
                    source_config: serde_json::json!([0, 1, 2, 0, 1, 2, 2, 1]),
                    target_config: serde_json::json!([
                        true, false, false, false, true, false, false, false, true, true, false,
                        false, false, true, false, false, false, true, false, false, true, false,
                        true, false
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/threeedgecoloring_ksatisfiability.rs"]
mod tests;
