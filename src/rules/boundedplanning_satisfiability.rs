//! Reduction from Bounded Planning to Satisfiability.
//!
//! Variables say which facts hold before each step and at the end, and which
//! action each step takes. Clauses state preconditions and effects, a sequential
//! counter allows at most one action per step, and frame clauses let a fact change
//! only through an action that adds or deletes it.

use crate::models::formula::{CNFClause, Satisfiability};
use crate::models::misc::BoundedPlanning;
use crate::reduction;
use crate::rules::sat_helpers::{SatVariableAllocator, at_most_one};
use crate::rules::traits::{ReduceTo, ReductionResult};

/// Result of reducing Bounded Planning to Satisfiability.
///
/// The target variables are the facts of the `horizon + 1` states, then the
/// actions of the `horizon` steps, then the counter variables.
#[derive(Debug, Clone)]
pub struct ReductionBoundedPlanningToSAT {
    target: Satisfiability,
    horizon: usize,
    num_actions: usize,
    num_fact_variables: usize,
}

impl ReductionResult for ReductionBoundedPlanningToSAT {
    type Source = BoundedPlanning;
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
            "target assignment does not satisfy the planning clauses",
        )?;
        let selected = &target_solution[self.num_fact_variables..];
        Ok((0..self.horizon)
            .map(|step| {
                let first = step * self.num_actions;
                selected[first..first + self.num_actions]
                    .iter()
                    .position(|&selected| selected)
            })
            .collect())
    }
}

#[crate::aggregate_reduction(identity)]
impl crate::rules::AggregateReductionResult for ReductionBoundedPlanningToSAT {}

// A step has one clause per action fact, at most 3 * num_actions counter clauses
// and two frame clauses per fact. The frame clauses have 4 * num_facts literals
// and one more per effect.
#[reduction(transform = upper_bound {
    num_vars = "num_facts * (horizon + 1) + 2 * num_actions * horizon",
    num_clauses = "num_facts + num_goal_facts + horizon * (num_action_facts + 3 * num_actions + 2 * num_facts)",
    num_literals = "num_facts + num_goal_facts + horizon * (3 * num_action_facts + 6 * num_actions + 4 * num_facts)",
})]
impl ReduceTo<Satisfiability> for BoundedPlanning {
    type Result = ReductionBoundedPlanningToSAT;

    fn reduce_to(&self) -> Result<Self::Result, crate::rules::ReductionError> {
        let mut variables = SatVariableAllocator::new("Bounded Planning to SAT", 0)
            .map_err(Self::target_construction)?;
        let mut layers = |count: usize, width: usize| {
            (0..count)
                .map(|_| variables.allocate_many(width))
                .collect::<Result<Vec<_>, _>>()
                .map_err(Self::target_construction)
        };
        let states = layers(self.horizon() + 1, self.num_facts())?;
        let steps = layers(self.horizon(), self.num_actions())?;

        // The actions adding and deleting each fact.
        let mut adders = vec![Vec::new(); self.num_facts()];
        let mut deleters = vec![Vec::new(); self.num_facts()];
        for (action, (_, added, deleted)) in self.actions().enumerate() {
            added.iter().for_each(|&fact| adders[fact].push(action));
            deleted.iter().for_each(|&fact| deleters[fact].push(action));
        }

        let mut clauses: Vec<CNFClause> = states[0]
            .iter()
            .enumerate()
            .map(|(fact, &holds)| {
                let initially = self.initial_state().binary_search(&fact).is_ok();
                CNFClause::new(vec![if initially { holds } else { -holds }])
            })
            .collect();
        for (actions, state) in steps.iter().zip(states.windows(2)) {
            let (before, after) = (&state[0], &state[1]);
            for (&action, (needed, added, deleted)) in actions.iter().zip(self.actions()) {
                let mut implies = |literal| clauses.push(CNFClause::new(vec![-action, literal]));
                needed.iter().for_each(|&fact| implies(before[fact]));
                added.iter().for_each(|&fact| implies(after[fact]));
                deleted.iter().for_each(|&fact| implies(-after[fact]));
            }
            clauses
                .extend(at_most_one(actions, &mut variables).map_err(Self::target_construction)?);
            for (fact, (&was, &is)) in before.iter().zip(after).enumerate() {
                for (unchanged, causes) in [([was, -is], &adders), ([-was, is], &deleters)] {
                    let mut clause = unchanged.to_vec();
                    clause.extend(causes[fact].iter().map(|&action| actions[action]));
                    clauses.push(CNFClause::new(clause));
                }
            }
        }
        let last = &states[self.horizon()];
        clauses.extend(
            self.goal()
                .iter()
                .map(|&fact| CNFClause::new(vec![last[fact]])),
        );

        let target = Satisfiability::try_new(variables.num_vars(), clauses)
            .map_err(Self::target_construction)?;
        Ok(ReductionBoundedPlanningToSAT {
            target,
            horizon: self.horizon(),
            num_actions: self.num_actions(),
            num_fact_variables: states.iter().map(Vec::len).sum(),
        })
    }
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_rule_example_specs() -> Vec<crate::example_db::specs::RuleExampleSpec> {
    use crate::export::SolutionPair;

    vec![crate::example_db::specs::RuleExampleSpec {
        id: "boundedplanning_to_satisfiability",
        build: || {
            crate::example_db::specs::rule_example_with_witness::<_, Satisfiability>(
                BoundedPlanning::new(
                    4,
                    vec![0],
                    vec![3],
                    vec![vec![0], vec![1], vec![1], vec![0, 2]],
                    vec![vec![1], vec![0], vec![2], vec![3]],
                    vec![vec![0], vec![1], vec![], vec![]],
                    4,
                ),
                SolutionPair {
                    source_config: serde_json::json!([0, 2, 1, 3]),
                    target_config: serde_json::json!([
                        true, false, false, false, false, true, false, false, false, true, true,
                        false, true, false, true, false, true, false, true, true, true, false,
                        false, false, false, false, true, false, false, true, false, false, false,
                        false, false, true, true, true, true, false, false, true, false, true,
                        true, false, false, false
                    ]),
                },
            )
        },
    }]
}

#[cfg(test)]
#[path = "../unit_tests/rules/boundedplanning_satisfiability.rs"]
mod tests;
