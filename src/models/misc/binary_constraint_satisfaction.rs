//! Binary Constraint Satisfaction problem implementation.
//!
//! Each variable has a finite domain, and a list of conflicts names pairs of
//! values that two different variables may not take together.

use crate::registry::{ConstructionError, FieldInfo, ProblemSchemaEntry, VariantDimension};
use crate::traits::{EvaluationError, Problem};
use crate::types::Or;
use crate::variant::{K2, K3, KN, KValue};
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

inventory::submit! {
    ProblemSchemaEntry {
        name: "BinaryConstraintSatisfaction",
        display_name: "Binary Constraint Satisfaction",
        aliases: &[],
        dimensions: &[VariantDimension::new("k", "KN", &["KN", "K3", "K2"])],
        category: crate::registry::ProblemCategory::Misc,
        module_path: module_path!(),
        description: "Choose a value for every variable so that no forbidden pair of values occurs",
        fields: &[
            FieldInfo { name: "domain_sizes", type_name: "Vec<usize>", description: "Positive number of values of each variable, at most k when k is fixed" },
            FieldInfo { name: "conflicts", type_name: "Vec<(usize,usize,usize,usize)>", description: "Forbidden pairs (i, a, j, b): variable i with value a and variable j with value b" },
        ],
    }
}

/// Binary Constraint Satisfaction problem.
///
/// Variable `i` takes a value in `0..domain_sizes[i]`. A conflict
/// `(i, a, j, b)` forbids variable `i` from having value `a` while variable `j`
/// has value `b`. A solution lists one value per variable and avoids every
/// conflict.
///
/// # Type Parameters
/// * `K` - Upper bound on every domain size, or `KN` for no bound
///
/// # Example
///
/// ```
/// use problemreductions::models::misc::BinaryConstraintSatisfaction;
/// use problemreductions::variant::KN;
/// use problemreductions::{BruteForce, Problem};
///
/// // Two variables that may only take the values (1, 0).
/// let problem = BinaryConstraintSatisfaction::<KN>::new(
///     vec![2, 2],
///     vec![(0, 0, 1, 0), (0, 0, 1, 1), (0, 1, 1, 1)],
/// );
/// assert_eq!(
///     BruteForce::new().find_all_witnesses(&problem).unwrap(),
///     vec![vec![1, 0]]
/// );
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct BinaryConstraintSatisfaction<K: KValue> {
    domain_sizes: Vec<usize>,
    conflicts: Vec<(usize, usize, usize, usize)>,
    #[serde(skip)]
    _phantom: std::marker::PhantomData<K>,
}

#[derive(Deserialize)]
struct BinaryConstraintSatisfactionData {
    domain_sizes: Vec<usize>,
    conflicts: Vec<(usize, usize, usize, usize)>,
}

impl<'de, K: KValue> Deserialize<'de> for BinaryConstraintSatisfaction<K> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let data = BinaryConstraintSatisfactionData::deserialize(deserializer)?;
        Self::try_new(data.domain_sizes, data.conflicts).map_err(D::Error::custom)
    }
}

impl<K: KValue> BinaryConstraintSatisfaction<K> {
    /// Create a new problem.
    ///
    /// # Panics
    ///
    /// Panics on the inputs that [`try_new`](Self::try_new) rejects.
    pub fn new(domain_sizes: Vec<usize>, conflicts: Vec<(usize, usize, usize, usize)>) -> Self {
        Self::try_new(domain_sizes, conflicts).unwrap_or_else(|error| panic!("{error}"))
    }

    /// Create a new problem, rejecting an empty domain, a domain larger than a
    /// fixed `K`, and a conflict that names one variable twice or a variable or
    /// value that does not exist.
    pub fn try_new(
        domain_sizes: Vec<usize>,
        conflicts: Vec<(usize, usize, usize, usize)>,
    ) -> Result<Self, ConstructionError> {
        let mut num_values = 0usize;
        for (variable, &size) in domain_sizes.iter().enumerate() {
            if size == 0 {
                return Err(format!("variable {variable} has an empty domain").into());
            }
            if let Some(bound) = K::K.filter(|&bound| size > bound) {
                return Err(format!(
                    "variable {variable} has {size} values, but this variant allows at most {bound}"
                )
                .into());
            }
            num_values = num_values.checked_add(size).ok_or_else(|| {
                ConstructionError::IntegerOverflow(
                    "the total number of domain values overflows usize".into(),
                )
            })?;
        }
        for (index, &(i, a, j, b)) in conflicts.iter().enumerate() {
            if i == j {
                return Err(format!("conflict {index} names variable {i} twice").into());
            }
            for (variable, value) in [(i, a), (j, b)] {
                if domain_sizes.get(variable).is_none_or(|&size| value >= size) {
                    return Err(format!(
                        "conflict {index} refers to value {value} of variable {variable}, which does not exist"
                    )
                    .into());
                }
            }
        }
        Ok(Self {
            domain_sizes,
            conflicts,
            _phantom: std::marker::PhantomData,
        })
    }

    /// Get the number of variables.
    pub fn num_variables(&self) -> usize {
        self.domain_sizes.len()
    }

    /// Get the total number of values over all domains.
    pub fn num_values(&self) -> usize {
        self.domain_sizes.iter().sum()
    }

    /// Get the number of listed conflicts.
    pub fn num_conflicts(&self) -> usize {
        self.conflicts.len()
    }

    /// Get the domain size of each variable.
    pub fn domain_sizes(&self) -> &[usize] {
        &self.domain_sizes
    }

    /// Get the forbidden pairs `(i, a, j, b)`.
    pub fn conflicts(&self) -> &[(usize, usize, usize, usize)] {
        &self.conflicts
    }
}

impl<K: KValue> Problem for BinaryConstraintSatisfaction<K> {
    const NAME: &'static str = "BinaryConstraintSatisfaction";
    type Solution = Vec<usize>;
    type Value = Or;

    crate::problem_parameters![
        ("num_conflicts", num_conflicts),
        ("num_values", num_values),
        ("num_variables", num_variables),
    ];

    fn evaluate(&self, config: &Self::Solution) -> Result<Or, EvaluationError> {
        if config.len() != self.domain_sizes.len() {
            return Err(EvaluationError::InvalidConfiguration(
                "number of chosen values does not match the number of variables".into(),
            ));
        }
        if config
            .iter()
            .zip(&self.domain_sizes)
            .any(|(value, size)| value >= size)
        {
            return Err(EvaluationError::InvalidConfiguration(
                "chosen value lies outside its variable's domain".into(),
            ));
        }
        Ok(Or(!self
            .conflicts
            .iter()
            .any(|&(i, a, j, b)| config[i] == a && config[j] == b)))
    }

    fn variant() -> Vec<(&'static str, &'static str)> {
        crate::variant_params![K]
    }
}

impl<K: KValue> crate::solvers::BruteForceProblem for BinaryConstraintSatisfaction<K> {
    fn dimensions(&self) -> Vec<usize> {
        self.domain_sizes.clone()
    }
}

crate::declare_variants! {
    // Randomized O((0.4518 d)^num_variables) for d > 3 values per variable (Beigel
    // and Eppstein, 2005); (0.4518 d)^(1 / d) is at most 1.1809, reached at d = 6.
    default BinaryConstraintSatisfaction<KN> => "1.1809^num_values",
    // (3,2)-CSP algorithm of Beigel and Eppstein (2005).
    BinaryConstraintSatisfaction<K3> => "1.3645^num_variables",
    // Equivalent to 2-SAT (Aspvall, Plass and Tarjan, 1979).
    BinaryConstraintSatisfaction<K2> => "num_variables + num_conflicts",
}

crate::register_brute_force! {
    BinaryConstraintSatisfaction<KN>,
    BinaryConstraintSatisfaction<K3>,
    BinaryConstraintSatisfaction<K2>,
}

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    vec![crate::example_db::specs::ModelExampleSpec {
        id: "binary_constraint_satisfaction",
        instance: Box::new(BinaryConstraintSatisfaction::<KN>::new(
            vec![2, 4, 3],
            vec![
                (0, 0, 1, 0),
                (0, 0, 1, 1),
                (1, 2, 2, 0),
                (1, 2, 2, 2),
                (0, 0, 2, 1),
            ],
        )),
        optimal_config: serde_json::json!([0, 3, 0]),
        optimal_value: serde_json::json!(true),
    }]
}

#[cfg(test)]
#[path = "../../unit_tests/models/misc/binary_constraint_satisfaction.rs"]
mod tests;
