//! Generalized Exact Cover problem implementation.
//!
//! Given a sparse binary matrix whose columns are split into primary and
//! secondary ones, select rows that cover every primary column exactly once and
//! every secondary column at most once.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "GeneralizedExactCover",
        display_name: "Generalized Exact Cover",
        aliases: &[],
        dimensions: &[],
        category: crate::registry::ProblemCategory::Set,
        module_path: module_path!(),
        description: "Select rows covering each primary column exactly once and each secondary column at most once",
        fields: &[
            FieldInfo { name: "num_primary_columns", type_name: "usize", description: "Columns 0..num_primary_columns, each covered exactly once" },
            FieldInfo { name: "num_secondary_columns", type_name: "usize", description: "Columns numbered after the primary ones, each covered at most once" },
            FieldInfo { name: "rows", type_name: "Vec<Vec<usize>>", description: "Distinct columns covered by each row" },
        ],
    }
}

/// Generalized Exact Cover problem.
///
/// Columns `0..num_primary_columns` are primary and the next
/// `num_secondary_columns` are secondary. A solution marks the selected rows.
/// Without secondary columns this is the exact cover problem.
///
/// # Example
///
/// ```
/// use problemreductions::models::set::GeneralizedExactCover;
/// use problemreductions::{BruteForce, Problem};
///
/// // Column 2 is secondary, so the first two rows may not be combined.
/// let problem = GeneralizedExactCover::new(2, 1, vec![vec![0, 2], vec![1, 2], vec![1]]);
/// assert!(!problem.evaluate(&vec![true, true, false]).unwrap());
/// assert_eq!(
///     BruteForce::new().find_all_witnesses(&problem).unwrap(),
///     vec![vec![true, false, true]]
/// );
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "GeneralizedExactCoverData")]
pub struct GeneralizedExactCover {
    num_primary_columns: usize,
    num_secondary_columns: usize,
    rows: Vec<Vec<usize>>,
}

#[derive(Deserialize)]
struct GeneralizedExactCoverData {
    num_primary_columns: usize,
    num_secondary_columns: usize,
    rows: Vec<Vec<usize>>,
}

impl TryFrom<GeneralizedExactCoverData> for GeneralizedExactCover {
    type Error = ConstructionError;

    fn try_from(data: GeneralizedExactCoverData) -> Result<Self, Self::Error> {
        Self::try_new(
            data.num_primary_columns,
            data.num_secondary_columns,
            data.rows,
        )
    }
}

impl GeneralizedExactCover {
    /// Create a new problem.
    ///
    /// # Panics
    ///
    /// Panics if a row repeats a column or names one that does not exist.
    pub fn new(
        num_primary_columns: usize,
        num_secondary_columns: usize,
        rows: Vec<Vec<usize>>,
    ) -> Self {
        Self::try_new(num_primary_columns, num_secondary_columns, rows)
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Create a new problem, rejecting repeated or out-of-range columns. The
    /// columns of each row are stored in increasing order.
    pub fn try_new(
        num_primary_columns: usize,
        num_secondary_columns: usize,
        mut rows: Vec<Vec<usize>>,
    ) -> Result<Self, ConstructionError> {
        let num_columns = num_primary_columns
            .checked_add(num_secondary_columns)
            .ok_or_else(|| {
                ConstructionError::IntegerOverflow("the number of columns overflows usize".into())
            })?;
        for (index, row) in rows.iter_mut().enumerate() {
            row.sort_unstable();
            if row.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(format!("row {index} contains a repeated column").into());
            }
            if let Some(column) = row.last().filter(|&&column| column >= num_columns) {
                return Err(format!(
                    "row {index} contains column {column} outside 0..{num_columns}"
                )
                .into());
            }
        }
        Ok(Self {
            num_primary_columns,
            num_secondary_columns,
            rows,
        })
    }

    /// Get the number of columns that must be covered exactly once.
    pub fn num_primary_columns(&self) -> usize {
        self.num_primary_columns
    }

    /// Get the number of columns that may be covered at most once.
    pub fn num_secondary_columns(&self) -> usize {
        self.num_secondary_columns
    }

    /// Get the number of rows.
    pub fn num_rows(&self) -> usize {
        self.rows.len()
    }

    /// Get the total number of row entries.
    pub fn num_entries(&self) -> usize {
        self.rows.iter().map(Vec::len).sum()
    }

    /// Get the columns covered by each row, in increasing order.
    pub fn rows(&self) -> &[Vec<usize>] {
        &self.rows
    }
}

impl Problem for GeneralizedExactCover {
    const NAME: &'static str = "GeneralizedExactCover";
    type Solution = Vec<bool>;
    type Value = Or;

    crate::problem_parameters![
        ("num_entries", num_entries),
        ("num_primary_columns", num_primary_columns),
        ("num_rows", num_rows),
        ("num_secondary_columns", num_secondary_columns),
    ];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.rows.len() {
            return Err(EvaluationError::InvalidConfiguration(
                "row-selection length does not match the instance".into(),
            ));
        }
        let mut covered = vec![false; self.num_primary_columns + self.num_secondary_columns];
        for (row, _) in self
            .rows
            .iter()
            .zip(config)
            .filter(|(_, selected)| **selected)
        {
            for &column in row {
                if std::mem::replace(&mut covered[column], true) {
                    return Ok(Or(false));
                }
            }
        }
        Ok(Or(covered[..self.num_primary_columns]
            .iter()
            .all(|&column| column)))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![]
    }
}

impl crate::solvers::BruteForceProblem for GeneralizedExactCover {
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.rows.len()]
    }
}

crate::declare_variants! {
    // Exact satisfiability in O(1.1674^n) (Hoi, 2020) with one variable per row
    // and one slack variable per secondary column. Enumerating 2^num_rows is faster
    // when there are more than about 3.5 secondary columns per row.
    default GeneralizedExactCover => "1.1674^(num_rows + num_secondary_columns)",
}

crate::register_brute_force! {
    GeneralizedExactCover decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "generalized_exact_cover",
        instance: Box::new(GeneralizedExactCover::new(
            3,
            1,
            vec![vec![0, 3], vec![1, 2], vec![0, 1], vec![2, 3], vec![1]],
        )),
        optimal_config: serde_json::json!([true, true, false, false, false]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/set/generalized_exact_cover.rs"]
mod tests;
