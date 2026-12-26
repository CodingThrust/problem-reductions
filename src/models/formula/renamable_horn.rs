//! Renamable Horn problem implementation.
//!
//! Given a CNF formula, find a set of variables whose sign flips make every
//! clause Horn, that is, leave it at most one positive literal.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use super::{CNFClause, sat::validate_cnf_literals};

inventory::submit! {
    ProblemSchemaEntry {
        name: "RenamableHorn",
        display_name: "Renamable Horn",
        aliases: &[],
        dimensions: &[],
        category: crate::registry::ProblemCategory::Formula,
        module_path: module_path!(),
        description: "Flip variables of a CNF formula so that every clause has at most one positive literal",
        fields: &[
            FieldInfo { name: "num_vars", type_name: "usize", description: "Number of Boolean variables" },
            FieldInfo { name: "clauses", type_name: "Vec<CNFClause>", description: "Clauses in conjunctive normal form" },
        ],
    }
}

/// Renamable Horn problem.
///
/// A solution marks the variables to flip. Flipping a variable negates all of
/// its literals. Afterwards every clause must have at most one distinct positive
/// literal. A formula with a solution is satisfiable in linear time by Horn
/// inference on the renamed formula.
///
/// # Example
///
/// ```
/// use problemreductions::models::formula::{CNFClause, RenamableHorn};
/// use problemreductions::{BruteForce, Problem};
///
/// // (x1 OR x2) has two positive literals until x1 or x2 is flipped.
/// let problem = RenamableHorn::new(2, vec![CNFClause::new(vec![1, 2])]);
/// assert!(!problem.evaluate(&vec![false, false]).unwrap());
/// assert_eq!(BruteForce::new().find_all_witnesses(&problem).unwrap().len(), 3);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "RenamableHornData")]
pub struct RenamableHorn {
    num_vars: usize,
    clauses: Vec<CNFClause>,
}

#[derive(Deserialize)]
struct RenamableHornData {
    num_vars: usize,
    clauses: Vec<CNFClause>,
}

impl TryFrom<RenamableHornData> for RenamableHorn {
    type Error = ConstructionError;

    fn try_from(data: RenamableHornData) -> Result<Self, Self::Error> {
        Self::try_new(data.num_vars, data.clauses)
    }
}

impl RenamableHorn {
    /// Create a new problem.
    ///
    /// # Panics
    ///
    /// Panics if a literal does not name one of the variables.
    pub fn new(num_vars: usize, clauses: Vec<CNFClause>) -> Self {
        Self::try_new(num_vars, clauses).unwrap_or_else(|error| panic!("{error}"))
    }

    /// Create a new problem, rejecting literals that do not name a variable.
    pub fn try_new(num_vars: usize, clauses: Vec<CNFClause>) -> Result<Self, ConstructionError> {
        validate_cnf_literals(num_vars, &clauses)?;
        Ok(Self { num_vars, clauses })
    }

    /// Get the number of variables.
    pub fn num_vars(&self) -> usize {
        self.num_vars
    }

    /// Get the number of clauses.
    pub fn num_clauses(&self) -> usize {
        self.clauses.len()
    }

    /// Get the total number of literal occurrences.
    pub fn num_literals(&self) -> usize {
        self.clauses.iter().map(CNFClause::len).sum()
    }

    /// Get the clauses.
    pub fn clauses(&self) -> &[CNFClause] {
        &self.clauses
    }
}

/// The distinct literals of a clause, in increasing order.
pub(crate) fn distinct_literals(clause: &CNFClause) -> BTreeSet<i64> {
    clause.literals.iter().copied().collect()
}

impl Problem for RenamableHorn {
    const NAME: &'static str = "RenamableHorn";
    type Solution = Vec<bool>;
    type Value = Or;

    crate::problem_parameters![
        ("num_clauses", num_clauses),
        ("num_literals", num_literals),
        ("num_vars", num_vars),
    ];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.num_vars {
            return Err(EvaluationError::InvalidConfiguration(
                "renaming length does not match the formula variables".into(),
            ));
        }
        // A literal becomes positive when exactly one of its sign and the flip is negative.
        let becomes_positive =
            |literal: &i64| (*literal > 0) != config[literal.unsigned_abs() as usize - 1];
        Ok(Or(self.clauses.iter().all(|clause| {
            distinct_literals(clause)
                .iter()
                .filter(|literal| becomes_positive(literal))
                .count()
                <= 1
        })))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![]
    }
}

impl crate::solvers::BruteForceProblem for RenamableHorn {
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.num_vars]
    }
}

crate::declare_variants! {
    // Linear-time recognition (Aspvall, 1980).
    default RenamableHorn => "num_vars + num_literals",
}

crate::register_brute_force! {
    RenamableHorn decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "renamable_horn",
        instance: Box::new(RenamableHorn::new(
            3,
            vec![
                CNFClause::new(vec![1, 2]),
                CNFClause::new(vec![-1, 3]),
                CNFClause::new(vec![1, -2, -3]),
            ],
        )),
        optimal_config: serde_json::json!([true, false, true]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/formula/renamable_horn.rs"]
mod tests;
