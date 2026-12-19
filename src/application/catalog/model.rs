use std::fmt;

/// A locally indexed version, independent of its filesystem location.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PackagePin {
    /// Stable capability identifier.
    pub id: String,
    /// Exact release version.
    pub version: String,
}

impl PackagePin {
    /// Construct a requested identity; the catalog checks it on indexing.
    #[must_use]
    pub fn new(id: &str, version: &str) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
        }
    }
}

impl fmt::Display for PackagePin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.id, self.version)
    }
}

/// Availability of a variant in the local development catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    /// An inspectable local fixture.
    LocalFixture,
    /// A development demonstration of a capability.
    Demo,
    /// A described form for which the pilot has no supported implementation.
    Unsupported,
}

impl fmt::Display for Availability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LocalFixture => "local fixture (unpublished)",
            Self::Demo => "local demo (unpublished)",
            Self::Unsupported => "unsupported (unpublished)",
        })
    }
}

/// How an operation completes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    /// Returns its result on the call.
    Synchronous,
    /// Delivers its result asynchronously.
    Asynchronous,
}

impl Completion {
    /// Stable filter value shared by discovery and handoffs.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Synchronous => "sync",
            Self::Asynchronous => "async",
        }
    }
}

/// Whether equality at the contract's cutoff is included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    /// Include the cutoff.
    Inclusive,
    /// Exclude the cutoff.
    Exclusive,
}

/// Response to an unrepresentable arithmetic result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    /// Report an error.
    Reject,
    /// Clamp to a representable bound.
    Saturate,
    /// Signal absence of a representable answer.
    ReturnNone,
}

/// Whether the caller's thread may wait for progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocking {
    /// Can block the calling thread.
    MayBlock,
    /// Does not block the calling thread.
    Nonblocking,
}

/// Named dimensions for package, port and project constraints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attribute {
    /// Capability provided or required.
    Capability,
    /// Implementation language.
    Language,
    /// Application framework.
    Framework,
    /// Port or operation interface.
    Interface,
    /// Input representation.
    Input,
    /// Output representation.
    Output,
    /// Architectural state owner.
    Owner,
    /// Capacity policy.
    Capacity,
    /// Cancellation semantics.
    Cancellation,
    /// Shutdown semantics.
    Shutdown,
    /// Thread mobility requirement.
    ThreadMobility,
    /// Executor requirement.
    Executor,
    /// An allowed or required dependency.
    Dependency,
    /// Named contract requirement.
    Contract,
    /// An assumption required by a contract.
    Assumption,
    /// A named resource limit.
    ResourceLimit,
}

impl Attribute {
    fn single_value(self) -> bool {
        !matches!(
            self,
            Self::Dependency | Self::Contract | Self::Assumption | Self::ResourceLimit
        )
    }
}

/// A typed compatibility fact or requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Constraint {
    /// Completion mode.
    Completion(Completion),
    /// Treatment of equality at a cutoff.
    Boundary(Boundary),
    /// Treatment of arithmetic overflow.
    Overflow(Overflow),
    /// Blocking behavior.
    Blocking(Blocking),
    /// An exact named contract or structural property.
    Attribute {
        /// Dimension of the property.
        attribute: Attribute,
        /// Value from the corresponding contract or manifest.
        value: String,
    },
}

impl Constraint {
    /// Construct a named structural or contract constraint.
    #[must_use]
    pub fn attribute(attribute: Attribute, value: &str) -> Self {
        Self::Attribute {
            attribute,
            value: value.into(),
        }
    }

    pub(super) fn conflicts_with(&self, other: &Self) -> bool {
        if self == other {
            return false;
        }
        match (self, other) {
            (Self::Boundary(_), Self::Boundary(_))
            | (Self::Overflow(_), Self::Overflow(_))
            | (Self::Completion(_), Self::Completion(_))
            | (Self::Blocking(_), Self::Blocking(_)) => true,
            (
                Self::Attribute {
                    attribute: left, ..
                },
                Self::Attribute {
                    attribute: right, ..
                },
            ) => left == right && left.single_value(),
            _ => false,
        }
    }
}

impl fmt::Display for Constraint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Completion(value) => write!(f, "completion={value:?}"),
            Self::Boundary(value) => write!(f, "boundary={value:?}"),
            Self::Overflow(value) => write!(f, "overflow={value:?}"),
            Self::Blocking(value) => write!(f, "blocking={value:?}"),
            Self::Attribute { attribute, value } => write!(f, "{attribute:?}={value}"),
        }
    }
}

/// A selection constraint and the place from which it was obtained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    /// Contract, port, project or architect which requires this value.
    pub source: String,
    /// Required value.
    pub constraint: Constraint,
}

impl Requirement {
    /// Preserve the origin of a constraint supplied to catalog selection.
    #[must_use]
    pub fn new(source: &str, constraint: Constraint) -> Self {
        Self {
            source: source.into(),
            constraint,
        }
    }
}

/// What may fill a role within a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    /// Another architecture shape.
    Architecture,
    /// A custom application-specific implementation.
    Implementation,
    /// Required executable evidence.
    Verification,
}

/// A typed role with requirements from its owning composition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Architectural role address.
    pub address: String,
    /// What is permitted to fill this role.
    pub kind: SlotKind,
    /// Required interface and constraints with their origins.
    pub requirements: Vec<Requirement>,
}

/// A package selected for a child role in a local composition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Child {
    /// Child's role and compatibility conditions.
    pub slot: Slot,
    /// Exact package version referenced by the composition.
    pub pin: PackagePin,
    /// The explicitly selected variant.
    pub variant: String,
}

/// A particular execution and structural form of a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    /// Name pinned alongside the package version.
    pub name: String,
    /// Whether this form exists in the pilot.
    pub availability: Availability,
    /// Advertised compatibility facts, subject to validation.
    pub facts: Vec<Constraint>,
    /// Required child roles and exact pin selections.
    pub required_children: Vec<Child>,
    /// Individually optional additions.
    pub optional_parts: Vec<Child>,
    /// Roles deliberately left open by this composition.
    pub open_slots: Vec<Slot>,
    /// Required evidence the local catalog has not established.
    pub required_checks: Vec<String>,
}

/// Granularity of the package's capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageKind {
    /// A reusable operation.
    Function,
    /// A component with its own interface.
    Component,
    /// A composition of multiple architectural parts.
    Shape,
}

/// Metadata used to discover a specific version of a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// Immutable version identity in the catalog snapshot.
    pub pin: PackagePin,
    /// Granularity of the capability.
    pub kind: PackageKind,
    /// Human-readable capability name.
    pub name: String,
    /// Intended purpose.
    pub purpose: String,
    /// Shared vocabulary and package-specific alternative names.
    pub aliases: Vec<String>,
    /// Usage examples, without claims of certification.
    pub examples: Vec<String>,
    /// Known variants of this capability.
    pub variants: Vec<Variant>,
}
