use std::{error::Error, fmt};

use crate::domain::snippets::{Check, Contract, ContractError, Guarantee};

/// Project names for the operation, its two inputs and its result.
///
/// These are requests. The language adapter validates them before rendering.
#[derive(Debug, PartialEq, Eq)]
pub struct Bindings {
    /// Name of the operation.
    pub function: String,
    /// Count being divided.
    pub dividend: String,
    /// Positive size of a complete group.
    pub divisor: String,
    /// Count of complete groups.
    pub quotient: String,
}

impl Bindings {
    /// The business vocabulary of the job list.
    #[must_use]
    pub fn job_list() -> Self {
        Self {
            function: "full_pages_for_items".into(),
            dividend: "item_count".into(),
            divisor: "page_size".into(),
            quotient: "pages".into(),
        }
    }
}

/// Outbound boundary for the local fixture and its protected checks.
pub trait PageTools {
    /// Check the identity of the embedded inputs.
    ///
    /// # Errors
    /// Returns a mismatch if a protected input changed.
    fn check_pin(&self) -> Result<(), PilotError>;

    /// Render source, documentation and tests together.
    ///
    /// # Errors
    /// Returns an error if the target language cannot represent these names.
    fn render(&self, bindings: &Bindings) -> Result<String, PilotError>;

    /// Run the protected checks against the rendered source.
    ///
    /// # Errors
    /// Returns an error if a required check fails or cannot be performed.
    fn verify(&self, source: &str, bindings: &Bindings) -> Result<String, PilotError>;
}

/// An inspected local package. Inspection itself supplies no verification evidence.
pub struct Pages<'a> {
    contract: Contract,
    tools: &'a dyn PageTools,
}

impl<'a> Pages<'a> {
    /// Immutable identity of the pilot fixture.
    pub const PIN: &str = "numeric.floor_div@1.0.0";

    /// Resolve an exact pin or its local alias and validate the contract.
    ///
    /// # Errors
    /// Rejects unavailable versions, modified inputs and invalid declarations.
    pub fn inspect(request: &str, tools: &'a dyn PageTools) -> Result<Self, PilotError> {
        if request != "numeric.floor_div" && request != Self::PIN {
            return Err(PilotError::UnknownPin(request.to_owned()));
        }
        tools.check_pin()?;
        let assumptions = ["unsigned inputs", "divisor > 0"];
        let bounds = ["lower_bound", "upper_bound"];
        let contract = Contract::new(
            vec![
                Guarantee::new(bounds[0], "quotient × divisor ≤ dividend", &assumptions),
                Guarantee::new(
                    bounds[1],
                    "dividend < (quotient + 1) × divisor",
                    &assumptions,
                ),
            ],
            vec![
                Check::new("quotient.proof", &bounds),
                Check::new("quotient.property", &bounds),
                Check::new("quotient.example", &bounds),
            ],
        )
        .map_err(PilotError::InvalidContract)?;
        Ok(Self { contract, tools })
    }

    /// The declared assumptions, guarantees and required checks.
    #[must_use]
    pub fn contract(&self) -> &Contract {
        &self.contract
    }

    /// Preview a complete source file without writing it to a project.
    ///
    /// # Errors
    /// Rejects invalid bindings.
    pub fn preview(&self, names: &Bindings) -> Result<String, PilotError> {
        self.tools.render(names)
    }

    /// Exercise the local checks using the same binding as the preview.
    ///
    /// # Errors
    /// Rejects invalid names and propagates all execution failures.
    pub fn verify(&self, names: &Bindings) -> Result<String, PilotError> {
        let source = self.preview(names)?;
        self.tools.verify(&source, names)
    }
}

/// A blocking failure in the local demonstration.
#[derive(Debug)]
pub enum PilotError {
    /// No pinned package matches the request.
    UnknownPin(String),
    /// The embedded package inputs differ from the recorded digest.
    ChangedInputs,
    /// The check mapping is incomplete or malformed.
    InvalidContract(ContractError),
    /// The language adapter rejected the requested names.
    Binding(String),
    /// Required evidence could not be established.
    Verification(String),
}

impl fmt::Display for PilotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPin(pin) => write!(f, "unknown package or version {pin:?}"),
            Self::ChangedInputs => f.write_str("protected fixture inputs differ from the pin"),
            Self::InvalidContract(error) => error.fmt(f),
            Self::Binding(reason) => write!(f, "invalid binding: {reason}"),
            Self::Verification(reason) => write!(f, "verification blocked: {reason}"),
        }
    }
}

impl Error for PilotError {}
