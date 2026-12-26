use crate::models::formula::CNFClause;
use std::collections::VecDeque;

#[derive(Debug)]
pub(crate) struct SatVariableAllocator {
    reduction: &'static str,
    next: u64,
}

impl SatVariableAllocator {
    pub(crate) fn new(
        reduction: &'static str,
        existing: usize,
    ) -> Result<Self, crate::registry::ConstructionError> {
        if existing > i64::MAX as usize {
            return Err(format!(
                "{reduction} has {existing} source variables; SAT variable numbers are limited to {}",
                i64::MAX
            ).into());
        }
        Ok(Self {
            reduction,
            next: u64::try_from(existing).expect("usize SAT count fits u64") + 1,
        })
    }

    pub(crate) fn allocate(&mut self) -> Result<i64, crate::registry::ConstructionError> {
        let variable = self.next;
        if variable > i64::MAX as u64 {
            return Err(format!(
                "{} cannot allocate 1 auxiliary variable after {}; SAT variable numbers are limited to {}",
                self.reduction,
                self.num_vars(),
                i64::MAX
            ).into());
        }
        self.next += 1;
        Ok(i64::try_from(variable).expect("checked SAT variable fits i64"))
    }

    pub(crate) fn allocate_many(
        &mut self,
        count: usize,
    ) -> Result<Vec<i64>, crate::registry::ConstructionError> {
        if count == 0 {
            return Ok(Vec::new());
        }
        let count = u64::try_from(count).expect("usize allocation count fits u64");
        let last = self
            .next
            .checked_add(count - 1)
            .ok_or_else(|| format!("{} auxiliary variable count overflow", self.reduction))?;
        if last > i64::MAX as u64 {
            return Err(format!(
                "{} cannot allocate {count} auxiliary variables after {}; SAT variable numbers are limited to {}",
                self.reduction,
                self.num_vars(),
                i64::MAX
            ).into());
        }
        let variables = (self.next..=last)
            .map(|variable| i64::try_from(variable).expect("checked SAT variable fits i64"))
            .collect();
        self.next = last + 1;
        Ok(variables)
    }

    pub(crate) fn num_vars(&self) -> usize {
        usize::try_from(self.next - 1).expect("SAT variable count fits usize")
    }
}

/// Clauses that hold for some values of their fresh variables iff at most one
/// of `literals` is true.
///
/// This is the sequential counter of Sinz (CP 2005, section 2) for bound one.
/// Fresh variable `s_i` is implied by any true literal among the first `i`.
/// For `d >= 2` literals it adds `d - 1` variables and `3d - 4` binary clauses;
/// for fewer it adds nothing. A repeated literal counts once per occurrence.
///
/// Every input variable must already be counted by `variables`; otherwise a
/// fresh variable could coincide with an input.
pub(crate) fn at_most_one(
    literals: &[i64],
    variables: &mut SatVariableAllocator,
) -> Result<Vec<CNFClause>, crate::registry::ConstructionError> {
    let [first, middle @ .., last] = literals else {
        return Ok(Vec::new());
    };
    let prefix = variables.allocate_many(middle.len() + 1)?;
    let mut clauses = vec![CNFClause::new(vec![-first, prefix[0]])];
    for (literal, seen) in middle.iter().zip(prefix.windows(2)) {
        clauses.extend([
            CNFClause::new(vec![-literal, seen[1]]),
            CNFClause::new(vec![-seen[0], seen[1]]),
            CNFClause::new(vec![-literal, -seen[0]]),
        ]);
    }
    clauses.push(CNFClause::new(vec![-last, -prefix[middle.len()]]));
    Ok(clauses)
}

/// Clauses that hold for some values of their fresh variables iff at most
/// `bound` of `literals` are true.
///
/// Bounds that need no counting give clauses on the literals alone, and bound
/// one uses [`at_most_one`]. Otherwise a parallel counter (Sinz, CP 2005,
/// section 3) adds the literals in binary: each column of equal weight is
/// reduced to one output by full and half adders, whose carries move to the
/// next column. The adder clauses only force outputs to be true, so the outputs
/// are at least the count, and they equal it for a suitable choice. One clause
/// per zero bit of `bound` then rejects outputs above it.
///
/// For `d` literals it adds at most `2d` variables, `7d` clauses and `25d`
/// literal occurrences; the last bound needs `d < 2^62`, which holds for every
/// slice of `i64`. A repeated literal counts once per occurrence, and
/// every input variable must already be counted by `variables`.
pub(crate) fn at_most(
    literals: &[i64],
    bound: usize,
    variables: &mut SatVariableAllocator,
) -> Result<Vec<CNFClause>, crate::registry::ConstructionError> {
    let negated = || literals.iter().map(|&literal| -literal);
    if bound >= literals.len() {
        return Ok(Vec::new());
    }
    if bound == 0 {
        return Ok(negated()
            .map(|literal| CNFClause::new(vec![literal]))
            .collect());
    }
    if bound == literals.len() - 1 {
        return Ok(vec![CNFClause::new(negated().collect())]);
    }
    if bound == 1 {
        return at_most_one(literals, variables);
    }

    let mut clauses = Vec::new();
    let mut add = |clause: &[i64]| clauses.push(CNFClause::new(clause.to_vec()));
    let mut outputs = Vec::new();
    let mut column = VecDeque::from(literals.to_vec());
    while let Some(mut a) = column.pop_front() {
        let mut carries = VecDeque::new();
        while let Some(b) = column.pop_front() {
            let sum = variables.allocate()?;
            let carry = variables.allocate()?;
            if let Some(c) = column.pop_front() {
                add(&[-a, -b, carry]);
                add(&[-a, -c, carry]);
                add(&[-b, -c, carry]);
                add(&[-a, b, c, sum]);
                add(&[a, -b, c, sum]);
                add(&[a, b, -c, sum]);
                add(&[-a, -b, -c, sum]);
            } else {
                add(&[-a, -b, carry]);
                add(&[-a, b, sum]);
                add(&[a, -b, sum]);
            }
            column.push_back(sum);
            carries.push_back(carry);
            a = column.pop_front().expect("the sum was just added");
        }
        outputs.push(a);
        column = carries;
    }

    let is_one = |bit: usize| (bound >> bit) & 1 == 1;
    for (bit, &output) in outputs.iter().enumerate().filter(|&(bit, _)| !is_one(bit)) {
        let higher_ones = (bit + 1..outputs.len()).filter(|&higher| is_one(higher));
        let mut clause = vec![-output];
        clause.extend(higher_ones.map(|higher| -outputs[higher]));
        add(&clause);
    }
    Ok(clauses)
}

#[cfg(test)]
#[path = "../unit_tests/rules/sat_helpers.rs"]
mod tests;
