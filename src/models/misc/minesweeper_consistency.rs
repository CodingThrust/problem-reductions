//! Minesweeper Consistency problem implementation.
//!
//! Given a partially revealed Minesweeper grid, place mines in the unknown cells
//! so that every revealed number is right.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

inventory::submit! {
    ProblemSchemaEntry {
        name: "MinesweeperConsistency",
        display_name: "Minesweeper Consistency",
        aliases: &[],
        dimensions: &[],
        category: crate::registry::ProblemCategory::Misc,
        module_path: module_path!(),
        description: "Place mines in the unknown cells of a grid so that every revealed count is met",
        fields: &[
            FieldInfo { name: "num_rows", type_name: "usize", description: "Number of grid rows" },
            FieldInfo { name: "num_cols", type_name: "usize", description: "Number of grid columns" },
            FieldInfo { name: "clues", type_name: "Vec<(usize, usize, usize)>", description: "Revealed cells as (row, column, number of neighboring mines)" },
        ],
    }
}

/// Minesweeper Consistency problem.
///
/// A clue `(row, column, count)` marks a revealed cell without a mine whose up to
/// eight neighbors contain exactly `count` mines. All other cells are unknown. A
/// solution says for each unknown cell, row by row, whether it has a mine. The
/// total number of mines is not constrained.
///
/// # Example
///
/// ```
/// use problemreductions::models::misc::MinesweeperConsistency;
/// use problemreductions::{BruteForce, Problem};
///
/// // One row: unknown, 1, unknown.
/// let problem = MinesweeperConsistency::new(1, 3, vec![(0, 1, 1)]);
/// assert!(problem.evaluate(&vec![true, false]).unwrap());
/// assert_eq!(BruteForce::new().find_all_witnesses(&problem).unwrap().len(), 2);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "MinesweeperConsistencyData")]
pub struct MinesweeperConsistency {
    num_rows: usize,
    num_cols: usize,
    clues: Vec<(usize, usize, usize)>,
}

#[derive(Deserialize)]
struct MinesweeperConsistencyData {
    num_rows: usize,
    num_cols: usize,
    clues: Vec<(usize, usize, usize)>,
}

impl TryFrom<MinesweeperConsistencyData> for MinesweeperConsistency {
    type Error = ConstructionError;

    fn try_from(data: MinesweeperConsistencyData) -> Result<Self, Self::Error> {
        Self::try_new(data.num_rows, data.num_cols, data.clues)
    }
}

impl MinesweeperConsistency {
    /// Create a new problem.
    ///
    /// # Panics
    ///
    /// Panics on the inputs that [`MinesweeperConsistency::try_new`] rejects.
    pub fn new(num_rows: usize, num_cols: usize, clues: Vec<(usize, usize, usize)>) -> Self {
        Self::try_new(num_rows, num_cols, clues).unwrap_or_else(|error| panic!("{error}"))
    }

    /// Create a new problem, rejecting grids with more than `i64::MAX` cells and
    /// clues outside the grid, above eight, or on the same cell. A clue may exceed its number of unknown neighbors, which
    /// makes the instance infeasible.
    pub fn try_new(
        num_rows: usize,
        num_cols: usize,
        clues: Vec<(usize, usize, usize)>,
    ) -> Result<Self, ConstructionError> {
        // Unknown cells become SAT variables, whose number must fit in i64.
        num_rows
            .checked_mul(num_cols)
            .filter(|&num_cells| i64::try_from(num_cells).is_ok())
            .ok_or_else(|| {
                ConstructionError::IntegerOverflow("the grid has more cells than i64::MAX".into())
            })?;
        let mut revealed = HashSet::new();
        for &(row, col, count) in &clues {
            if row >= num_rows || col >= num_cols {
                return Err(format!(
                    "clue at ({row}, {col}) lies outside the {num_rows} by {num_cols} grid"
                )
                .into());
            }
            if count > 8 {
                return Err(format!(
                    "clue at ({row}, {col}) counts {count} mines; at most 8 are possible"
                )
                .into());
            }
            if !revealed.insert((row, col)) {
                return Err(format!("cell ({row}, {col}) has two clues").into());
            }
        }
        Ok(Self {
            num_rows,
            num_cols,
            clues,
        })
    }

    /// Get the number of grid rows.
    pub fn num_rows(&self) -> usize {
        self.num_rows
    }

    /// Get the number of grid columns.
    pub fn num_cols(&self) -> usize {
        self.num_cols
    }

    /// Get the number of clues.
    pub fn num_clues(&self) -> usize {
        self.clues.len()
    }

    /// Get the number of unknown cells.
    pub fn num_unknown_cells(&self) -> usize {
        self.num_rows * self.num_cols - self.clues.len()
    }

    /// Get the clues as `(row, column, count)`.
    pub fn clues(&self) -> &[(usize, usize, usize)] {
        &self.clues
    }

    /// Get for each clue the indices of its unknown neighbors, in increasing
    /// order, and its count. Unknown cells are numbered row by row.
    pub fn neighborhoods(&self) -> Vec<(Vec<usize>, usize)> {
        let mut revealed: Vec<usize> = self
            .clues
            .iter()
            .map(|&(row, col, _)| row * self.num_cols + col)
            .collect();
        revealed.sort_unstable();
        self.clues
            .iter()
            .map(|&(row, col, count)| {
                let rows = row.saturating_sub(1)..=(row + 1).min(self.num_rows - 1);
                let unknown = rows
                    .flat_map(|r| {
                        let cols = col.saturating_sub(1)..=(col + 1).min(self.num_cols - 1);
                        cols.map(move |c| r * self.num_cols + c)
                    })
                    // The unknown cells before a cell are all but the revealed ones.
                    .filter_map(|cell| Some(cell - revealed.binary_search(&cell).err()?))
                    .collect();
                (unknown, count)
            })
            .collect()
    }
}

impl Problem for MinesweeperConsistency {
    const NAME: &'static str = "MinesweeperConsistency";
    type Solution = Vec<bool>;
    type Value = Or;

    crate::problem_parameters![
        ("num_clues", num_clues),
        ("num_cols", num_cols),
        ("num_rows", num_rows),
        ("num_unknown_cells", num_unknown_cells),
    ];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.num_unknown_cells() {
            return Err(EvaluationError::InvalidConfiguration(
                "mine placement length does not match the number of unknown cells".into(),
            ));
        }
        Ok(Or(self.neighborhoods().into_iter().all(
            |(cells, count)| cells.into_iter().filter(|&cell| config[cell]).count() == count,
        )))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![]
    }
}

impl crate::solvers::BruteForceProblem for MinesweeperConsistency {
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.num_unknown_cells()]
    }
}

crate::declare_variants! {
    // Dynamic programming cell by cell along the shorter side w, remembering the
    // mines of the last 2w + 2 cells, has 4^(w + 1) states. Every clue is checked
    // once its last neighbor is placed, and w <= sqrt(num_rows * num_cols).
    default MinesweeperConsistency => "4^sqrt(num_rows * num_cols)",
}

crate::register_brute_force! {
    MinesweeperConsistency decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "minesweeper_consistency",
        instance: Box::new(MinesweeperConsistency::new(
            3,
            3,
            vec![(0, 0, 1), (1, 1, 3), (2, 2, 1)],
        )),
        optimal_config: serde_json::json!([true, true, false, true, false, false]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/misc/minesweeper_consistency.rs"]
mod tests;
