//! Boolean Cardinality Constraints problem implementation.
//!
//! Each constraint bounds the number of true literals in a list from below and
//! above.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "BooleanCardinalityConstraints",
        display_name: "Boolean Cardinality Constraints",
        aliases: &[],
        dimensions: &[],
        category: crate::registry::ProblemCategory::Formula,
        module_path: module_path!(),
        description: "Satisfy lower and upper bounds on the number of true literals in given lists",
        fields: &[
            FieldInfo { name: "num_vars", type_name: "usize", description: "Number of Boolean variables" },
            FieldInfo { name: "literals", type_name: "Vec<Vec<i64>>", description: "Signed 1-based literals of each constraint; a repeated literal counts once per occurrence" },
            FieldInfo { name: "lower_bounds", type_name: "Vec<usize>", description: "Least number of true literals of each constraint" },
            FieldInfo { name: "upper_bounds", type_name: "Vec<usize>", description: "Greatest number of true literals of each constraint" },
        ],
    }
}

/// Boolean Cardinality Constraints problem.
///
/// Constraint `j` requires between `lower_bounds[j]` and `upper_bounds[j]` true
/// entries in `literals[j]`. Bounds may be trivial or contradictory.
///
/// # Example
///
/// ```
/// use problemreductions::models::formula::BooleanCardinalityConstraints;
/// use problemreductions::{BruteForce, Problem};
///
/// // Exactly two of three variables, and not both x1 and x2.
/// let problem = BooleanCardinalityConstraints::new(
///     3,
///     vec![vec![1, 2, 3], vec![1, 2]],
///     vec![2, 0],
///     vec![2, 1],
/// );
/// assert!(!problem.evaluate(&vec![true, true, false]).unwrap());
/// assert_eq!(BruteForce::new().find_all_witnesses(&problem).unwrap().len(), 2);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "BooleanCardinalityConstraintsData")]
pub struct BooleanCardinalityConstraints {
    num_vars: usize,
    literals: Vec<Vec<i64>>,
    lower_bounds: Vec<usize>,
    upper_bounds: Vec<usize>,
}

#[derive(Deserialize)]
struct BooleanCardinalityConstraintsData {
    num_vars: usize,
    literals: Vec<Vec<i64>>,
    lower_bounds: Vec<usize>,
    upper_bounds: Vec<usize>,
}

impl TryFrom<BooleanCardinalityConstraintsData> for BooleanCardinalityConstraints {
    type Error = ConstructionError;

    fn try_from(data: BooleanCardinalityConstraintsData) -> Result<Self, Self::Error> {
        Self::try_new(
            data.num_vars,
            data.literals,
            data.lower_bounds,
            data.upper_bounds,
        )
    }
}

impl BooleanCardinalityConstraints {
    /// Create a new problem.
    ///
    /// # Panics
    ///
    /// Panics if a literal names no variable or the lists differ in length.
    pub fn new(
        num_vars: usize,
        literals: Vec<Vec<i64>>,
        lower_bounds: Vec<usize>,
        upper_bounds: Vec<usize>,
    ) -> Self {
        Self::try_new(num_vars, literals, lower_bounds, upper_bounds)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Create a new problem, rejecting literals outside `1..=num_vars` in
    /// absolute value and a number of bounds other than one pair per list.
    pub fn try_new(
        num_vars: usize,
        literals: Vec<Vec<i64>>,
        lower_bounds: Vec<usize>,
        upper_bounds: Vec<usize>,
    ) -> Result<Self, ConstructionError> {
        if lower_bounds.len() != literals.len() || upper_bounds.len() != literals.len() {
            return Err(format!(
                "{} constraints have {} lower and {} upper bounds",
                literals.len(),
                lower_bounds.len(),
                upper_bounds.len()
            )
            .into());
        }
        for (index, list) in literals.iter().enumerate() {
            if let Some(literal) = list.iter().find(|&&literal| {
                literal == 0
                    || usize::try_from(literal.unsigned_abs()).map_or(true, |v| v > num_vars)
            }) {
                return Err(format!(
                    "constraint {index} contains literal {literal}, but the variables are 1..={num_vars}"
                )
                .into());
            }
        }
        Ok(Self {
            num_vars,
            literals,
            lower_bounds,
            upper_bounds,
        })
    }

    /// Get the number of Boolean variables.
    pub fn num_vars(&self) -> usize {
        self.num_vars
    }

    /// Get the number of constraints.
    pub fn num_constraints(&self) -> usize {
        self.literals.len()
    }

    /// Get the total number of literal occurrences.
    pub fn num_literals(&self) -> usize {
        self.literals.iter().map(Vec::len).sum()
    }

    /// Iterate over the constraints as `(literals, lower, upper)`.
    pub fn constraints(&self) -> impl Iterator<Item = (&[i64], usize, usize)> {
        self.literals
            .iter()
            .zip(&self.lower_bounds)
            .zip(&self.upper_bounds)
            .map(|((literals, &lower), &upper)| (literals.as_slice(), lower, upper))
    }
}

impl Problem for BooleanCardinalityConstraints {
    const NAME: &'static str = "BooleanCardinalityConstraints";
    type Solution = Vec<bool>;
    type Value = Or;

    crate::problem_parameters![
        ("num_constraints", num_constraints),
        ("num_literals", num_literals),
        ("num_vars", num_vars),
    ];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.num_vars {
            return Err(EvaluationError::InvalidConfiguration(
                "assignment length does not match the number of variables".into(),
            ));
        }
        Ok(Or(self.constraints().all(|(literals, lower, upper)| {
            let count = literals
                .iter()
                .filter(|&&literal| config[literal.unsigned_abs() as usize - 1] == (literal > 0))
                .count();
            (lower..=upper).contains(&count)
        })))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![]
    }
}

impl crate::solvers::BruteForceProblem for BooleanCardinalityConstraints {
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.num_vars]
    }
}

crate::declare_variants! {
    // Contains SAT with unbounded clause width, for which no c^n algorithm with
    // c < 2 is known.
    default BooleanCardinalityConstraints => "2^num_vars",
}

crate::register_brute_force! {
    BooleanCardinalityConstraints decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "boolean_cardinality_constraints",
        instance: Box::new(BooleanCardinalityConstraints::new(
            6,
            vec![vec![1, 2, 3, 4, 5, 6], vec![1, -2, 3]],
            vec![2, 0],
            vec![3, 1],
        )),
        optimal_config: serde_json::json!([true, true, false, true, false, false]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/formula/boolean_cardinality_constraints.rs"]
mod tests;
