//! Bounded Planning problem implementation.
//!
//! Given a grounded STRIPS planning task and a number of steps, find a sequence
//! of actions that reaches the goal within them.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "BoundedPlanning",
        display_name: "Bounded Planning",
        aliases: &[],
        dimensions: &[],
        category: crate::registry::ProblemCategory::Misc,
        module_path: module_path!(),
        description: "Reach a goal with at most a given number of sequential STRIPS actions",
        fields: &[
            FieldInfo { name: "num_facts", type_name: "usize", description: "Number of facts" },
            FieldInfo { name: "initial_state", type_name: "Vec<usize>", description: "Facts that hold initially; all others do not" },
            FieldInfo { name: "goal", type_name: "Vec<usize>", description: "Facts that must hold at the end" },
            FieldInfo { name: "preconditions", type_name: "Vec<Vec<usize>>", description: "Facts each action needs" },
            FieldInfo { name: "add_effects", type_name: "Vec<Vec<usize>>", description: "Facts each action makes true" },
            FieldInfo { name: "delete_effects", type_name: "Vec<Vec<usize>>", description: "Facts each action makes false" },
            FieldInfo { name: "horizon", type_name: "usize", description: "Number of steps, each one action or idle" },
        ],
    }
}

/// Bounded Planning problem.
///
/// A state is a set of facts. An action applies when its preconditions hold; it
/// then removes its delete effects and inserts its add effects. A solution gives
/// for each of the `horizon` steps an action, or `None` to stay idle, such that
/// every action applies when reached and the goal holds at the end. Dropping the
/// idle steps leaves a plan of at most `horizon` actions.
///
/// # Example
///
/// ```
/// use problemreductions::models::misc::BoundedPlanning;
/// use problemreductions::{BruteForce, Problem};
///
/// // Action 0 trades fact 0 for fact 1, and action 1 needs fact 1 to add fact 2.
/// let problem = BoundedPlanning::new(
///     3,
///     vec![0],
///     vec![2],
///     vec![vec![0], vec![1]],
///     vec![vec![1], vec![2]],
///     vec![vec![0], vec![]],
///     2,
/// );
/// assert!(!problem.evaluate(&vec![Some(1), Some(0)]).unwrap());
/// assert_eq!(
///     BruteForce::new().solve(&problem).unwrap(),
///     Some(vec![Some(0), Some(1)])
/// );
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "BoundedPlanningData")]
pub struct BoundedPlanning {
    num_facts: usize,
    initial_state: Vec<usize>,
    goal: Vec<usize>,
    preconditions: Vec<Vec<usize>>,
    add_effects: Vec<Vec<usize>>,
    delete_effects: Vec<Vec<usize>>,
    horizon: usize,
}

#[derive(Deserialize)]
struct BoundedPlanningData {
    num_facts: usize,
    initial_state: Vec<usize>,
    goal: Vec<usize>,
    preconditions: Vec<Vec<usize>>,
    add_effects: Vec<Vec<usize>>,
    delete_effects: Vec<Vec<usize>>,
    horizon: usize,
}

impl TryFrom<BoundedPlanningData> for BoundedPlanning {
    type Error = ConstructionError;

    fn try_from(data: BoundedPlanningData) -> Result<Self, Self::Error> {
        Self::try_new(
            data.num_facts,
            data.initial_state,
            data.goal,
            data.preconditions,
            data.add_effects,
            data.delete_effects,
            data.horizon,
        )
    }
}

/// Sorts a list of facts, rejecting repeated and unknown ones.
fn normalize_facts(
    facts: &mut [usize],
    num_facts: usize,
    place: impl Fn() -> String,
) -> Result<(), ConstructionError> {
    facts.sort_unstable();
    if facts.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(format!("{} contains a repeated fact", place()).into());
    }
    match facts.last() {
        Some(fact) if *fact >= num_facts => {
            Err(format!("{} contains fact {fact} outside 0..{num_facts}", place()).into())
        }
        _ => Ok(()),
    }
}

impl BoundedPlanning {
    /// Create a new problem.
    ///
    /// # Panics
    ///
    /// Panics on the inputs that [`BoundedPlanning::try_new`] rejects.
    pub fn new(
        num_facts: usize,
        initial_state: Vec<usize>,
        goal: Vec<usize>,
        preconditions: Vec<Vec<usize>>,
        add_effects: Vec<Vec<usize>>,
        delete_effects: Vec<Vec<usize>>,
        horizon: usize,
    ) -> Self {
        Self::try_new(
            num_facts,
            initial_state,
            goal,
            preconditions,
            add_effects,
            delete_effects,
            horizon,
        )
        .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Create a new problem. Rejects repeated or unknown facts, lists with
    /// different numbers of actions, actions that both add and delete a fact, and
    /// instances whose time-indexed encoding would have more than `i64::MAX`
    /// variables.
    /// Facts are stored in increasing order.
    pub fn try_new(
        num_facts: usize,
        mut initial_state: Vec<usize>,
        mut goal: Vec<usize>,
        mut preconditions: Vec<Vec<usize>>,
        mut add_effects: Vec<Vec<usize>>,
        mut delete_effects: Vec<Vec<usize>>,
        horizon: usize,
    ) -> Result<Self, ConstructionError> {
        if add_effects.len() != preconditions.len() || delete_effects.len() != preconditions.len() {
            return Err(format!(
                "{} actions have preconditions, {} add effects and {} delete effects",
                preconditions.len(),
                add_effects.len(),
                delete_effects.len()
            )
            .into());
        }
        normalize_facts(&mut initial_state, num_facts, || "the initial state".into())?;
        normalize_facts(&mut goal, num_facts, || "the goal".into())?;
        for (name, lists) in [
            ("preconditions", &mut preconditions),
            ("add effects", &mut add_effects),
            ("delete effects", &mut delete_effects),
        ] {
            for (action, facts) in lists.iter_mut().enumerate() {
                normalize_facts(facts, num_facts, || {
                    format!("the {name} of action {action}")
                })?;
            }
        }
        for (action, (added, deleted)) in add_effects.iter().zip(&delete_effects).enumerate() {
            if let Some(fact) = added
                .iter()
                .find(|fact| deleted.binary_search(fact).is_ok())
            {
                return Err(format!("action {action} both adds and deletes fact {fact}").into());
            }
        }
        // The reduction to SAT has num_facts * (horizon + 1) + 2 * num_actions * horizon
        // variables, whose number must fit in i64.
        let num_actions = preconditions.len();
        let num_sat_variables = horizon.checked_add(1).and_then(|states| {
            let facts = num_facts.checked_mul(states)?;
            let actions = num_actions.checked_mul(horizon)?.checked_mul(2)?;
            i64::try_from(facts.checked_add(actions)?).ok()
        });
        if num_sat_variables.is_none() {
            return Err(ConstructionError::IntegerOverflow(
                "the time-indexed encoding has more than i64::MAX variables".into(),
            ));
        }
        Ok(Self {
            num_facts,
            initial_state,
            goal,
            preconditions,
            add_effects,
            delete_effects,
            horizon,
        })
    }

    /// Get the number of facts.
    pub fn num_facts(&self) -> usize {
        self.num_facts
    }

    /// Get the number of actions.
    pub fn num_actions(&self) -> usize {
        self.preconditions.len()
    }

    /// Get the number of goal facts.
    pub fn num_goal_facts(&self) -> usize {
        self.goal.len()
    }

    /// Get the total number of preconditions, add effects and delete effects.
    pub fn num_action_facts(&self) -> usize {
        self.actions()
            .map(|(needed, added, deleted)| needed.len() + added.len() + deleted.len())
            .sum()
    }

    /// Get the number of steps.
    pub fn horizon(&self) -> usize {
        self.horizon
    }

    /// Get the facts that hold initially, in increasing order.
    pub fn initial_state(&self) -> &[usize] {
        &self.initial_state
    }

    /// Get the facts that must hold at the end, in increasing order.
    pub fn goal(&self) -> &[usize] {
        &self.goal
    }

    /// Iterate over the actions as `(preconditions, add effects, delete effects)`.
    pub fn actions(&self) -> impl Iterator<Item = (&[usize], &[usize], &[usize])> {
        self.preconditions
            .iter()
            .zip(&self.add_effects)
            .zip(&self.delete_effects)
            .map(|((needed, added), deleted)| {
                (needed.as_slice(), added.as_slice(), deleted.as_slice())
            })
    }
}

impl Problem for BoundedPlanning {
    const NAME: &'static str = "BoundedPlanning";
    type Solution = Vec<Option<usize>>;
    type Value = Or;

    crate::problem_parameters![
        ("horizon", horizon),
        ("num_action_facts", num_action_facts),
        ("num_actions", num_actions),
        ("num_facts", num_facts),
        ("num_goal_facts", num_goal_facts),
    ];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        let num_actions = self.num_actions();
        if config.len() != self.horizon
            || config.iter().flatten().any(|&action| action >= num_actions)
        {
            return Err(EvaluationError::InvalidConfiguration(
                "plan must give each step a known action or null".into(),
            ));
        }
        let mut state = vec![false; self.num_facts];
        for &fact in &self.initial_state {
            state[fact] = true;
        }
        for &action in config.iter().flatten() {
            if !self.preconditions[action].iter().all(|&fact| state[fact]) {
                return Ok(Or(false));
            }
            for &fact in &self.delete_effects[action] {
                state[fact] = false;
            }
            for &fact in &self.add_effects[action] {
                state[fact] = true;
            }
        }
        Ok(Or(self.goal.iter().all(|&fact| state[fact])))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![]
    }
}

impl crate::solvers::BruteForceProblem for BoundedPlanning {
    fn dimensions(&self) -> Vec<usize> {
        // The last value of each step stands for idling.
        vec![self.num_actions() + 1; self.horizon]
    }
}

crate::declare_variants! {
    // Breadth-first search over the states. Enumerating the action sequences is
    // faster when the horizon is short.
    default BoundedPlanning => "2^num_facts",
}

crate::register_brute_force! {
    BoundedPlanning decode |problem: &BoundedPlanning, indices: Vec<usize>| indices.into_iter().map(|value| (value != problem.num_actions()).then_some(value)).collect(),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "bounded_planning",
        instance: Box::new(BoundedPlanning::new(
            4,
            vec![0],
            vec![3],
            vec![vec![0], vec![1], vec![1], vec![0, 2]],
            vec![vec![1], vec![0], vec![2], vec![3]],
            vec![vec![0], vec![1], vec![], vec![]],
            4,
        )),
        optimal_config: serde_json::json!([0, 2, 1, 3]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/misc/bounded_planning.rs"]
mod tests;
