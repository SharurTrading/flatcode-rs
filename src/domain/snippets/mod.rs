//! Language-neutral snippet contracts and their required check mappings.

mod contract;
mod error;

pub use contract::{Check, Contract, Guarantee};
pub use error::{ContractError, ContractViolation};

#[cfg(test)]
mod tests;
