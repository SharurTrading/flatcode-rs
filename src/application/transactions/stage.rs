//! Keep proposed paths separate from the immutable selection behind each choice.
use std::collections::{BTreeMap, BTreeSet};

use super::Library;
use crate::application::catalog::{Catalog, Compatibility, Item, SearchRequest};

/// A resolved component and proposed location within a new stage.
pub struct StageFile {
    /// Caller-relative path. The language adapter validates the entire layout.
    pub path: String,
    /// Single selected root and its prerequisites.
    pub library: Library,
}

/// Evidence returned to the coordinator after all requested files are installed.
pub struct StageReceipt {
    /// Top-level modules the application must connect.
    pub roots: Vec<String>,
    /// Per-file checks and integration notes in request order.
    pub notes: Vec<String>,
    /// Content fingerprints for checking the supplied files after integration.
    pub inventory: BTreeMap<String, String>,
}

impl StageFile {
    pub(crate) fn item(&self) -> &'static Item {
        self.library.primary
    }
}

pub(crate) struct Offer {
    pub need: String,
    pub options: BTreeMap<usize, &'static Item>,
}

pub(crate) struct Stage {
    pub offers: Vec<Offer>,
}

impl Stage {
    pub fn prepare(requests: Vec<SearchRequest>) -> Result<Self, String> {
        if requests.is_empty() {
            return Err("expected a stage request".into());
        }
        let catalog = Catalog::pilot().map_err(|error| error.to_string())?;
        let mut ids = 1..;
        let mut offers = Vec::new();
        for mut request in requests {
            if request.query.trim().is_empty() {
                return Err("expected a capability for each request".into());
            }
            request.modules_only = true;
            request.limit = 3;
            let report = catalog.search(&request);
            let options: BTreeMap<_, _> = report
                .results
                .iter()
                .filter_map(|hit| {
                    if hit.compatibility != Compatibility::Compatible || !hit.open_slots.is_empty()
                    {
                        return None;
                    }
                    let item = Item::lookup(&hit.package.pin.to_string())?;
                    Some((ids.next()?, item))
                })
                .collect();
            if options.is_empty() {
                return Err(format!("no compatible component for {}", request.query));
            }
            offers.push(Offer {
                need: request.query,
                options,
            });
        }
        Ok(Self { offers })
    }

    // A reply consumes one live offer. Never re-rank or fall back to another pin.
    pub fn select(self, reply: Vec<(usize, String)>) -> Result<Vec<StageFile>, String> {
        if reply.len() != self.offers.len() {
            return Err("expected one file per request in order".into());
        }
        let mut pins = BTreeSet::new();
        self.offers
            .into_iter()
            .zip(reply)
            .map(|(offer, (id, path))| {
                let item = offer
                    .options
                    .get(&id)
                    .ok_or("choice was not offered for this request")?;
                if !pins.insert(item.pin) {
                    return Err("duplicate selection, share one module across callers".into());
                }
                let library = Library::select(item, &[]).map_err(|error| error.to_string())?;
                Ok(StageFile { path, library })
            })
            .collect()
    }
}
