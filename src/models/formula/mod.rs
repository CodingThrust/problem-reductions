//! Logic and formula problems.
//!
//! Problems whose input is a boolean formula or circuit:
//! - [`Satisfiability`]: Boolean satisfiability (SAT) with CNF clauses
//! - [`NAESatisfiability`]: Not-All-Equal satisfiability with CNF clauses
//! - [`KSatisfiability`]: K-SAT where each clause has exactly K literals
//! - [`Maximum2Satisfiability`]: MAX-2-SAT — maximize satisfied 2-literal clauses
//! - [`NonTautology`]: Find a falsifying assignment for a DNF formula
//! - [`OneInThreeSatisfiability`]: Exactly one literal true per clause (1-in-3 SAT)
//! - [`Planar3Satisfiability`]: 3-SAT restricted to planar variable-clause incidence graphs
//! - [`BooleanCardinalityConstraints`]: Bounds on the number of true literals in lists
//! - [`CircuitInequivalence`]: Find an input on which two circuits differ
//! - [`CircuitSAT`]: Boolean circuit satisfiability
//! - [`RenamableHorn`]: Flip variables so that every clause becomes Horn
//! - [`QuantifiedBooleanFormulas`]: Quantified Boolean Formulas (QBF) — PSPACE-complete

pub(crate) mod boolean_cardinality_constraints;
pub(crate) mod circuit;
pub(crate) mod circuit_inequivalence;
pub(crate) mod ksat;
pub(crate) mod maximum_2_satisfiability;
pub(crate) mod nae_satisfiability;
pub(crate) mod non_tautology;
pub(crate) mod one_in_three_satisfiability;
pub(crate) mod planar_3_satisfiability;
pub(crate) mod qbf;
pub(crate) mod renamable_horn;
pub(crate) mod sat;

pub use boolean_cardinality_constraints::BooleanCardinalityConstraints;
pub use circuit::{Assignment, BooleanExpr, BooleanOp, Circuit, CircuitSAT};
pub use circuit_inequivalence::CircuitInequivalence;
pub use ksat::KSatisfiability;
pub use maximum_2_satisfiability::Maximum2Satisfiability;
pub use nae_satisfiability::NAESatisfiability;
pub use non_tautology::NonTautology;
pub use one_in_three_satisfiability::OneInThreeSatisfiability;
pub use planar_3_satisfiability::Planar3Satisfiability;
pub use qbf::{QuantifiedBooleanFormulas, Quantifier};
pub use renamable_horn::RenamableHorn;
pub use sat::{CNFClause, Satisfiability};

#[cfg(feature = "example-db")]
pub(crate) fn canonical_model_example_specs() -> Vec<crate::example_db::specs::ModelExampleSpec> {
    let mut specs = Vec::new();
    specs.extend(sat::canonical_model_example_specs());
    specs.extend(nae_satisfiability::canonical_model_example_specs());
    specs.extend(ksat::canonical_model_example_specs());
    specs.extend(maximum_2_satisfiability::canonical_model_example_specs());
    specs.extend(boolean_cardinality_constraints::canonical_model_example_specs());
    specs.extend(circuit::canonical_model_example_specs());
    specs.extend(circuit_inequivalence::canonical_model_example_specs());
    specs.extend(non_tautology::canonical_model_example_specs());
    specs.extend(one_in_three_satisfiability::canonical_model_example_specs());
    specs.extend(planar_3_satisfiability::canonical_model_example_specs());
    specs.extend(qbf::canonical_model_example_specs());
    specs.extend(renamable_horn::canonical_model_example_specs());
    specs
}
