//! Maximum 2 x 2 Square Packing problem implementation.
//!
//! Given a bitmap of available cells, place as many disjoint 2 x 2 squares as
//! possible, each covering four available cells.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry};
use crate::traits::{EvaluationError, Problem};
use crate::types::Max;
use serde::{Deserialize, Serialize};

inventory::submit! {
    ProblemSchemaEntry {
        name: "Maximum2x2SquarePacking",
        display_name: "Maximum 2x2 Square Packing",
        aliases: &[],
        dimensions: &[],
        category: crate::registry::ProblemCategory::Misc,
        module_path: module_path!(),
        description: "Place the most disjoint 2x2 squares on the available cells of a bitmap",
        fields: &[
            FieldInfo { name: "grid", type_name: "Vec<Vec<bool>>", description: "Rectangular bitmap; true marks an available cell" },
        ],
    }
}

/// The Maximum 2 x 2 Square Packing problem.
///
/// Given an `H x W` bitmap, a square with top-left cell `(r, c)` covers the cells
/// `(r..=r + 1, c..=c + 1)`. Find the most squares that cover only available
/// cells and pairwise share no cell.
///
/// # Representation
///
/// One binary variable per top-left position `(r, c)` with `r < H - 1` and
/// `c < W - 1`, in row-major order. A selected position must cover four available
/// cells, and two selected positions overlap when both coordinates differ by at
/// most one.
///
/// # Example
///
/// ```
/// use problemreductions::models::misc::Maximum2x2SquarePacking;
/// use problemreductions::{BruteForce, Problem};
///
/// // A full 3 x 4 board fits two squares side by side.
/// let problem = Maximum2x2SquarePacking::new(vec![vec![true; 4]; 3]);
/// let solution = BruteForce::new().solve(&problem).unwrap().unwrap();
/// assert_eq!(problem.evaluate(&solution).unwrap().0, Some(2));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "SquarePackingData")]
pub struct Maximum2x2SquarePacking {
    grid: Vec<Vec<bool>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SquarePackingData {
    grid: Vec<Vec<bool>>,
}

impl TryFrom<SquarePackingData> for Maximum2x2SquarePacking {
    type Error = ConstructionError;

    fn try_from(data: SquarePackingData) -> Result<Self, Self::Error> {
        Self::try_new(data.grid)
    }
}

impl Maximum2x2SquarePacking {
    /// Create an instance from a rectangular bitmap.
    ///
    /// # Panics
    ///
    /// Panics if the rows have different lengths.
    pub fn new(grid: Vec<Vec<bool>>) -> Self {
        Self::try_new(grid).unwrap_or_else(|error| panic!("{error}"))
    }

    fn try_new(grid: Vec<Vec<bool>>) -> Result<Self, ConstructionError> {
        if let Some((row, cells)) = grid
            .iter()
            .enumerate()
            .find(|(_, cells)| cells.len() != grid[0].len())
        {
            return Err(format!(
                "bitmap row {row} has {} cells, expected {}",
                cells.len(),
                grid[0].len()
            )
            .into());
        }
        Ok(Self { grid })
    }

    /// The bitmap; `true` marks an available cell.
    pub fn grid(&self) -> &[Vec<bool>] {
        &self.grid
    }

    /// Number of bitmap rows `H`.
    pub fn num_rows(&self) -> usize {
        self.grid.len()
    }

    /// Number of bitmap columns `W`.
    pub fn num_cols(&self) -> usize {
        self.grid.first().map_or(0, Vec::len)
    }

    /// Number of top-left positions, `(H - 1)(W - 1)` for a nonempty bitmap.
    pub fn num_positions(&self) -> usize {
        self.num_rows().saturating_sub(1) * self.num_cols().saturating_sub(1)
    }

    /// The top-left cell of the square at a position index below `num_positions()`.
    fn position(&self, index: usize) -> (usize, usize) {
        let width = self.num_cols().saturating_sub(1);
        (index / width, index % width)
    }

    /// Whether the square at a position index below `num_positions()` covers four
    /// available cells.
    fn is_legal(&self, index: usize) -> bool {
        let (row, column) = self.position(index);
        self.grid[row..=row + 1]
            .iter()
            .all(|cells| cells[column] && cells[column + 1])
    }

    /// Top-left cells of the squares that cover four available cells, in row-major
    /// order. The square at `(r, c)` has position index `r * (num_cols() - 1) + c`.
    pub fn legal_squares(&self) -> Vec<(usize, usize)> {
        (0..self.num_positions())
            .filter(|&index| self.is_legal(index))
            .map(|index| self.position(index))
            .collect()
    }

    /// Number of squares that cover four available cells.
    pub fn num_legal_squares(&self) -> usize {
        self.legal_squares().len()
    }
}

impl Problem for Maximum2x2SquarePacking {
    const NAME: &'static str = "Maximum2x2SquarePacking";
    type Solution = Vec<bool>;
    type Value = Max<i64>;

    crate::problem_parameters![
        ("num_legal_squares", num_legal_squares),
        ("num_cols", num_cols),
        ("num_rows", num_rows),
    ];

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![]
    }

    fn evaluate(&self, solution: &Self::Solution) -> Result<Max<i64>, EvaluationError> {
        if solution.len() != self.num_positions() {
            return Err(EvaluationError::InvalidConfiguration(format!(
                "solution has {} positions, expected {}",
                solution.len(),
                self.num_positions()
            )));
        }
        let width = self.num_cols().saturating_sub(1);
        let selected: Vec<usize> = (0..solution.len()).filter(|&i| solution[i]).collect();
        // A later overlapping square starts at most one row and one column away.
        let overlaps = |index: usize| {
            let (row, column) = self.position(index);
            [(0, 1), (1, -1), (1, 0), (1, 1)]
                .iter()
                .any(|&(down, right)| {
                    let other = column.checked_add_signed(right);
                    row + down < self.num_rows().saturating_sub(1)
                        && other.is_some_and(|other| {
                            other < width && solution[(row + down) * width + other]
                        })
                })
        };
        if selected
            .iter()
            .any(|&index| !self.is_legal(index) || overlaps(index))
        {
            return Ok(Max(None));
        }
        let count = i64::try_from(selected.len())
            .map_err(|_| EvaluationError::IntegerOverflow("counting packed squares".into()))?;
        Ok(Max(Some(count)))
    }
}

impl crate::solvers::BruteForceProblem for Maximum2x2SquarePacking {
    fn dimensions(&self) -> Vec<usize> {
        vec![2; self.num_positions()]
    }
}

// Exact through the bijection with MIS on a King's subgraph of `num_legal_squares` sites.
crate::declare_variants! {
    default Maximum2x2SquarePacking => "2^sqrt(num_legal_squares)",
}

crate::register_brute_force! {
    Maximum2x2SquarePacking decode |_, indices: Vec<usize>| crate::config::config_to_bits(&indices),
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "maximum_2x2_square_packing",
        instance: Box::new(canonical_example()),
        optimal_config: serde_json::json!([true, false, false, false, false, false, true, false]),
        optimal_value: serde_json::json!(2),
    }]
}

/// A 3 x 5 bitmap with two missing corners: six legal squares, at most two disjoint.
#[cfg(any(test, feature = "example-db"))]
pub(crate) fn canonical_example() -> Maximum2x2SquarePacking {
    Maximum2x2SquarePacking::new(vec![
        vec![true, true, true, true, false],
        vec![true, true, true, true, true],
        vec![false, true, true, true, true],
    ])
}

#[cfg(test)]
#[path = "../../unit_tests/models/misc/maximum_2x2_square_packing.rs"]
mod tests;
