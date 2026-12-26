//! Circuit Inequivalence problem implementation.
//!
//! Given two and-inverter graphs over the same inputs, find an input on which
//! their outputs differ.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "CircuitInequivalence",
        display_name: "Circuit Inequivalence",
        aliases: &[],
        dimensions: &[],
        category: crate::registry::ProblemCategory::Formula,
        module_path: module_path!(),
        description: "Find an input on which two and-inverter graphs differ",
        fields: &[
            FieldInfo { name: "num_inputs", type_name: "usize", description: "Number of shared inputs, nodes 1..=num_inputs of both graphs" },
            FieldInfo { name: "left_gates", type_name: "Vec<(i64, i64)>", description: "AND gates of the left graph; gate i (from zero) is node num_inputs + 1 + i, and its inputs are signed earlier nodes" },
            FieldInfo { name: "left_output", type_name: "i64", description: "Signed node giving the left output" },
            FieldInfo { name: "right_gates", type_name: "Vec<(i64, i64)>", description: "AND gates of the right graph, numbered like the left ones" },
            FieldInfo { name: "right_output", type_name: "i64", description: "Signed node giving the right output" },
        ],
    }
}

/// Circuit Inequivalence problem.
///
/// Both circuits are and-inverter graphs: every gate is the AND of two earlier
/// nodes, and a negative literal negates its node. A solution is an assignment
/// of the shared inputs on which the two outputs differ, so the instance is
/// infeasible exactly when the circuits are equivalent.
///
/// # Example
///
/// ```
/// use problemreductions::models::formula::CircuitInequivalence;
/// use problemreductions::{BruteForce, Problem};
///
/// // x1 AND x2 against x1 OR x2, written as NOT (NOT x1 AND NOT x2).
/// let problem = CircuitInequivalence::new(2, vec![(1, 2)], 3, vec![(-1, -2)], -3);
/// assert!(problem.evaluate(&vec![true, false]).unwrap());
/// assert_eq!(BruteForce::new().find_all_witnesses(&problem).unwrap().len(), 2);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "CircuitInequivalenceData")]
pub struct CircuitInequivalence {
    num_inputs: usize,
    left_gates: Vec<(i64, i64)>,
    left_output: i64,
    right_gates: Vec<(i64, i64)>,
    right_output: i64,
}

#[derive(Deserialize)]
struct CircuitInequivalenceData {
    num_inputs: usize,
    left_gates: Vec<(i64, i64)>,
    left_output: i64,
    right_gates: Vec<(i64, i64)>,
    right_output: i64,
}

impl TryFrom<CircuitInequivalenceData> for CircuitInequivalence {
    type Error = ConstructionError;

    fn try_from(data: CircuitInequivalenceData) -> Result<Self, Self::Error> {
        Self::try_new(
            data.num_inputs,
            data.left_gates,
            data.left_output,
            data.right_gates,
            data.right_output,
        )
    }
}

impl CircuitInequivalence {
    /// Create a new problem.
    ///
    /// # Panics
    ///
    /// Panics on the inputs that [`CircuitInequivalence::try_new`] rejects.
    pub fn new(
        num_inputs: usize,
        left_gates: Vec<(i64, i64)>,
        left_output: i64,
        right_gates: Vec<(i64, i64)>,
        right_output: i64,
    ) -> Self {
        Self::try_new(
            num_inputs,
            left_gates,
            left_output,
            right_gates,
            right_output,
        )
        .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Create a new problem, rejecting references to nodes that do not exist or,
    /// within a gate, are not earlier, and graphs with more than `i64::MAX` nodes.
    pub fn try_new(
        num_inputs: usize,
        left_gates: Vec<(i64, i64)>,
        left_output: i64,
        right_gates: Vec<(i64, i64)>,
        right_output: i64,
    ) -> Result<Self, ConstructionError> {
        for (side, gates, output) in [
            ("left", &left_gates, left_output),
            ("right", &right_gates, right_output),
        ] {
            // Nodes are signed literals, so their number must fit in i64.
            let num_nodes = num_inputs
                .checked_add(gates.len())
                .filter(|&num_nodes| i64::try_from(num_nodes).is_ok())
                .ok_or_else(|| {
                    ConstructionError::IntegerOverflow(format!(
                        "the {side} graph has more nodes than i64::MAX"
                    ))
                })?;
            let check = |literal: i64, num_earlier: usize, place: String| {
                let known = literal != 0
                    && usize::try_from(literal.unsigned_abs())
                        .is_ok_and(|node| node <= num_earlier);
                if known {
                    Ok(())
                } else {
                    Err(ConstructionError::from(format!(
                        "{side} {place} refers to {literal}, but the nodes available to it are 1..={num_earlier}"
                    )))
                }
            };
            for (index, &(a, b)) in gates.iter().enumerate() {
                check(a, num_inputs + index, format!("gate {index}"))?;
                check(b, num_inputs + index, format!("gate {index}"))?;
            }
            check(output, num_nodes, "output".into())?;
        }
        Ok(Self {
            num_inputs,
            left_gates,
            left_output,
            right_gates,
            right_output,
        })
    }

    /// Get the number of shared inputs.
    pub fn num_inputs(&self) -> usize {
        self.num_inputs
    }

    /// Get the number of AND gates in both graphs together.
    pub fn num_gates(&self) -> usize {
        self.left_gates.len() + self.right_gates.len()
    }

    /// Get the gates and the output of the left and the right graph.
    pub fn graphs(&self) -> [(&[(i64, i64)], i64); 2] {
        [
            (&self.left_gates, self.left_output),
            (&self.right_gates, self.right_output),
        ]
    }
}

impl Problem for CircuitInequivalence {
    const NAME: &'static str = "CircuitInequivalence";
    type Solution = Vec<bool>;
    type Value = Or;

    crate::problem_parameters![("num_gates", num_gates), ("num_inputs", num_inputs)];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.num_inputs {
            return Err(EvaluationError::InvalidConfiguration(
                "assignment length does not match the number of inputs".into(),
            ));
        }
        let [left, right] = self.graphs().map(|(gates, output)| {
            let mut nodes = config.clone();
            let value = |nodes: &[bool], literal: i64| {
                nodes[literal.unsigned_abs() as usize - 1] == (literal > 0)
            };
            for &(a, b) in gates {
                let gate = value(&nodes, a) && value(&nodes, b);
                nodes.push(gate);
            }
            value(&nodes, output)
        });
        Ok(Or(left != right))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![]
    }
}

impl crate::solvers::BruteForceProblem for CircuitInequivalence {
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.num_inputs]
    }
}

crate::declare_variants! {
    // Contains circuit satisfiability, for which nothing better than enumerating
    // the inputs is known.
    default CircuitInequivalence => "2^num_inputs",
}

crate::register_brute_force! {
    CircuitInequivalence decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "circuit_inequivalence",
        instance: Box::new(CircuitInequivalence::new(
            3,
            vec![(-2, -3), (1, -4)],
            5,
            vec![(1, 2), (2, 3), (-4, -5)],
            -6,
        )),
        optimal_config: serde_json::json!([true, false, true]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/formula/circuit_inequivalence.rs"]
mod tests;
