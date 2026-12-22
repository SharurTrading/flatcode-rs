use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use super::{
    Availability, Boundary, Catalog, Child, Completion, Constraint, Overflow, Package, PackagePin,
    Requirement, Slot, Variant,
};

/// Text lookup and the constraints of the selected target, if any.
#[derive(Clone, Debug)]
pub struct SearchRequest {
    /// ID, exact pin or ordinary search language.
    pub query: String,
    /// Target architectural address, when resolving a slot.
    pub(super) target: Option<String>,
    /// Required facts, including the origin of each requirement.
    pub(super) requirements: Vec<Requirement>,
    /// Restrict module results to this folder and its descendants.
    pub folder: Option<String>,
    /// Require this exact, case-sensitive identifier in the variant's advertised interface.
    pub interface_name: Option<String>,
    /// Require all of these pinned child variants in a complete, compatible composition.
    pub includes: BTreeSet<(PackagePin, String)>,
    /// Restrict results to modules before ranking and paging.
    pub modules_only: bool,
    /// Limit results to architecture roots before ranking.
    pub architectures_only: bool,
    /// Require the selected variant to advertise this completion mode.
    pub completion: Option<Completion>,
    /// Require a declared cutoff rule. Unknown values do not match.
    pub boundary: Option<Boundary>,
    /// Require a declared overflow policy.
    pub overflow: Option<Overflow>,
    /// Limit results to modules offering a direct formal check, regardless of run status.
    pub proof_only: bool,
    /// Offset within deterministically ranked results.
    pub offset: usize,
    /// Maximum result count, including rejected near matches.
    pub limit: usize,
}

impl SearchRequest {
    /// Browse the local catalog by text or exact identity.
    #[must_use]
    pub fn new(query: &str) -> Self {
        Self {
            query: query.into(),
            target: None,
            requirements: Vec::new(),
            folder: None,
            interface_name: None,
            includes: BTreeSet::new(),
            modules_only: false,
            architectures_only: false,
            completion: None,
            boundary: None,
            overflow: None,
            proof_only: false,
            offset: 0,
            limit: 12,
        }
    }

    /// Add a project or architect constraint without removing target requirements.
    pub fn add_requirement(&mut self, requirement: Requirement) {
        self.requirements.push(requirement);
    }

    /// Target address from the catalog's described slots, if supplied.
    #[must_use]
    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }

    /// Retained slot and project constraints.
    #[must_use]
    pub fn requirements(&self) -> &[Requirement] {
        &self.requirements
    }
}

/// The outcome of metadata filtering, distinct from package certification.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Compatibility {
    /// All supplied compatibility requirements match advertised facts.
    Compatible,
    /// A necessary decision or compatibility fact is missing.
    NeedsDecision,
    /// The described form is unsupported by the pilot.
    Unsupported,
    /// A hard requirement conflicts with the candidate.
    Rejected,
}

/// A compatibility explanation with the original requirement preserved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Finding {
    /// A declared fact matches the supplied requirement.
    Match(Requirement),
    /// The candidate specifies an incompatible fact.
    Mismatch {
        /// Required fact and its origin.
        required: Requirement,
        /// Candidate's conflicting fact.
        actual: Constraint,
    },
    /// A required fact is absent from the metadata.
    UnknownFact(Requirement),
    /// The architect must choose the completion mode explicitly.
    CompletionUndecided,
    /// Two supplied constraints disagree.
    Conflict(Requirement, Requirement),
    /// Exact required child or variant is absent.
    MissingChild(String),
    /// A required child dependency is circular or pins different forms of the same capability.
    CompositionConflict(String),
    /// No supported implementation is available for this variant.
    Unsupported,
}

impl Finding {
    fn status(&self) -> Compatibility {
        match self {
            Self::Match(_) => Compatibility::Compatible,
            Self::UnknownFact(_) | Self::CompletionUndecided => Compatibility::NeedsDecision,
            Self::MissingChild(_) | Self::Unsupported => Compatibility::Unsupported,
            Self::Mismatch { .. } | Self::Conflict(..) | Self::CompositionConflict(_) => {
                Compatibility::Rejected
            }
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Match(requirement) => write!(
                f,
                "fits {} from {}",
                requirement.constraint, requirement.source
            ),
            Self::Mismatch { required, actual } => write!(
                f,
                "requires {} from {}, candidate has {actual}",
                required.constraint, required.source
            ),
            Self::UnknownFact(requirement) => write!(
                f,
                "unknown {} required by {}",
                requirement.constraint, requirement.source
            ),
            Self::CompletionUndecided => {
                f.write_str("architect must choose synchronous or asynchronous completion")
            }
            Self::Conflict(left, right) => write!(
                f,
                "conflict: {} from {} versus {} from {}",
                left.constraint, left.source, right.constraint, right.source
            ),
            Self::MissingChild(child) => write!(f, "missing child {child}"),
            Self::CompositionConflict(reason) => write!(f, "composition conflict: {reason}"),
            Self::Unsupported => f.write_str("no supported local implementation for this form"),
        }
    }
}

/// A resolved child with the compatibility outcome at its owning role.
#[derive(Debug, PartialEq, Eq)]
pub struct ChildPreview<'a> {
    /// Required or optional child pin and variant, including role requirements.
    pub child: &'a Child,
    /// Additional roles referencing this exact child.
    pub shared_roles: Vec<&'a str>,
    /// Variant metadata when the child is present.
    pub variant: Option<&'a Variant>,
    /// Compatibility explanations for the child's role or roles.
    pub findings: Vec<Finding>,
}

impl ChildPreview<'_> {
    /// Compatibility based on the supplied child constraints.
    #[must_use]
    pub fn compatibility(&self) -> Compatibility {
        status(&self.findings)
    }
}

/// A ranked candidate, with required and optional composition parts separated.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchResult<'a> {
    /// Versioned package metadata.
    pub package: &'a Package,
    /// Named execution form.
    pub variant: &'a Variant,
    /// Deterministic lexical relevance (not a performance score).
    pub relevance: usize,
    /// Overall compatibility including required children.
    pub compatibility: Compatibility,
    /// Explanations for the candidate itself.
    pub findings: Vec<Finding>,
    /// Required child graph, deduplicated by exact identity.
    pub required_children: Vec<ChildPreview<'a>>,
    /// Optional parts, excluded from the required compatibility decision.
    pub optional_parts: Vec<ChildPreview<'a>>,
    /// Architecture, implementation and verification roles still left open.
    pub open_slots: Vec<&'a Slot>,
}

/// Paged results and any conflicts that blocked selection before lookup.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchReport<'a> {
    /// All matches after filtering and before paging.
    pub total_matches: usize,
    /// Global selection conflicts.
    pub conflicts: Vec<Finding>,
    /// Ranked result page.
    pub results: Vec<SearchResult<'a>>,
}

impl fmt::Display for SearchReport<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Local unpublished catalog metadata. No certification or current evidence asserted."
        )?;
        for conflict in &self.conflicts {
            writeln!(f, "{conflict}")?;
        }
        writeln!(f, "{} matches", self.total_matches)?;
        for result in &self.results {
            writeln!(
                f,
                "{} [{}] - {} ({:?}) - {} - {:?}",
                result.package.pin,
                result.variant.name,
                result.package.name,
                result.package.kind,
                result.variant.availability,
                result.compatibility
            )?;
            writeln!(
                f,
                "  {} (relevance {})",
                result.package.purpose, result.relevance
            )?;
            if let Some(recipe) = super::Recipe::lookup(&result.package.pin.to_string()) {
                for parameter in recipe.parameters {
                    writeln!(f, "  {parameter}")?;
                }
            }
            for fact in &result.variant.facts {
                writeln!(f, "  {fact}")?;
            }
            if let Some(example) = result.package.examples.first() {
                writeln!(f, "  Example: {example}")?;
            }
            for reason in &result.findings {
                writeln!(f, "  {reason}")?;
            }
            for child in &result.required_children {
                write_child(f, "required", child)?;
            }
            for child in &result.optional_parts {
                write_child(f, "optional", child)?;
            }
            for slot in &result.open_slots {
                writeln!(f, "  open {:?} slot: {}", slot.kind, slot.address)?;
                for requirement in &slot.requirements {
                    writeln!(
                        f,
                        "    {} from {}",
                        requirement.constraint, requirement.source
                    )?;
                }
            }
            for check in &result.variant.required_checks {
                writeln!(f, "  evidence outstanding: {check}")?;
            }
        }
        if self.results.is_empty() && self.conflicts.is_empty() && self.total_matches == 0 {
            writeln!(
                f,
                "No matching local capability or exact pin. Selection remains open."
            )?;
        }
        Ok(())
    }
}

fn write_child(
    f: &mut fmt::Formatter<'_>,
    category: &str,
    preview: &ChildPreview<'_>,
) -> fmt::Result {
    let child = preview.child;
    let availability = preview
        .variant
        .map_or(Availability::Unsupported, |variant| variant.availability);
    writeln!(
        f,
        "  {category}: {} [{}] for {} - {availability} - {:?}",
        child.pin,
        child.variant,
        child.slot.address,
        preview.compatibility()
    )?;
    for role in &preview.shared_roles {
        writeln!(f, "    also used by {role}")?;
    }
    for finding in &preview.findings {
        writeln!(f, "    {finding}")?;
    }
    if let Some(variant) = preview.variant {
        for check in &variant.required_checks {
            writeln!(f, "    evidence outstanding: {check}")?;
        }
    }
    Ok(())
}

impl Catalog {
    /// Discover and filter candidates. Compatibility is a metadata preview, never evidence.
    #[must_use]
    pub fn search(&self, request: &SearchRequest) -> SearchReport<'_> {
        let conflicts = conflicts(&request.requirements);
        if !conflicts.is_empty() {
            return SearchReport {
                total_matches: 0,
                conflicts,
                results: Vec::new(),
            };
        }
        let normalized = super::index::normalize(&request.query);
        let lookup = super::lookup::Lookup::new(self, request, &normalized);
        let mut results = Vec::new();
        for (pin, package) in &self.packages {
            if !request.accepts_package(package) {
                continue;
            }
            let relevance = lookup.relevance(self, pin);
            if relevance == 0 {
                continue;
            }
            for variant in &package.variants {
                if !request.accepts_variant(pin, variant)
                    || !lookup.matches_variant(package, variant)
                {
                    continue;
                }
                let mut hit = self.preview(package, variant, relevance, request);
                hit.relevance = relevance.saturating_add(lookup.composition_bonus(self, &hit));
                if request.includes.is_empty() || hit.covers(&request.includes) {
                    results.push(hit);
                }
            }
        }
        results.sort_by(|left, right| {
            let incompatible =
                |status| matches!(status, Compatibility::Rejected | Compatibility::Unsupported);
            incompatible(left.compatibility)
                .cmp(&incompatible(right.compatibility))
                .then_with(|| right.relevance.cmp(&left.relevance))
                .then_with(|| left.compatibility.cmp(&right.compatibility))
                .then_with(|| lookup.compare_scope(request, left, right))
                .then_with(|| left.package.pin.cmp(&right.package.pin))
                .then_with(|| left.variant.name.cmp(&right.variant.name))
        });
        SearchReport {
            total_matches: results.len(),
            conflicts,
            results: results
                .into_iter()
                .skip(request.offset)
                .take(request.limit)
                .collect(),
        }
    }

    // All requested roots share one version and variant selection per capability.
    pub(crate) fn module_graph(
        &self,
        roots: impl Iterator<Item = PackagePin>,
    ) -> Option<Vec<(&PackagePin, &Variant)>> {
        let mut graph = Composition::new(self);
        for pin in roots {
            let package = self.packages.get(&pin)?;
            let [variant] = package.variants.as_slice() else {
                return None;
            };
            if let Some((selected, form)) = graph.selected.get(pin.id.as_str()) {
                if *selected != &pin || form.name != variant.name {
                    return None;
                }
            } else {
                graph.expand(&package.pin, variant);
            }
        }
        if !graph.open.is_empty()
            || graph
                .required
                .iter()
                .any(|part| part.compatibility() != Compatibility::Compatible)
        {
            return None;
        }
        Some(graph.selected.into_values().collect())
    }

    pub(super) fn preview<'a>(
        &'a self,
        package: &'a Package,
        variant: &'a Variant,
        relevance: usize,
        request: &SearchRequest,
    ) -> SearchResult<'a> {
        let mut findings = filter(variant, &request.requirements);
        if (request.target.is_some() || package.variants.len() > 1)
            && variant
                .facts
                .iter()
                .any(|fact| matches!(fact, Constraint::Completion(_)))
            && !request
                .requirements
                .iter()
                .any(|requirement| matches!(requirement.constraint, Constraint::Completion(_)))
        {
            findings.push(Finding::CompletionUndecided);
        }
        let mut composition = Composition::new(self);
        composition.expand(&package.pin, variant);
        let compatibility = composition
            .required
            .iter()
            .map(ChildPreview::compatibility)
            .fold(status(&findings), Compatibility::max);
        SearchResult {
            package,
            variant,
            relevance,
            compatibility,
            findings,
            required_children: composition.required,
            optional_parts: composition.optional,
            open_slots: composition.open,
        }
    }
}

fn status(findings: &[Finding]) -> Compatibility {
    findings
        .iter()
        .map(Finding::status)
        .max()
        .unwrap_or(Compatibility::Compatible)
}

fn conflicts(requirements: &[Requirement]) -> Vec<Finding> {
    let mut conflicts = Vec::new();
    for (index, requirement) in requirements.iter().enumerate() {
        for other in requirements.iter().skip(index.saturating_add(1)) {
            if requirement.constraint.conflicts_with(&other.constraint) {
                conflicts.push(Finding::Conflict(requirement.clone(), other.clone()));
            }
        }
    }
    conflicts
}

fn filter(variant: &Variant, requirements: &[Requirement]) -> Vec<Finding> {
    let mut findings = conflicts(requirements);
    for requirement in requirements {
        let required = &requirement.constraint;
        if variant.facts.contains(required) {
            findings.push(Finding::Match(requirement.clone()));
        } else if let Some(actual) = variant
            .facts
            .iter()
            .find(|fact| required.conflicts_with(fact))
        {
            findings.push(Finding::Mismatch {
                required: requirement.clone(),
                actual: actual.clone(),
            });
        } else {
            findings.push(Finding::UnknownFact(requirement.clone()));
        }
    }
    if variant.availability == Availability::Unsupported {
        findings.push(Finding::Unsupported);
    }
    findings
}

struct Composition<'a> {
    catalog: &'a Catalog,
    path: Vec<&'a PackagePin>,
    selected: BTreeMap<&'a str, (&'a PackagePin, &'a Variant)>,
    required: Vec<ChildPreview<'a>>,
    optional: Vec<ChildPreview<'a>>,
    open: Vec<&'a Slot>,
}

impl<'a> Composition<'a> {
    fn new(catalog: &'a Catalog) -> Self {
        Self {
            catalog,
            path: Vec::new(),
            selected: BTreeMap::new(),
            required: Vec::new(),
            optional: Vec::new(),
            open: Vec::new(),
        }
    }

    fn expand(&mut self, pin: &'a PackagePin, variant: &'a Variant) {
        self.selected.insert(&pin.id, (pin, variant));
        self.path.push(pin);
        self.open.extend(&variant.open_slots);
        for child in &variant.required_children {
            self.require(child);
        }
        let optional: Vec<_> = variant
            .optional_parts
            .iter()
            .map(|child| self.resolve(child))
            .collect();
        self.optional.extend(optional);
        self.path.pop();
    }

    fn resolve(&self, child: &'a Child) -> ChildPreview<'a> {
        let variant = self.catalog.packages.get(&child.pin).and_then(|package| {
            package
                .variants
                .iter()
                .find(|variant| variant.name == child.variant)
        });
        let findings = variant.map_or_else(
            || {
                vec![Finding::MissingChild(format!(
                    "{} [{}]",
                    child.pin, child.variant
                ))]
            },
            |variant| filter(variant, &child.slot.requirements),
        );
        ChildPreview {
            child,
            shared_roles: Vec::new(),
            variant,
            findings,
        }
    }

    fn require(&mut self, child: &'a Child) {
        let mut preview = self.resolve(child);
        if self.path.contains(&&child.pin) {
            preview.findings.push(Finding::CompositionConflict(format!(
                "cyclic dependency through {}",
                child.pin
            )));
            self.required.push(preview);
            return;
        }
        if let Some((pin, variant)) = self.selected.get(child.pin.id.as_str()) {
            let variant = &variant.name;
            if *pin != &child.pin || *variant != child.variant {
                preview.findings.push(Finding::CompositionConflict(format!(
                    "{pin} [{variant}] and {} [{}] occupy the same capability",
                    child.pin, child.variant
                )));
                self.required.push(preview);
                return;
            }
            if let Some(previous) = self
                .required
                .iter_mut()
                .find(|item| item.child.pin == child.pin && item.child.variant == child.variant)
            {
                previous.shared_roles.push(&child.slot.address);
                previous.findings.extend(preview.findings);
            } else {
                // An explicitly selected root also serves this role.
                self.required.push(preview);
            }
            return;
        }
        let variant = preview.variant;
        self.required.push(preview);
        if let Some(variant) = variant {
            self.expand(&child.pin, variant);
        }
    }
}

impl SearchResult<'_> {
    /// The optional formal check offered by this local module, independent of its run status.
    #[must_use]
    pub fn proof_available(&self) -> Option<&'static str> {
        super::Item::proof_for(&self.package.pin, self.variant)
    }
}
