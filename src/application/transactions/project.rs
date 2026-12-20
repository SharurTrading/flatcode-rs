use std::{collections::BTreeSet, error::Error, fmt};

use super::{Application, Library, StageFile, StageReceipt};
use crate::application::{
    Bindings,
    catalog::{Catalog, Compatibility, Item, Recipe, SearchRequest},
};

/// Fully specified inputs to a project build.
#[derive(Debug, PartialEq, Eq)]
pub enum Build {
    /// An isolated package binding.
    Pages(Bindings),
    /// A set of independently tested modules.
    Library(Library),
    /// A validated selection from an embedded application recipe.
    Application(Application),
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
        match pin {
            "numeric.floor_div" | "numeric.floor_div@1.0.0" => match args {
                [] => Ok(Self::Pages(Bindings::job_list())),
                [function, dividend, divisor, quotient] => Ok(Self::Pages(Bindings {
                    function: function.clone(),
                    dividend: dividend.clone(),
                    divisor: divisor.clone(),
                    quotient: quotient.clone(),
                })),
                _ => Err(SelectionError("supply all four binding names or none")),
            },
            _ => {
                let recipe = Recipe::lookup(pin)
                    .ok_or(SelectionError("unknown or non-assemblable package version"))?;
                Application::bind(recipe, args).map(Self::Application)
            }
        }
    }

    /// Revalidate only the canonical encoding emitted into a snapshot.
    pub(crate) fn restore(pin: &str, args: &[String]) -> Result<Self, SelectionError> {
        let build = if Recipe::lookup(pin).is_some() {
            let mut options = Vec::new();
            for pair in args.chunks(2) {
                let [flag, value] = pair else {
                    return Err(SelectionError("incomplete snapshot option"));
                };
                options.push(format!("{flag}={value}"));
            }
            Self::select(pin, &options)?
        } else {
            Self::select(pin, args)?
        };
        if pin != build.pin() || args != build.parameters() {
            return Err(SelectionError("noncanonical snapshot inputs"));
        }
        Ok(build)
    }

    /// Exact capability selected by this build.
    #[must_use]
    pub fn pin(&self) -> &'static str {
        match self {
            Self::Library(library) => library.primary.pin,
            Self::Pages(_) => crate::application::Pages::PIN,
            Self::Application(application) => application.recipe.pin,
        }
    }

    /// Resolve the exact local dependency graph and bind every implementation slot.
    ///
    /// # Errors
    /// Rejects unsupported, missing or ambiguous components and unknown obligations.
    pub(crate) fn composition(&self) -> Result<Resolution, SelectionError> {
        if let Self::Library(library) = self {
            return Ok(library.composition());
        }
        let catalog = Catalog::pilot().map_err(|_| SelectionError("invalid catalog"))?;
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
        let pending_review = match self {
            Self::Application(application) => {
                application.resolve(&result.open_slots, &mut checks, &mut selections)?
            }
            _ if result.open_slots.is_empty() => BTreeSet::new(),
            _ => return Err(SelectionError("unbound implementation slot")),
        };
        selections.sort();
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
            Self::Application(application) => application.parameters(),
        }
    }
}

/// Unsupported or incomplete project selection.
#[derive(Debug, PartialEq, Eq)]
pub struct SelectionError(pub(super) &'static str);

impl fmt::Display for SelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl Error for SelectionError {}

/// File to extract from the selected component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    /// Prefer the checked private caller variant when the component supplies one.
    AutomaticSource,
    /// Implementation, required helpers and local tests.
    Source,
    /// A narrower, privately integrated source variant with its own checks.
    PrivateSource,
    /// Implementation with optional reuse of matching local test evidence.
    ReuseSource,
    /// Standalone verification unit for a component that supplies one.
    Specification,
}

/// Keep guidance out of the source stream.
pub struct Export {
    /// Only present when the caller requested standard output.
    pub source: Option<String>,
    /// Scope of the checks and any additional project requirements.
    pub notes: String,
}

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
    /// Tracks a single local validation attempt.
    type Checks: crate::application::verification::CheckSession<
            Failure = <Self::Stage as ProjectStore>::Failure,
        >;
    /// Inventory current catalog inputs or load a prior advisory inventory.
    ///
    /// # Errors
    /// Rejects unavailable inputs and malformed inventories.
    fn validation_inputs(
        &self,
        prior: Option<&str>,
    ) -> Result<crate::application::verification::Snapshot, <Self::Stage as ProjectStore>::Failure>;

    /// Start a check attempt and invalidate the previous entry until completion.
    ///
    /// # Errors
    /// Reports local evidence store failures.
    fn begin_checks(
        &self,
        library: Library,
        mode: crate::application::verification::CheckMode,
    ) -> Result<Self::Checks, <Self::Stage as ProjectStore>::Failure>;

    /// Read the current project's managed dependency, if present.
    ///
    /// # Errors
    /// Rejects unsupported projects, name conflicts and changed managed files.
    fn attached(&self) -> Result<Option<Build>, <Self::Stage as ProjectStore>::Failure>;

    /// Verify and link an existing selection to the requesting package.
    ///
    /// # Errors
    /// Returns an error if the dependency or evidence has changed.
    fn reuse_attached(
        &self,
        stage: &Self::Stage,
    ) -> Result<(), <Self::Stage as ProjectStore>::Failure>;

    /// Connect a validated library to the current project.
    ///
    /// # Errors
    /// Rejects changed inputs, occupied paths or failed installation.
    fn attach(
        &self,
        stage: Self::Stage,
        previous: Option<&Self::Stage>,
    ) -> Result<(), <Self::Stage as ProjectStore>::Failure>;

    /// Return a candidate source with supported machine-applicable edits, without installation.
    ///
    /// # Errors
    /// Rejects invalid input, unsupported edits and failed language checks.
    fn suggest_fixes(
        &self,
        path: &str,
        modules: Option<&Library>,
    ) -> Result<String, <Self::Stage as ProjectStore>::Failure>;

    /// Run a separate, locally supported proof against a pinned module.
    /// Optionally require a matching assembled project.
    ///
    /// # Errors
    /// Returns an error for a stale project, missing specification or unsuccessful verifier.
    fn prove_component(
        &self,
        library: &Library,
        directory: Option<&str>,
    ) -> Result<String, <Self::Stage as ProjectStore>::Failure>;

    /// Validate a proposed layout, check each export and install the complete stage.
    ///
    /// # Errors
    /// Rejects invalid paths, failed checks and occupied destinations.
    fn deliver_stage(
        &self,
        directory: &str,
        files: &[StageFile],
    ) -> Result<StageReceipt, <Self::Stage as ProjectStore>::Failure>;

    /// Check that every staged input still matches the coordinator's saved inventory.
    /// Caller files are outside this check.
    ///
    /// # Errors
    /// Rejects an incomplete inventory or any missing, linked or changed staged file.
    fn check_stage(
        &self,
        directory: &str,
        paths: &[&str],
        inventory: &std::collections::BTreeMap<String, String>,
    ) -> Result<(), <Self::Stage as ProjectStore>::Failure>;

    /// Extract one component for placement in a caller-owned module.
    ///
    /// # Errors
    /// Rejects missing artifacts, failed checks and occupied destinations.
    fn export_component(
        &self,
        library: &Library,
        kind: ExportKind,
        path: Option<&str>,
    ) -> Result<Export, <Self::Stage as ProjectStore>::Failure>;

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
