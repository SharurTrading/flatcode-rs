//! One round trip between an architect, a layout agent and a business agent.
//! The coordinator owns the destination and retains the inventory outside the project.

use std::io::{self, Write};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::application::{
    catalog::SearchRequest,
    transactions::{ProjectTools, Stage},
};

/// A shortlist bound to the architect's requests for the lifetime of one exchange.
pub struct Session(Stage);

#[derive(Deserialize)]
// An untagged struct variant requires named fields. A derived struct alone
// would also accept positional arrays, hiding transposed or missing keys.
#[serde(untagged, deny_unknown_fields)]
enum Placement {
    File { choice: usize, path: String },
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Reply {
    Question { clarify: String },
    Layout { files: Vec<Placement> },
}

impl Session {
    /// Rank compatible components for each operation, retaining the supplied filters.
    ///
    /// # Errors
    /// Returns an error if any request is empty or has no compatible choices.
    pub fn open(requests: Vec<SearchRequest>) -> Result<Self, String> {
        Stage::prepare(requests).map(Self)
    }

    /// Send this message to the layout agent. Choice numbers apply only to this exchange.
    #[must_use]
    pub fn offer(&self) -> Value {
        let requests = self
            .0
            .offers
            .iter()
            .map(|offer| {
                let options = offer
                    .options
                    .iter()
                    .map(|(choice, item)| {
                        json!({
                            "choice": choice, "name": item.name, "purpose": item.purpose,
                            "assumes": item.assumption, "completion": item.completion.as_str()
                        })
                    })
                    .collect::<Vec<_>>();
                json!({"need":offer.need, "options":options})
            })
            .collect::<Vec<_>>();
        json!({"requests":requests})
    }

    /// Consume a layout reply. A question ends the exchange without installing anything.
    /// Forward only the business message to the implementer.
    ///
    /// # Errors
    /// Rejects malformed messages, unoffered choices, invalid layouts, failed
    /// checks and occupied destinations. The client must supply a new directory.
    pub fn finish(
        self,
        directory: &str,
        reply: &str,
        projects: &impl ProjectTools,
    ) -> Result<Value, String> {
        let reply = serde_json::from_str(reply)
            .map_err(|_| "expected files with choice and path, or clarify")?;
        let files = match reply {
            Reply::Question { clarify } if clarify.trim().is_empty() => {
                return Err("empty question".into());
            }
            Reply::Question { clarify } => return Ok(json!({"clarify":clarify})),
            Reply::Layout { files } => files,
        };
        let selected = self.0.select(
            files
                .into_iter()
                .map(|Placement::File { choice, path }| (choice, path))
                .collect(),
        )?;
        let receipt = projects
            .deliver_stage(directory, &selected)
            .map_err(|error| error.to_string())?;
        if receipt.notes.len() != selected.len() {
            return Err("incomplete stage receipt".into());
        }
        let delivered = selected
            .iter()
            .zip(receipt.notes)
            .map(|(file, mut notes)| {
                let item = file.item();
                if item.proof.is_some() {
                    notes.push_str("\nSpecification: flatcode-dev get --verus ");
                    notes.push_str(item.pin);
                }
                json!({"path": file.path, "pin": item.pin, "notes": notes, "example": item.example})
            })
            .collect::<Vec<_>>();
        Ok(
            json!({"business":{"roots":receipt.roots,"files":delivered},"inventory":receipt.inventory}),
        )
    }
}

/// Compare staged files to a delivery retained by the coordinator. The delivery
/// must come from trusted storage outside the implementation agent's workspace.
/// A match says nothing about new caller code or project acceptance.
///
/// # Errors
/// Fails if the delivery is missing, malformed or no longer matches the project.
pub fn check(directory: &str, delivery: &str, projects: &impl ProjectTools) -> Result<(), String> {
    #[derive(Deserialize)]
    struct File {
        path: String,
    }
    #[derive(Deserialize)]
    struct Business {
        files: Vec<File>,
    }
    #[derive(Deserialize)]
    struct Delivery {
        business: Business,
        inventory: std::collections::BTreeMap<String, String>,
    }
    let saved: Delivery =
        serde_json::from_str(delivery).map_err(|_| "expected the original stage delivery")?;
    let paths = saved
        .business
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>();
    projects
        .check_stage(directory, &paths, &saved.inventory)
        .map_err(|error| error.to_string())
}

pub(super) fn dispatch(args: &[String], projects: &impl ProjectTools) -> Result<String, String> {
    if let [flag, directory] = args
        && flag == "--check"
    {
        let delivery = io::read_to_string(io::stdin()).map_err(|err| err.to_string())?;
        check(directory, &delivery, projects)?;
        return Ok("Staged files match. Run project checks separately.".into());
    }
    let (directory, needs) = args
        .split_first()
        .ok_or("expected stage NEW_DIRECTORY QUERY [--and QUERY]...")?;
    if directory.is_empty() || directory.starts_with('-') {
        return Err("expected a new stage directory".into());
    }
    let requests = needs
        .split(|arg| arg == "--and")
        .map(|clause| super::discovery::addition_request(clause, "stage"))
        .collect::<Result<_, _>>()?;
    let session = Session::open(requests)?;
    {
        let mut output = io::stdout().lock();
        writeln!(output, "{}", session.offer())
            .and_then(|()| output.flush())
            .map_err(|err| err.to_string())?;
    }
    let reply = io::read_to_string(io::stdin()).map_err(|err| err.to_string())?;
    session
        .finish(directory, &reply, projects)
        .map(|value| value.to_string())
}
