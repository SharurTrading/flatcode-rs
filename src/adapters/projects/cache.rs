//! Disposable local evidence. The user account is the trust boundary for this development cache.
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use tempfile::NamedTempFile;

use crate::application::{
    catalog::Item,
    transactions::{Build, Library},
    verification::{CheckMode, CheckSession, Execution},
};

use super::{
    files, impact, impact_run, profile, proofs,
    snapshot::{digest, invalid, inventory},
};

/// One isolated check selection, with an optional per-user evidence slot.
pub struct LocalChecks {
    build: Build,
    slot: Option<Slot>,
    candidate: Option<Candidate>,
}

struct Candidate {
    inputs: String,
    bytes: Vec<u8>,
}

pub(super) struct Slot {
    _lock: fs::File,
    record: PathBuf,
    prior: Vec<u8>,
}

pub(super) fn fingerprint(value: &impl serde::Serialize) -> io::Result<String> {
    digest(serde_json::to_vec(value)?.as_slice())
}

fn observe(build: &Build) -> io::Result<String> {
    let Build::Library(library) = build else {
        return Err(invalid("expected a catalog library"));
    };
    let mut inputs = Vec::new();
    for pin in library.pins() {
        let item = Item::lookup(pin)
            .filter(|item| item.pin == pin)
            .ok_or_else(|| invalid(format!("missing catalog pin {pin}")))?;
        inputs.push((pin, impact::checks(item)?));
    }
    let proofs = inputs.iter().any(|(_, checks)| !checks.proofs.is_empty());
    let stage = tempfile::tempdir()?;
    files::materialize(stage.path(), build)?;
    let environment = profile::observe(stage.path(), proofs)?;
    fingerprint(&(
        impact::context()?,
        inputs,
        environment,
        inventory(stage.path())?,
    ))
}

impl LocalChecks {
    pub(super) fn open(library: Library, mode: CheckMode) -> io::Result<Self> {
        let pins = library.pins().collect::<std::collections::BTreeSet<_>>();
        let slot = Slot::open("impact-v1", &fingerprint(&pins)?, mode)?;
        Ok(Self {
            build: Build::Library(library),
            slot,
            candidate: None,
        })
    }
}

impl CheckSession for LocalChecks {
    type Failure = io::Error;

    fn previous(&mut self) -> io::Result<Option<Execution>> {
        let Some(slot) = &self.slot else {
            return Ok(None);
        };
        let inputs = observe(&self.build)?;
        let mut candidate = Candidate {
            inputs,
            bytes: Vec::new(),
        };
        let previous = slot.load_execution(&mut candidate)?;
        self.candidate = Some(candidate);
        Ok(previous)
    }

    fn run(&mut self) -> io::Result<Execution> {
        if let Some(slot) = &mut self.slot {
            slot.invalidate();
        }
        if let Some(candidate) = &mut self.candidate {
            candidate.bytes.clear();
        }
        let results = impact_run::run(&self.build)?;
        if let Some(candidate) = &mut self.candidate {
            if observe(&self.build)? != candidate.inputs {
                return Err(invalid("validation inputs changed during execution"));
            }
            candidate.bytes = serde_json::to_vec(&results)?;
        }
        Ok(results)
    }

    fn finish(self) -> io::Result<()> {
        if let (Some(slot), Some(candidate)) = (self.slot, self.candidate) {
            slot.commit(&candidate.inputs, &candidate.bytes)?;
        }
        Ok(())
    }
}

impl Slot {
    pub(super) fn open(
        namespace: &str,
        selection: &str,
        mode: CheckMode,
    ) -> io::Result<Option<Self>> {
        let Some(directory) = directory(namespace, mode)? else {
            return Ok(None);
        };
        let path = directory.join(selection);
        let record = path.with_extension("json");
        let mut options = fs::File::options();
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options
                .mode(0o600)
                .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed());
        }
        let lock = options
            .create(true)
            .read(true)
            .append(true)
            .open(path.with_extension("lock"))?;
        if !lock.metadata()?.is_file() {
            return Err(invalid("expected a regular cache lock"));
        }
        lock.lock()?;
        // Withdraw the stamp before even probing tools. A failed or killed run leaves no hit.
        let stamp = path.with_extension("stamp");
        let prior = read_regular(&stamp);
        remove(&stamp)?;
        let prior = prior?.unwrap_or_default();
        if mode == CheckMode::Fresh {
            remove(&record)?;
        }
        Ok(Some(Self {
            _lock: lock,
            record,
            prior,
        }))
    }

    pub(super) fn load(&self, inputs: &str) -> io::Result<Option<Vec<u8>>> {
        if self.prior.len() != 64 {
            return Ok(None);
        }
        let Some(bytes) = read_regular(&self.record)? else {
            return Ok(None);
        };
        if fingerprint(&(inputs, digest(bytes.as_slice())?))?.as_bytes() != self.prior {
            return Ok(None);
        }
        Ok(Some(bytes))
    }

    fn load_execution(&self, candidate: &mut Candidate) -> io::Result<Option<Execution>> {
        let Some(bytes) = self.load(&candidate.inputs)? else {
            return Ok(None);
        };
        let Ok(results) = serde_json::from_slice::<Execution>(&bytes) else {
            return Ok(None);
        };
        for (pin, report) in &results.proofs {
            if !proofs::matches_report(pin, report)? {
                return Ok(None);
            }
        }
        candidate.bytes = bytes;
        Ok(Some(results))
    }

    pub(super) fn invalidate(&mut self) {
        self.prior.clear();
    }

    pub(super) fn commit(&self, inputs: &str, bytes: &[u8]) -> io::Result<()> {
        if bytes.is_empty() {
            return Err(invalid("no completed local execution"));
        }
        let stamp = fingerprint(&(inputs, digest(bytes)?))?;
        if stamp.as_bytes() != self.prior {
            publish(&self.record, bytes)?;
        }
        publish(&self.record.with_extension("stamp"), stamp.as_bytes())
    }
}

fn publish(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let directory = path
        .parent()
        .ok_or_else(|| invalid("missing cache directory"))?;
    let mut file = NamedTempFile::new_in(directory)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

fn read_regular(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match path.symlink_metadata() {
        Ok(info) if info.is_file() => fs::read(path).map(Some),
        Ok(_) => Err(invalid("expected a regular local evidence file")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn directory(namespace: &str, mode: CheckMode) -> io::Result<Option<PathBuf>> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    let mut path = std::env::home_dir()
        .filter(|path| path.is_absolute())
        .ok_or_else(|| invalid("missing absolute home directory"))?;
    for part in [".flatcode", "cache", namespace] {
        path.push(part);
        if mode == CheckMode::Reuse {
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                result => result?,
            }
        }
        let info = match path.symlink_metadata() {
            Err(error) if mode == CheckMode::Fresh && error.kind() == io::ErrorKind::NotFound => {
                return Ok(None);
            }
            result => result?,
        };
        if !info.is_dir()
            || info.uid() != rustix::process::geteuid().as_raw()
            || info.mode() & 0o022 != 0
        {
            return Err(invalid("unsafe local evidence directory"));
        }
    }
    Ok(Some(path))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn directory(_namespace: &str, mode: CheckMode) -> io::Result<Option<PathBuf>> {
    match mode {
        CheckMode::Fresh => Ok(None),
        CheckMode::Reuse => Err(invalid("local evidence storage requires Linux or macOS")),
    }
}
