//! Isolated catalog checks and the inputs needed to replay them elsewhere.
use std::{collections::BTreeMap, io};

use crate::{
    adapters::receipts::{read_catalog, write_catalog},
    application::{
        catalog::Item,
        receipts::{CatalogInputs, CatalogRecord, CatalogTools, Contract, ReceiptError},
        transactions::Build,
        verification::{Execution, Snapshot},
    },
};

use super::{
    files, impact, impact_run, profile, proofs,
    snapshot::{LocalProjects, invalid, inventory},
};

fn observed(build: &Build) -> io::Result<CatalogInputs> {
    let Build::Library(library) = build else {
        return Err(invalid("expected a catalog library"));
    };
    let mut catalog = Snapshot {
        context: impact::context()?,
        modules: BTreeMap::new(),
    };
    let mut contracts = BTreeMap::new();
    for pin in library.pins() {
        let item = Item::lookup(pin)
            .filter(|item| item.pin == pin)
            .ok_or_else(|| invalid(format!("missing module {pin}")))?;
        catalog.modules.insert(pin.into(), impact::checks(item)?);
        contracts.insert(
            pin.to_owned(),
            Contract {
                guarantee: item.purpose.into(),
                assumption: item.assumption.into(),
                binding: item.binding.into(),
                interface: item.interface.into(),
            },
        );
    }
    let stage = tempfile::tempdir()?;
    files::materialize(stage.path(), build)?;
    let proofs = catalog
        .modules
        .values()
        .any(|checks| !checks.proofs.is_empty());
    let environment = profile::registry(stage.path(), proofs)?;
    Ok(CatalogInputs {
        root: build.pin().into(),
        catalog,
        contracts,
        files: inventory(stage.path())?,
        environment,
    })
}

fn failure(error: impl std::fmt::Display) -> ReceiptError {
    ReceiptError::Execution(error.to_string())
}

impl CatalogTools for LocalProjects {
    fn observe(&self, build: &Build) -> Result<CatalogInputs, ReceiptError> {
        observed(build).map_err(failure)
    }

    fn run(&self, build: &Build) -> Result<Execution, ReceiptError> {
        impact_run::run(build).map_err(failure)
    }

    fn check_proofs(&self, results: &Execution) -> Result<(), ReceiptError> {
        for (pin, report) in &results.proofs {
            if !proofs::matches_report(pin, report).map_err(failure)? {
                return Err(ReceiptError::IncompleteEvidence);
            }
        }
        Ok(())
    }

    fn read(&self, path: &str) -> Result<CatalogRecord, ReceiptError> {
        read_catalog(path)
    }

    fn write(&self, path: &str, record: &CatalogRecord) -> Result<String, ReceiptError> {
        write_catalog(path, record)
    }
}
