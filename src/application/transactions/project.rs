use std::{collections::BTreeSet, error::Error, fmt};

use super::Library;
use crate::application::{
    Bindings,
    catalog::{Catalog, Compatibility, Item, SearchRequest},
};

/// Entry points that share the same job lifecycle and scheduling policy.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum JobApp {
    /// One headless demonstration of the queue.
    Runner,
    /// The runner with an interactive command service.
    Service,
    /// The desktop client and its headless service.
    Desktop,
}

/// Fully specified inputs to a project build.
#[derive(Debug, PartialEq, Eq)]
pub enum Build {
    /// An isolated package binding.
    Pages(Bindings),
    /// A set of independently tested modules.
    Library(Library),
    /// A job application with an optional upper bound on automatic eligibility.
    Jobs {
        /// Which entry points to include.
        app: JobApp,
        /// Last eligible delay from the scheduled instant, inclusive.
        window_ms: Option<u64>,
        /// Optional product name for the desktop workspace.
        title: Option<String>,
    },
}

pub(crate) struct Resolution {
    pub components: Vec<String>,
    pub checks: BTreeSet<String>,
    pub pending_review: BTreeSet<String>,
}

impl Build {
    /// Resolve local aliases and exact versions. Reject incomplete selections.
    ///
    /// # Errors
    /// Returns a usage diagnostic for an unknown pin, slot or parameter.
    pub fn select(pin: &str, args: &[String]) -> Result<Self, SelectionError> {
        if let Some(item) = Item::lookup(pin) {
            return Library::select(item, args).map(Self::Library);
        }
        let app = match pin {
            "numeric.floor_div" | "numeric.floor_div@1.0.0" => {
                return match args {
                    [] => Ok(Self::Pages(Bindings::job_list())),
                    [function, dividend, divisor, quotient] => Ok(Self::Pages(Bindings {
                        function: function.clone(),
                        dividend: dividend.clone(),
                        divisor: divisor.clone(),
                        quotient: quotient.clone(),
                    })),
                    _ => Err(SelectionError("supply all four binding names or none")),
                };
            }
            "job.runner" | "job.runner@0.1.0" => JobApp::Runner,
            "job.service" | "job.service@0.1.0" => JobApp::Service,
            "job.egui" | "job.egui@0.1.0" => JobApp::Desktop,
            _ => return Err(SelectionError("unknown or non-assemblable package version")),
        };
        let mut window_ms = None;
        let mut title = None;
        for pair in args.chunks(2) {
            match pair {
                [flag, value] if flag == "--window-ms" && window_ms.is_none() => {
                    window_ms = Some(value.parse::<u64>().ok().filter(|delay| *delay > 0).ok_or(
                        SelectionError("expected positive milliseconds in digits only, e.g. 60000"),
                    )?);
                }
                [flag, value] if app == JobApp::Desktop && flag == "--title" && title.is_none() => {
                    if value.trim().is_empty()
                        || value.chars().count() > 24
                        || value.chars().any(char::is_control)
                    {
                        return Err(SelectionError(
                            "expected a workspace name of 1 to 24 visible characters",
                        ));
                    }
                    title = Some(value.trim().to_owned());
                }
                _ => {
                    return Err(SelectionError(
                        "invalid, unsupported or duplicate project option",
                    ));
                }
            }
        }
        Ok(Self::Jobs {
            app,
            window_ms,
            title,
        })
    }

    /// Exact capability selected by this build.
    #[must_use]
    pub fn pin(&self) -> &'static str {
        match self {
            Self::Library(library) => library.primary.pin,
            Self::Pages(_) => crate::application::Pages::PIN,
            Self::Jobs {
                app: JobApp::Runner,
                ..
            } => "job.runner@0.1.0",
            Self::Jobs {
                app: JobApp::Service,
                ..
            } => "job.service@0.1.0",
            Self::Jobs {
                app: JobApp::Desktop,
                ..
            } => "job.egui@0.1.0",
        }
    }

    /// Resolve the exact local dependency graph and bind every implementation slot.
    ///
    /// # Errors
    /// Rejects unsupported, missing or ambiguous components and unknown obligations.
    pub(crate) fn composition(&self) -> Result<Resolution, SelectionError> {
        let catalog = Catalog::pilot().map_err(|_| SelectionError("invalid catalog"))?;
        if let Self::Library(library) = self {
            return library.resolve(&catalog);
        }
        let report = catalog.search(&SearchRequest::new(self.pin()));
        let [result] = report.results.as_slice() else {
            return Err(SelectionError("missing or ambiguous root"));
        };
        if result.compatibility != Compatibility::Compatible {
            return Err(SelectionError("incompatible component graph"));
        }
        let mut checks: BTreeSet<_> = result.variant.required_checks.iter().cloned().collect();
        let mut selections = vec![format!("{}#{}", self.pin(), result.variant.name)];
        for part in &result.required_children {
            if part.compatibility() != Compatibility::Compatible {
                return Err(SelectionError("incompatible child"));
            }
            let variant = part
                .variant
                .ok_or(SelectionError("missing child variant"))?;
            checks.extend(variant.required_checks.iter().cloned());
            selections.push(format!("{}#{}", part.child.pin, part.child.variant));
        }
        for slot in &result.open_slots {
            match (self, slot.address.as_str()) {
                (Self::Jobs { window_ms, .. }, "job_runner.scheduler.is_due") => {
                    if window_ms.is_some() {
                        checks.insert("inclusive eligibility window".into());
                    }
                    let rule = window_ms
                        .map_or_else(|| "at-or-after".to_owned(), |ms| format!("within-{ms}-ms"));
                    selections.push(format!("{}={rule}", slot.address));
                }
                _ => return Err(SelectionError("unbound implementation slot")),
            }
        }
        selections.sort();
        let mut pending_review = BTreeSet::new();
        for visual in [
            "native window controls remain available",
            "drag space excludes actions",
            "visible focus",
        ] {
            if checks.remove(visual) {
                pending_review.insert(visual.into());
            }
        }
        Ok(Resolution {
            components: selections,
            checks,
            pending_review,
        })
    }

    /// Canonical inputs for reconstruction.
    #[must_use]
    pub fn parameters(&self) -> Vec<String> {
        match self {
            Self::Library(library) => library.parameters(),
            Self::Pages(b) => vec![
                b.function.clone(),
                b.dividend.clone(),
                b.divisor.clone(),
                b.quotient.clone(),
            ],
            Self::Jobs {
                window_ms, title, ..
            } => {
                let mut args = Vec::new();
                if let Some(ms) = window_ms {
                    args.extend(["--window-ms".into(), ms.to_string()]);
                }
                if let Some(name) = title {
                    args.extend(["--title".into(), name.clone()]);
                }
                args
            }
        }
    }
}

/// Unsupported or incomplete project selection.
#[derive(Debug)]
pub struct SelectionError(pub(super) &'static str);

impl fmt::Display for SelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl Error for SelectionError {}

/// Workspace operations for an isolated, disposable project.
pub trait ProjectStore {
    /// A failure preparing, checking or installing the project.
    type Failure: Error;
    /// Validate the materialized source and retain its evidence.
    ///
    /// # Errors
    /// Returns a failure for any unavailable or unsuccessful required check.
    fn validate(&mut self) -> Result<(), Self::Failure>;
    /// Compare the staged inputs and evidence with an existing snapshot.
    ///
    /// # Errors
    /// Rejects missing, stale or changed files.
    fn compare(&self, directory: &str) -> Result<(), Self::Failure>;
    /// Commit and atomically install only a new project.
    ///
    /// # Errors
    /// Rejects an occupied destination or failed commit.
    fn install(self, directory: &str) -> Result<String, Self::Failure>;
}

/// Creates isolated workspaces and reads proposed reconstruction inputs.
pub trait ProjectTools {
    /// An isolated project owned by this operation.
    type Stage: ProjectStore;
    /// Read one embedded implementation, including its checks, without running it.
    ///
    /// # Errors
    /// Fails for missing or unsupported source.
    fn preview_component(
        &self,
        library: &Library,
    ) -> Result<String, <Self::Stage as ProjectStore>::Failure>;
    /// Fail early when installation would replace existing work.
    ///
    /// # Errors
    /// Returns an error if the destination is occupied or inaccessible.
    fn check_destination(
        &self,
        directory: &str,
    ) -> Result<(), <Self::Stage as ProjectStore>::Failure>;
    /// Resolve an untrusted lock back to one supported selection.
    ///
    /// # Errors
    /// Returns a failure for inaccessible or invalid metadata.
    fn load(&self, directory: &str) -> Result<Build, <Self::Stage as ProjectStore>::Failure>;
    /// Materialize only the selected, embedded sources.
    ///
    /// # Errors
    /// Rejects invalid names, missing tools and incomplete inputs.
    fn stage(&self, build: &Build) -> Result<Self::Stage, <Self::Stage as ProjectStore>::Failure>;
}

/// Verify a new project and save its first commit. Existing destinations are immutable.
///
/// # Errors
/// Propagates staging, validation and installation errors.
pub fn assemble<T: ProjectTools>(
    tools: &T,
    build: &Build,
    directory: &str,
) -> Result<String, <T::Stage as ProjectStore>::Failure> {
    tools.check_destination(directory)?;
    let mut stage = tools.stage(build)?;
    stage.validate()?;
    stage.install(directory)
}

/// Rebuild a project independently, without running any code supplied by the checkout.
///
/// # Errors
/// Rejects altered inputs, failed checks and mismatched evidence.
pub fn replay<T: ProjectTools>(
    tools: &T,
    directory: &str,
) -> Result<Build, <T::Stage as ProjectStore>::Failure> {
    let build = tools.load(directory)?;
    let mut stage = tools.stage(&build)?;
    stage.validate()?;
    stage.compare(directory)?;
    Ok(build)
}
