use std::collections::BTreeSet;

use super::error::{ContractError, ContractViolation};

/// A guarantee declaration, validated when incorporated into a [`Contract`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Guarantee {
    id: String,
    statement: String,
    assumptions: Vec<String>,
}

impl Guarantee {
    /// Declares a guarantee, its statement and the assumptions under which it holds.
    #[must_use]
    pub fn new(id: &str, statement: &str, assumptions: &[&str]) -> Self {
        Self {
            id: id.to_owned(),
            statement: statement.to_owned(),
            assumptions: assumptions.iter().map(|&value| value.to_owned()).collect(),
        }
    }

    /// The guarantee's identifier within the contract.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The proposition being established.
    #[must_use]
    pub fn statement(&self) -> &str {
        &self.statement
    }

    /// The assumptions of the proposition (empty for an unconditional guarantee).
    #[must_use]
    pub fn assumptions(&self) -> &[String] {
        &self.assumptions
    }
}

/// A required check declaration, validated when incorporated into a [`Contract`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Check {
    id: String,
    guarantees: Vec<String>,
}

impl Check {
    /// Declares a required check and the identifiers of the guarantees it supports.
    #[must_use]
    pub fn new(id: &str, guarantees: &[&str]) -> Self {
        Self {
            id: id.to_owned(),
            guarantees: guarantees.iter().map(|&value| value.to_owned()).collect(),
        }
    }

    /// The check's identifier within the contract.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The identifiers of all guarantees this check is required for.
    #[must_use]
    pub fn guarantees(&self) -> &[String] {
        &self.guarantees
    }
}

/// An immutable set of declarations with complete required check mappings.
///
/// Construction establishes structural validity. Whether the checks establish the
/// guarantees is an independent verification obligation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contract {
    guarantees: Vec<Guarantee>,
    checks: Vec<Check>,
}

impl Contract {
    /// Constructs a contract and verifies its guarantee and check declarations.
    ///
    /// Identifiers start with an ASCII alphanumeric character and may also contain
    /// underscores, hyphens and dots. Guarantee and check IDs are unique within their
    /// respective sets. Every guarantee has at least one required check and every
    /// check refers to at least one declared guarantee.
    ///
    /// # Errors
    ///
    /// Returns a [`ContractError`] with the original declarations if any statement,
    /// assumption, identifier or required check mapping is invalid.
    pub fn new(guarantees: Vec<Guarantee>, checks: Vec<Check>) -> Result<Self, ContractError> {
        if let Err(violation) = validate(&guarantees, &checks) {
            return Err(ContractError::new(violation, guarantees, checks));
        }
        Ok(Self { guarantees, checks })
    }

    /// The declared guarantees in declaration order.
    #[must_use]
    pub fn guarantees(&self) -> &[Guarantee] {
        &self.guarantees
    }

    /// The required checks in declaration order.
    #[must_use]
    pub fn checks(&self) -> &[Check] {
        &self.checks
    }
}

fn valid_id(id: &str) -> bool {
    let mut bytes = id.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

fn validate(guarantees: &[Guarantee], checks: &[Check]) -> Result<(), ContractViolation> {
    let guarantee_ids = validate_guarantees(guarantees)?;
    let mut check_ids = BTreeSet::new();
    let mut checked_guarantees = BTreeSet::new();

    for check in checks {
        if !valid_id(check.id()) {
            return Err(ContractViolation::InvalidCheckId(check.id().to_owned()));
        }
        if !check_ids.insert(check.id()) {
            return Err(ContractViolation::DuplicateCheck(check.id().to_owned()));
        }
        if check.guarantees().is_empty() {
            return Err(ContractViolation::UnmappedCheck(check.id().to_owned()));
        }
        let mut mapped_guarantees = BTreeSet::new();
        for guarantee_id in check.guarantees() {
            if !guarantee_ids.contains(guarantee_id.as_str()) {
                return Err(ContractViolation::UnknownGuarantee {
                    check: check.id().to_owned(),
                    guarantee: guarantee_id.to_owned(),
                });
            }
            if !mapped_guarantees.insert(guarantee_id.as_str()) {
                return Err(ContractViolation::DuplicateMapping {
                    check: check.id().to_owned(),
                    guarantee: guarantee_id.to_owned(),
                });
            }
        }
        checked_guarantees.extend(mapped_guarantees);
    }

    if let Some(guarantee) = guarantees
        .iter()
        .find(|guarantee| !checked_guarantees.contains(guarantee.id()))
    {
        return Err(ContractViolation::UncheckedGuarantee(
            guarantee.id().to_owned(),
        ));
    }
    Ok(())
}

fn validate_guarantees(guarantees: &[Guarantee]) -> Result<BTreeSet<&str>, ContractViolation> {
    if guarantees.is_empty() {
        return Err(ContractViolation::MissingGuarantees);
    }
    let mut ids = BTreeSet::new();
    for guarantee in guarantees {
        if !valid_id(guarantee.id()) {
            return Err(ContractViolation::InvalidGuaranteeId(
                guarantee.id().to_owned(),
            ));
        }
        if !ids.insert(guarantee.id()) {
            return Err(ContractViolation::DuplicateGuarantee(
                guarantee.id().to_owned(),
            ));
        }
        if guarantee.statement().trim().is_empty() {
            return Err(ContractViolation::BlankStatement(guarantee.id().to_owned()));
        }
        if guarantee
            .assumptions()
            .iter()
            .any(|assumption| assumption.trim().is_empty())
        {
            return Err(ContractViolation::BlankAssumption(
                guarantee.id().to_owned(),
            ));
        }
    }
    Ok(ids)
}
