use super::{
    Attribute, Availability, Blocking, Catalog, CatalogError, Child, Completion, Constraint,
    Package, PackageKind, PackagePin, Parameter, ParameterKind, Recipe, Requirement, SearchRequest,
    Slot, SlotChoice, SlotKind, Variant,
};

impl Catalog {
    /// Index the development fixtures and explicitly unsupported pilot variants.
    ///
    /// # Errors
    /// Fails if the local metadata is malformed or ambiguous.
    pub fn pilot() -> Result<Self, CatalogError> {
        Self::new(&packages())
    }
}

impl SearchRequest {
    /// Resolve a described pilot slot and retain its compatibility requirements.
    ///
    /// # Errors
    /// Returns an error when the requested architectural slot is unknown.
    pub fn for_slot(query: &str, target: &str) -> Result<Self, CatalogError> {
        let mut request = Self::new(query);
        request.constrain_slot(target)?;
        Ok(request)
    }

    pub(crate) fn constrain_slot(&mut self, target: &str) -> Result<(), CatalogError> {
        let constraints = match target {
            "job_runner.scheduler.command_sender" => {
                sender_requirements(Some(Completion::Asynchronous))
            }
            "job_runner.scheduler.immediate_sender" => {
                sender_requirements(Some(Completion::Synchronous))
            }
            "job_runner.command_sender" => sender_requirements(None),
            "job_runner.scheduler.is_due" => eligibility_constraints(),
            "job_runner.store" => vec![fact(Attribute::Capability, "job state owner")],
            "job_runner.scheduler" => vec![fact(Attribute::Capability, "job scheduler")],
            "job_runner.queue" => vec![
                fact(Attribute::Capability, "job command queue"),
                fact(Attribute::Capacity, "bounded"),
            ],
            "job_runner.worker" => vec![
                fact(Attribute::Capability, "worker"),
                Constraint::Completion(Completion::Asynchronous),
            ],
            "job_runner.supervisor" => vec![fact(Attribute::Capability, "worker supervisor")],
            "job_service.runner" => vec![fact(Attribute::Capability, "job runner")],
            "job_desktop.chrome" => vec![fact(Attribute::Capability, "workspace header")],
            "job_desktop.actions" => vec![fact(Attribute::Capability, "action buttons")],
            "job_desktop.service" => vec![fact(Attribute::Capability, "job service")],
            _ => return Err(CatalogError::UnknownSlot(target.into())),
        };
        self.target = Some(target.into());
        self.requirements.extend(requirements(target, constraints));
        Ok(())
    }
}

fn fact(attribute: Attribute, value: &str) -> Constraint {
    Constraint::attribute(attribute, value)
}

fn requirements(source: &str, constraints: Vec<Constraint>) -> Vec<Requirement> {
    constraints
        .into_iter()
        .map(|constraint| Requirement::new(source, constraint))
        .collect()
}

fn sender_requirements(completion: Option<Completion>) -> Vec<Constraint> {
    let mut facts = vec![
        fact(Attribute::Capability, "job command sender"),
        fact(Attribute::Interface, "send RunJob"),
        fact(Attribute::Input, "RunJob"),
        fact(Attribute::Capacity, "bounded"),
        Constraint::Blocking(Blocking::Nonblocking),
        fact(Attribute::Contract, "accepted order"),
        fact(Attribute::Shutdown, "typed closed failure"),
    ];
    if let Some(mode) = completion {
        facts.push(Constraint::Completion(mode));
    }
    facts
}

fn eligibility_constraints() -> Vec<Constraint> {
    vec![
        fact(Attribute::Capability, "job eligibility"),
        fact(Attribute::Interface, "is_due"),
        fact(Attribute::Input, "scheduled_at, now (milliseconds)"),
        fact(Attribute::Output, "boolean"),
        Constraint::Completion(Completion::Synchronous),
        Constraint::Blocking(Blocking::Nonblocking),
        fact(Attribute::Contract, "side effect free"),
    ]
}

fn pin(id: &str) -> PackagePin {
    PackagePin::new(
        id,
        if id == "numeric.floor_div" {
            "1.0.0"
        } else {
            "0.1.0"
        },
    )
}

fn slot(address: &str, kind: SlotKind, constraints: Vec<Constraint>) -> Slot {
    Slot {
        address: address.into(),
        kind,
        requirements: requirements(address, constraints),
    }
}

fn child(address: &str, id: &str, capability: &str) -> Child {
    Child {
        slot: slot(
            address,
            SlotKind::Architecture,
            vec![fact(Attribute::Capability, capability)],
        ),
        pin: pin(id),
        variant: "default".into(),
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).into()).collect()
}

fn variant(
    name: &str,
    availability: Availability,
    mut facts: Vec<Constraint>,
    checks: &[&str],
) -> Variant {
    facts.push(fact(Attribute::Language, "Rust"));
    Variant {
        name: name.into(),
        availability,
        facts,
        required_children: Vec::new(),
        optional_parts: Vec::new(),
        open_slots: Vec::new(),
        required_checks: strings(checks),
    }
}

fn package(
    id: &str,
    kind: PackageKind,
    name: &str,
    purpose: &str,
    aliases: &[&str],
    examples: &[&str],
    variants: Vec<Variant>,
) -> Package {
    Package {
        pin: pin(id),
        kind,
        name: name.into(),
        purpose: purpose.into(),
        aliases: strings(aliases),
        examples: strings(examples),
        variants,
    }
}

fn pages() -> Package {
    package(
        "numeric.floor_div",
        PackageKind::Function,
        "Complete pages",
        "Count complete groups by floor division with a positive divisor.",
        &[
            "full pages",
            "floor division",
            "integer quotient",
            "pagination",
        ],
        &[
            "13 items with a page size of 6 have 2 full pages",
            "Reject zero page size. A partial page is excluded",
        ],
        vec![variant(
            "default",
            Availability::LocalFixture,
            vec![
                fact(Attribute::Capability, "floor division"),
                fact(
                    Attribute::Input,
                    "unsigned dividend, positive unsigned divisor",
                ),
                fact(Attribute::Output, "unsigned quotient"),
                fact(Attribute::Assumption, "divisor > 0"),
                fact(Attribute::Contract, "quotient bounds"),
                Constraint::Completion(Completion::Synchronous),
                Constraint::Blocking(Blocking::Nonblocking),
            ],
            &["quotient.proof", "quotient.property", "quotient.example"],
        )],
    )
}

fn sender() -> Package {
    let immediate = variant(
        "immediate",
        Availability::Demo,
        sender_requirements(Some(Completion::Synchronous)),
        &[
            "full queue leaves work pending",
            "closed queue returns a typed failure",
            "accepted order",
        ],
    );
    let mut blocking_facts = sender_requirements(Some(Completion::Synchronous));
    blocking_facts.retain(|fact| !matches!(fact, Constraint::Blocking(_)));
    blocking_facts.push(Constraint::Blocking(Blocking::MayBlock));
    let blocking = variant(
        "blocking",
        Availability::Unsupported,
        blocking_facts,
        &["blocking behavior", "shutdown", "accepted order"],
    );
    let asynchronous = variant(
        "async",
        Availability::Unsupported,
        sender_requirements(Some(Completion::Asynchronous)),
        &[
            "cancellation",
            "runtime compatibility",
            "shutdown",
            "accepted order",
        ],
    );
    package(
        "job.command_sender",
        PackageKind::Component,
        "Bounded command sender",
        "Submit a RunJob command to a capacity-limited queue.",
        &["send job", "sender", "command delivery", "try send"],
        &[
            "A full queue leaves a job pending",
            "A closed queue returns a typed error",
        ],
        vec![immediate, blocking, asynchronous],
    )
}

fn queue() -> Package {
    package(
        "job.command_queue",
        PackageKind::Component,
        "JobCommandQueue",
        "Carry accepted jobs to the worker in order with bounded capacity.",
        &["bounded queue", "work queue", "channel"],
        &["Keep a job pending when the queue is full"],
        vec![variant(
            "default",
            Availability::Demo,
            vec![
                fact(Attribute::Capability, "job command queue"),
                fact(Attribute::Input, "RunJob"),
                fact(Attribute::Capacity, "bounded"),
                fact(Attribute::Contract, "accepted order"),
                fact(Attribute::Shutdown, "typed closed failure"),
                fact(Attribute::Dependency, "tokio"),
                fact(Attribute::Executor, "tokio"),
            ],
            &["accepted order", "capacity and close failure"],
        )],
    )
}

fn eligibility() -> Package {
    package(
        "job.eligibility",
        PackageKind::Function,
        "Job eligibility rule",
        "The pilot's application-owned is_due example checks the supplied time against the scheduled instant.",
        &[
            "eligibility",
            "custom schedule rule",
            "is due",
            "start at scheduled time",
        ],
        &["A job at the exact due instant is eligible"],
        vec![variant(
            "default",
            Availability::LocalFixture,
            eligibility_constraints(),
            &[
                "before, at and after the boundary",
                "composed dispatch observes the rule",
            ],
        )],
    )
}

fn scheduler() -> Package {
    let mut v = variant(
        "default",
        Availability::Demo,
        vec![
            fact(Attribute::Capability, "job scheduler"),
            fact(Attribute::Owner, "JobScheduler"),
            Constraint::Completion(Completion::Synchronous),
        ],
        &["no early starts", "full queue leaves work pending"],
    );
    v.required_children.push(Child {
        slot: slot(
            "job_runner.scheduler.immediate_sender",
            SlotKind::Architecture,
            sender_requirements(Some(Completion::Synchronous)),
        ),
        pin: pin("job.command_sender"),
        variant: "immediate".into(),
    });
    v.open_slots.push(slot(
        "job_runner.scheduler.is_due",
        SlotKind::Implementation,
        eligibility_constraints(),
    ));
    package(
        "job.scheduler",
        PackageKind::Component,
        "JobScheduler",
        "Evaluate the open scheduling rule against supplied time and dispatch eligible pending work.",
        &["job scheduling", "schedule jobs", "due jobs"],
        &["Work stays pending until the supplied scheduled time"],
        vec![v],
    )
}

fn store() -> Package {
    let mut v = variant(
        "default",
        Availability::Demo,
        vec![
            fact(Attribute::Capability, "job state owner"),
            fact(Attribute::Owner, "JobStore"),
            fact(Attribute::Contract, "authorize only current dispatch"),
        ],
        &[
            "duplicate dispatch and late updates rejected",
            "cancelled work cannot start",
        ],
    );
    v.required_children.push(child(
        "job_runner.store.lifecycle",
        "job.lifecycle",
        "job lifecycle",
    ));
    package(
        "job.store",
        PackageKind::Component,
        "JobStore",
        "Own job state and authorize each lifecycle transition.",
        &["state owner", "job state", "job storage"],
        &["Reject a late result once a job finishes"],
        vec![v],
    )
}

fn lifecycle() -> Package {
    package(
        "job.lifecycle",
        PackageKind::Component,
        "JobLifecycle",
        "Describe pending, queued, running and terminal job states.",
        &["job state machine", "lifecycle transitions"],
        &["A terminal job cannot restart"],
        vec![variant(
            "default",
            Availability::Demo,
            vec![
                fact(Attribute::Capability, "job lifecycle"),
                fact(Attribute::Owner, "JobStore"),
            ],
            &["legal and rejected state transitions"],
        )],
    )
}

fn worker() -> Package {
    package(
        "job.worker",
        PackageKind::Component,
        "Worker",
        "Ask the store for start authorization, execute one accepted job, and report its outcome.",
        &["execute job", "background worker"],
        &["A cancelled queued job is never executed"],
        vec![variant(
            "default",
            Availability::Demo,
            vec![
                fact(Attribute::Capability, "worker"),
                Constraint::Completion(Completion::Asynchronous),
                fact(Attribute::Executor, "tokio"),
                fact(Attribute::Contract, "requires store authorization"),
            ],
            &["cancellation before start", "worker failure visible"],
        )],
    )
}

fn supervisor() -> Package {
    let mut v = variant(
        "default",
        Availability::Demo,
        vec![
            fact(Attribute::Capability, "worker supervisor"),
            fact(Attribute::Shutdown, "join worker"),
        ],
        &[
            "observe worker exit",
            "account for outstanding jobs on shutdown",
        ],
    );
    v.required_children.push(child(
        "job_runner.supervisor.worker",
        "job.worker",
        "worker",
    ));
    package(
        "job.worker_supervisor",
        PackageKind::Component,
        "WorkerSupervisor",
        "Observe worker exits and coordinate shutdown.",
        &["worker supervision", "join worker", "graceful shutdown"],
        &["Stop intake and join the worker while the queue is full"],
        vec![v],
    )
}

fn runner() -> Package {
    let mut v = variant(
        "default",
        Availability::Demo,
        vec![
            fact(Attribute::Capability, "job runner"),
            fact(Attribute::Dependency, "tokio"),
            fact(Attribute::Contract, "single worker"),
        ],
        &[
            "early starts",
            "saturation and ordering",
            "queued cancellation",
            "duplicate dispatch",
            "worker failure and shutdown",
        ],
    );
    v.required_children = vec![
        child("job_runner.store", "job.store", "job state owner"),
        child("job_runner.scheduler", "job.scheduler", "job scheduler"),
        child("job_runner.queue", "job.command_queue", "job command queue"),
        child("job_runner.worker", "job.worker", "worker"),
        child(
            "job_runner.supervisor",
            "job.worker_supervisor",
            "worker supervisor",
        ),
    ];
    package(
        "job.runner",
        PackageKind::Shape,
        "Job runner",
        "Compose a job store, scheduler, bounded queue and one supervised worker.",
        &[
            "run scheduled jobs",
            "background job runner",
            "job processing backend",
        ],
        &["Schedule a job, cancel queued work and account for every accepted job on shutdown"],
        vec![v],
    )
}

fn service() -> Package {
    let mut v = variant(
        "default",
        Availability::Demo,
        vec![
            fact(Attribute::Capability, "job service"),
            fact(
                Attribute::Interface,
                "typed commands, replies and snapshots",
            ),
            fact(Attribute::Owner, "backend"),
        ],
        &[
            "correlate replies and outcomes by job ID",
            "reject late updates",
            "same runner checks",
        ],
    );
    v.required_children
        .push(child("job_service.runner", "job.runner", "job runner"));
    package(
        "job.service",
        PackageKind::Shape,
        "Job service",
        "Expose the shared job runner through typed requests, correlated replies and progress snapshots.",
        &[
            "headless service",
            "backend service",
            "submit and monitor jobs",
        ],
        &["Submit a job and observe progress and its final outcome by identifier"],
        vec![v],
    )
}

fn chrome() -> Package {
    let mut header = variant(
        "default",
        Availability::Demo,
        vec![
            fact(Attribute::Capability, "workspace header"),
            fact(Attribute::Framework, "egui"),
        ],
        &[
            "native window controls remain available",
            "drag space excludes actions",
        ],
    );
    header.required_children.push(child(
        "job_desktop.actions",
        "ui.egui.actions",
        "action buttons",
    ));
    package(
        "ui.egui.chrome",
        PackageKind::Component,
        "Workspace header",
        "Compact desktop toolbar with native window controls and a draggable title area.",
        &[
            "title bar",
            "header chrome",
            "egui toolbar",
            "editor header",
        ],
        &["Place workspace actions beside the native title bar"],
        vec![header],
    )
}

fn actions() -> Package {
    package(
        "ui.egui.actions",
        PackageKind::Component,
        "Action buttons",
        "Consistent editor buttons for primary, secondary and destructive actions.",
        &[
            "egui button",
            "icon buttons",
            "keyboard focus",
            "toolbar actions",
        ],
        &["Disable an action and preserve keyboard activation when enabled"],
        vec![variant(
            "default",
            Availability::Demo,
            vec![
                fact(Attribute::Capability, "action buttons"),
                fact(Attribute::Framework, "egui"),
            ],
            &[
                "disabled action cannot fire",
                "keyboard activation",
                "visible focus",
            ],
        )],
    )
}

fn desktop() -> Package {
    let mut v = variant(
        "default",
        Availability::Demo,
        vec![
            fact(Attribute::Capability, "job desktop"),
            fact(Attribute::Framework, "egui"),
            fact(Attribute::Owner, "UI selection and display state"),
        ],
        &[
            "navigate and edit while worker is paused and queue full",
            "observe job completion in the desktop",
            "cancel through backend",
            "ignore older snapshots",
            "account for jobs on shutdown",
        ],
    );
    v.required_children
        .push(child("job_desktop.service", "job.service", "job service"));
    v.required_children.push(child(
        "job_desktop.chrome",
        "ui.egui.chrome",
        "workspace header",
    ));
    v.optional_parts.push(child(
        "job_desktop.full_page_count",
        "numeric.floor_div",
        "floor division",
    ));
    package(
        "job.egui",
        PackageKind::Shape,
        "egui job desktop",
        "Desktop client for job service commands, navigation, forms and live progress snapshots.",
        &[
            "desktop job UI",
            "egui service",
            "job dashboard",
            "desktop progress",
        ],
        &["Keep a job list usable while work is paused and the queue is full"],
        vec![v],
    )
}

pub(super) fn packages() -> Vec<Package> {
    let mut entries = vec![
        pages(),
        sender(),
        queue(),
        eligibility(),
        scheduler(),
        store(),
        lifecycle(),
        worker(),
        supervisor(),
        runner(),
        service(),
        chrome(),
        actions(),
        desktop(),
    ];
    entries.extend(super::library::items().map(super::Item::package));
    entries
}

const WINDOW: Parameter = Parameter {
    key: "eligibility.window",
    alias: Some("--window-ms"),
    kind: ParameterKind::Duration { min_ms: 1 },
    description: "Allow dispatch from the scheduled instant through this delay, inclusive.",
    default: "no upper bound",
    example: "2s",
    slot: Some(SlotChoice {
        address: "job_runner.scheduler.is_due",
        fallback: "at-or-after",
        selection: "within-{value}-ms",
        check: "inclusive eligibility window",
    }),
};

const TITLE: Parameter = Parameter {
    key: "workspace.title",
    alias: Some("--title"),
    kind: ParameterKind::Text { max_chars: 24 },
    description: "Name the desktop window and header after the business.",
    default: "Flatcode",
    example: "Dispatch",
    slot: None,
};

const JOB_GUIDANCE: &str =
    "The backend owns job state. Submit attempts dispatch once. Retry pending jobs explicitly.";

pub(super) static RECIPES: &[Recipe] = &[
    Recipe {
        pin: "job.runner@0.1.0",
        guidance: JOB_GUIDANCE,
        parameters: &[WINDOW],
        visual_checks: &[],
    },
    Recipe {
        pin: "job.service@0.1.0",
        guidance: JOB_GUIDANCE,
        parameters: &[WINDOW],
        visual_checks: &[],
    },
    Recipe {
        pin: "job.egui@0.1.0",
        guidance: JOB_GUIDANCE,
        parameters: &[WINDOW, TITLE],
        visual_checks: &[
            "native window controls remain available",
            "drag space excludes actions",
            "visible focus",
        ],
    },
];
