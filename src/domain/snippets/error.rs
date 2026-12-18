use std::{error::Error, fmt};

use super::{Check, Guarantee};

/// A violation of the structural invariants of a snippet contract.
#[derive(Debug, Eq, PartialEq)]
pub enum ContractViolation {
    /// No guarantee was declared.
    MissingGuarantees,
    /// A guarantee ID has invalid identifier syntax.
    InvalidGuaranteeId(String),
    /// The same guarantee ID is declared more than once.
    DuplicateGuarantee(String),
    /// A guarantee has an empty or whitespace-only statement.
    BlankStatement(String),
    /// A guarantee lists an empty or whitespace-only assumption.
    BlankAssumption(String),
    /// A check ID has invalid identifier syntax.
    InvalidCheckId(String),
    /// The same check ID is declared more than once.
    DuplicateCheck(String),
    /// A check does not support any guarantee.
    UnmappedCheck(String),
    /// A check refers to an undeclared guarantee.
    UnknownGuarantee {
        /// The check referring to the missing guarantee.
        check: String,
        /// The undeclared guarantee ID.
        guarantee: String,
    },
    /// A check lists the same guarantee more than once.
    DuplicateMapping {
        /// The check with the repeated guarantee.
        check: String,
        /// The repeated guarantee ID.
        guarantee: String,
    },
    /// A guarantee has no required check supporting it.
    UncheckedGuarantee(String),
}

impl fmt::Display for ContractViolation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingGuarantees => write!(formatter, "contract has no guarantees"),
            Self::InvalidGuaranteeId(id) => write!(formatter, "invalid guarantee ID {id:?}"),
            Self::DuplicateGuarantee(id) => write!(formatter, "duplicate guarantee ID {id:?}"),
            Self::BlankStatement(id) => write!(formatter, "guarantee {id:?} has a blank statement"),
            Self::BlankAssumption(id) => {
                write!(formatter, "guarantee {id:?} has a blank assumption")
            }
            Self::InvalidCheckId(id) => write!(formatter, "invalid check ID {id:?}"),
            Self::DuplicateCheck(id) => write!(formatter, "duplicate check ID {id:?}"),
            Self::UnmappedCheck(id) => write!(formatter, "check {id:?} supports no guarantee"),
            Self::UnknownGuarantee { check, guarantee } => {
                write!(
                    formatter,
                    "check {check:?} refers to undeclared guarantee {guarantee:?}"
                )
            }
            Self::DuplicateMapping { check, guarantee } => {
                write!(
                    formatter,
                    "check {check:?} maps to guarantee {guarantee:?} more than once"
                )
            }
            Self::UncheckedGuarantee(id) => {
                write!(formatter, "guarantee {id:?} has no required check")
            }
        }
    }
}

impl Error for ContractViolation {}

/// A rejected contract, including the declarations for correction and retry.
#[derive(Debug, Eq, PartialEq)]
pub struct ContractError {
    violation: ContractViolation,
    guarantees: Vec<Guarantee>,
    checks: Vec<Check>,
}

impl ContractError {
    pub(super) fn new(
        violation: ContractViolation,
        guarantees: Vec<Guarantee>,
        checks: Vec<Check>,
    ) -> Self {
        Self {
            violation,
            guarantees,
            checks,
        }
    }

    /// The reason the contract was rejected.
    #[must_use]
    pub fn violation(&self) -> &ContractViolation {
        &self.violation
    }

    /// Recovers the original declarations for correction and retry.
    #[must_use]
    pub fn into_declarations(self) -> (Vec<Guarantee>, Vec<Check>) {
        (self.guarantees, self.checks)
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.violation.fmt(formatter)
    }
}

impl Error for ContractError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.violation)
    }
}
