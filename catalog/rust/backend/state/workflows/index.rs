modules! {
    "backend.workflow_transitions@0.1.0" => "workflow_transitions.rs" {
        binding: stringify!(use app_components::workflow_transitions::WorkflowTransitions;),
        interface: "WorkflowTransitions<S>::new(state, allowed), transition(&expected,next), state()",
        name: "Explicit directed workflow transitions",
        purpose: "Apply only declared state transitions, using expected current state to reject stale commands.",
        assumption: "States have total order. Registry of legal edges is fixed at construction; caller serializes updates.",
        example: "Apply guarded state transitions for a job or approval lifecycle.",
        requires: &[],
        aliases: &["transition table", "workflow state machine"],
    }
    "backend.compensation_stack@0.1.0" => "compensation_stack.rs" {
        binding: stringify!(use app_components::compensation_stack::CompensationStack;),
        interface: "CompensationStack<K,T>::new(), record(key,action), next_action(), acknowledge(&key)",
        name: "Reverse-order compensation tracking",
        purpose: "Track actions for completed forward steps and remove the latest only on matching successful compensation.",
        assumption: "Single owner; compensation identity is unique among pending steps and not reused across late completions; caller executes effects.",
        example: "Resume failed rollback from the last uncompensated action.",
        requires: &[],
        aliases: &["saga compensation", "rollback stack"],
    }
    "backend.step_dependencies@0.1.0" => "step_dependencies.rs" {
        binding: stringify!(use app_components::step_dependencies::StepDependencies;),
        interface: "StepDependencies<K>::new(prerequisites), ready(), complete(&key)",
        name: "Incremental prerequisites for workflow steps",
        purpose: "Track explicit predecessor completion and release only steps whose complete prerequisite sets have succeeded.",
        assumption: "Fixed DAG of ordered step IDs; external caller handles failures. Rejects unknown predecessors and cycles.",
        example: "Find newly runnable workflow steps after each successful completion.",
        requires: &[],
        aliases: &["workflow prerequisites", "dependency readiness"],
    }
    "backend.approval_quorum@0.1.0" => "approval_quorum.rs" {
        binding: stringify!(use app_components::approval_quorum::ApprovalQuorum;),
        interface: "ApprovalQuorum<K>::new(roster,required), vote(key,approved), outcome()",
        name: "Fixed roster threshold approval",
        purpose: "Determine whether enough distinct eligible reviewers approved or remaining votes cannot achieve approval.",
        assumption: "Roster and threshold fixed. Each eligible reviewer may record one immutable yes/no decision.",
        example: "Track multi-reviewer approval with an explicit impossible outcome.",
        requires: &[],
        aliases: &["multi party approval", "approval threshold"],
    }
    "backend.command_result_replay@0.1.0" => "command_result_replay.rs" {
        binding: stringify!(use app_components::command_result_replay::CommandResultReplay;),
        interface: "CommandResultReplay<K,Q,R>::new(capacity), lookup(&key,&request), record(key,request,result), forget(&key)",
        name: "Bounded replay of stable command outcomes",
        purpose: "Retain immutable outcomes by request identity, distinguish mismatched payload identity, and reject full table without evicting prior results.",
        assumption: "Single mutable owner. Caller supplies equality-comparable request content, and records only completed outcomes. Explicit forget only after retry window ends.",
        example: "Replay original result when a client retries a completed command.",
        requires: &[],
        aliases: &["idempotent command replay", "request mismatch detection"],
    }
    "backend.progress_milestones@0.1.0" => "progress_milestones.rs" {
        binding: stringify!(use app_components::progress_milestones::ProgressMilestones;),
        interface: "ProgressMilestones::new(thresholds), advance(progress) -> Option<Vec<u64>>",
        name: "One-time progress milestone notification",
        purpose: "Emit newly crossed progress thresholds in order, refusing regressions and duplicates.",
        assumption: "Progress and milestones use common unsigned units. Duplicate thresholds are collapsed at construction.",
        example: "Emit milestone notifications exactly once in a monotone operation.",
        requires: &[],
        aliases: &["progress threshold", "milestone notifications"],
    }
    "backend.workflow_retry_state@0.1.0" => "workflow_retry_state.rs" {
        binding: stringify!(use app_components::workflow_retry_state::WorkflowRetryState;),
        interface: "WorkflowRetryState::new(maximum), begin(), finish(attempt,success), outcome()",
        name: "Generation-aware manual step retry",
        purpose: "Track one step's attempt count and terminal outcome with stale-attempt rejection.",
        assumption: "Single owner; unique attempt numbers local to one step; positive lifetime attempt cap.",
        example: "Handle failed step retries without accepting late completion from an earlier attempt.",
        requires: &[],
        aliases: &["workflow attempts", "late result rejection"],
    }
    "backend.compensating_workflow@0.1.0" => "compensating_workflow.rs" {
        binding: stringify!(use app_components::compensating_workflow::CompensatingWorkflow;),
        interface: "CompensatingWorkflow<K,T>::new(), completed(key,compensation), fail(), next_compensation(), compensate(&key), recovered()",
        name: "Compensating workflow lifecycle",
        purpose: "Stop forward work after failure and compensate completed steps in reverse, retaining failed rollback actions.",
        assumption: "Single mutable owner; callers record only completed forward effects and acknowledge only successful compensation. Step IDs unique.",
        example: "Drive a resumable rollback after a multi-step process fails.",
        requires: &["backend.compensation_stack@0.1.0"],
        aliases: &["saga rollback", "compensating operations"],
    }
    "backend.parallel_join@0.1.0" => "parallel_join.rs" {
        binding: stringify!(use app_components::parallel_join::ParallelJoin;),
        interface: "ParallelJoin::new(), register(branch), complete(&branch) -> JoinProgress, fail(&branch), is_ready(), is_failed(), remaining()",
        name: "Parallel branch join",
        purpose: "Release a workflow only when every registered parallel branch completes, latching the first failure.",
        assumption: "Single mutable owner. Register each branch once before reporting completion.",
        example: "Wait for payment, inventory, and shipping branches before confirming an order.",
        requires: &[],
        aliases: &["parallel join", "fan-in barrier", "all branches complete", "join gate"],
    }
    "backend.exclusive_choice@0.1.0" => "exclusive_choice.rs" {
        binding: stringify!(use app_components::exclusive_choice::ExclusiveChoice;),
        interface: "ExclusiveChoice::new(), choose(branch) -> Result<(), K>, chosen(), is_chosen(&branch), into_chosen()",
        name: "Exclusive first choice",
        purpose: "Record the first selected branch and return any later selection to the caller.",
        assumption: "The decision is made once and never revised.",
        example: "Route an order to exactly one of express or standard fulfilment.",
        requires: &[],
        aliases: &["exclusive gateway", "first choice wins", "one-of selection", "xor branch"],
    }
    "backend.step_attempt_ledger@0.1.0" => "step_attempt_ledger.rs" {
        binding: stringify!(use app_components::step_attempt_ledger::StepAttemptLedger;),
        interface: "StepAttemptLedger::new(max_attempts_per_step), record_attempt(step) -> Result<usize, AttemptsExhausted<K>>, attempts(&step), reset_step(&step)",
        name: "Per-step attempt ledger",
        purpose: "Count attempts per workflow step against one shared per-step maximum.",
        assumption: "One maximum applies to every step. The caller decides what counts as an attempt.",
        example: "Allow each saga step at most three tries before compensating.",
        requires: &[],
        aliases: &["attempt ledger", "per-step retry count", "attempt cap table"],
    }
    "backend.workflow_deadline@0.1.0" => "workflow_deadline.rs" {
        binding: stringify!(use app_components::workflow_deadline::WorkflowDeadlines;),
        interface: "WorkflowDeadlines::new(), set_deadline(step, deadline_tick), remaining_ticks(&step, now), is_overdue(&step, now), overdue_steps(now)",
        name: "Per-step workflow deadlines",
        purpose: "Store one deadline tick per step and report remaining time and overdue steps.",
        assumption: "Caller supplies a nondecreasing tick clock. Exactly at the deadline is not overdue.",
        example: "Flag approval steps that pass their SLA tick.",
        requires: &[],
        aliases: &["step deadlines", "workflow SLA", "overdue steps", "deadline table"],
    }
    "backend.bounded_loop@0.1.0" => "bounded_loop.rs" {
        binding: stringify!(use app_components::bounded_loop::BoundedLoop;),
        interface: "BoundedLoop::new(max_iterations_per_loop), enter(loop_key) -> Result<usize, LoopLimitExceeded<K>>, iterations(&loop_key), reset_loop(&loop_key)",
        name: "Bounded workflow loop",
        purpose: "Bound how many times each named workflow loop may be entered.",
        assumption: "The caller resets a loop when its enclosing scope restarts.",
        example: "Cap a rework loop at five passes before escalating to a human.",
        requires: &[],
        aliases: &["loop bound", "iteration cap", "bounded cycle", "max loop passes"],
    }
    "backend.approval_chain@0.1.0" => "approval_chain.rs" {
        binding: stringify!(use app_components::approval_chain::ApprovalChain;),
        interface: "ApprovalChain::new(approvers), current_approver(), approve(&key) -> ChainOutcome, reject(&key), status(), progress()",
        name: "Sequential approval chain",
        purpose: "Require a fixed ordered list of approvers to approve one by one; one rejection finishes the chain.",
        assumption: "Approvers are fixed and duplicate-free at construction. Only the current approver may act.",
        example: "Lead, manager, then director sign-off on a purchase.",
        requires: &[],
        aliases: &["approval chain", "sequential sign-off", "ordered approvals"],
    }
    "backend.timeout_escalation@0.1.0" => "timeout_escalation.rs" {
        binding: stringify!(use app_components::timeout_escalation::TimeoutEscalation;),
        interface: "TimeoutEscalation::new(level_after_ticks), start(now_tick), level(now_tick), next_level_at(now_tick), acknowledge()",
        name: "Timeout escalation levels",
        purpose: "Count how many increasing time thresholds an armed timer has crossed.",
        assumption: "Caller supplies nondecreasing ticks. A zero threshold crosses immediately on start.",
        example: "Escalate an unacknowledged alert after 5, 15, then 60 minutes.",
        requires: &[],
        aliases: &["timeout escalation", "escalation levels", "alert escalation"],
    }
    "backend.human_task_pool@0.1.0" => "human_task_pool.rs" {
        binding: stringify!(use app_components::human_task_pool::HumanTaskPool;),
        interface: "HumanTaskPool::new(), offer(tag, task) -> u64, claim(worker_tags, now_tick, lease_ticks), complete(id), release(id)",
        name: "Human task pool",
        purpose: "Offer tag-labelled tasks that workers claim under a lease and complete or release.",
        assumption: "Claims pick the oldest matching unclaimed or lease-expired task. Empty worker tags claim nothing.",
        example: "Route review tasks to workers holding the right skill tags.",
        requires: &[],
        aliases: &["human task queue", "skill-tagged work pool", "claim with lease"],
    }
    "backend.saga_step_executor@0.1.0" => "saga_step_executor.rs" {
        binding: stringify!(use app_components::saga_step_executor::execute_saga;),
        interface: "execute_saga(state, steps) -> SagaReport<E>, SagaStep {name, run, compensate}",
        name: "Saga step executor",
        purpose: "Run ordered saga steps, compensating completed ones in reverse when a step fails.",
        assumption: "Compensation failures are collected and never stop earlier compensations. Steps share one mutable state.",
        example: "Book flight, hotel, and car, undoing bookings when one leg fails.",
        requires: &["backend.compensating_workflow@0.1.0"],
        aliases: &["saga executor", "saga runner", "compensating steps runner"],
    }
    "backend.decision_table@0.1.0" => "decision_table.rs" {
        binding: stringify!(use app_components::decision_table::evaluate_first;),
        interface: "evaluate_first(value, rows) -> Option<&R>, evaluate_all(value, rows) -> Vec<&R>, DecisionRow {conditions, outcome}",
        name: "First-match decision table",
        purpose: "Pick the outcome of the first row whose conditions all hold for a value.",
        assumption: "A row with no conditions matches everything. Conditions are pure function pointers.",
        example: "Encode ordered eligibility rules as data instead of nested branches.",
        requires: &[],
        aliases: &["decision table", "first match rules", "rule rows"],
    }
    "backend.approval_escalation@0.1.0" => "approval_escalation.rs" {
        binding: stringify!(use app_components::approval_escalation::ApprovalEscalation;),
        interface: "ApprovalEscalation::new(approvers, level_after_ticks, start_tick), approve(&key, now_tick), reject(&key), escalation_level(now_tick)",
        name: "Approval chain with escalation",
        purpose: "Track how long the current approver has waited as an escalation level that resets on advance.",
        assumption: "Finished chains report no escalation level. Approver rules follow the approval chain.",
        example: "Escalate a purchase stuck with one approver.",
        requires: &["backend.approval_chain@0.1.0", "backend.timeout_escalation@0.1.0"],
        aliases: &["approval escalation", "stuck approval", "approver timeout"],
    }
    "backend.branch_executor@0.1.0" => "branch_executor.rs" {
        binding: stringify!(use app_components::branch_executor::execute_branches;),
        interface: "execute_branches(state, branches) -> Result<BranchReport<E>, DuplicateBranch>, Branch {name, run}",
        name: "Parallel branch executor",
        purpose: "Run named branches against one state and report join readiness, stopping at the first failure.",
        assumption: "Branches evaluate sequentially in slice order; the join bookkeeping is the parallel contract.",
        example: "Run independent order checks and stop when one fails.",
        requires: &["backend.parallel_join@0.1.0"],
        aliases: &["branch executor", "parallel branches", "join execution"],
    }
    "backend.workflow_runner@0.1.0" => "workflow_runner.rs" {
        binding: stringify!(use app_components::workflow_runner::run_workflow;),
        interface: "run_workflow(state, initial, terminal, max_steps, step) -> WorkflowOutcome<St, E>",
        name: "Bounded workflow runner",
        purpose: "Drive a caller step function through states until a terminal state, failure, or step limit.",
        assumption: "The failed step is not counted as taken. A terminal initial state finishes with zero steps.",
        example: "Run a small state machine with a hard step budget.",
        requires: &[],
        aliases: &["workflow runner", "bounded state machine", "step limit runner"],
    }
    "backend.long_running_process@0.1.0" => "long_running_process.rs" {
        binding: stringify!(use app_components::long_running_process::LongRunningProcess;),
        interface: "LongRunningProcess::new(), expect(event, deadline_tick), record(&event) -> ProcessProgress, state(now_tick) -> ProcessState",
        name: "Long-running process waits",
        purpose: "Track events a process still awaits, each with its own deadline.",
        assumption: "Completion needs at least one expected event. Overdue expectations stay listed until recorded.",
        example: "Wait for payment, shipment, and confirmation events with deadlines.",
        requires: &["backend.workflow_deadline@0.1.0"],
        aliases: &["long-running process", "awaited events", "process deadlines"],
    }
    "backend.event_sourced_aggregate@0.1.0" => "event_sourced_aggregate.rs" {
        binding: stringify!(use app_components::event_sourced_aggregate::EventSourcedAggregate;),
        interface: "EventSourcedAggregate::new(state), apply_history(events, evolve), execute(command, decide, evolve), take_pending(), confirm_saved(), restore_pending(events)",
        name: "Event-sourced aggregate",
        purpose: "Hold aggregate state rebuilt from events, with a pending-events protocol for saving new ones.",
        assumption: "Taken pending events must be confirmed saved or restored; version counts only persisted events.",
        example: "Rebuild an order from its event stream and append its next events.",
        requires: &[],
        aliases: &["event sourced aggregate", "aggregate root", "pending events"],
    }
    "backend.saga_outbox_coordinator@0.1.0" => "saga_outbox_coordinator.rs" {
        binding: stringify!(use app_components::saga_outbox_coordinator::SagaOutboxCoordinator;),
        interface: "SagaOutboxCoordinator::new(max_attempts), plan(steps), start(), next_dispatch(now, lease), on_ack(key), on_nack(key), status()",
        name: "Saga outbox coordinator",
        purpose: "Drive saga forward and compensation commands through a leased outbox relay.",
        assumption: "A dead compensation fails the saga loudly instead of compensating further.",
        example: "Run distributed saga steps through durable dispatch.",
        requires: &["backend.outbox_relay@0.1.0"],
        aliases: &["saga outbox", "distributed saga", "saga coordinator"],
    }
}
