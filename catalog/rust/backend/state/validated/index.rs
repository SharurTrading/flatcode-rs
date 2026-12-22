modules! {
    "backend.validated_replace@0.1.0" => "validated_replace.rs" {
        binding: stringify!(use app_components::validated_replace::ValidatedReplace;),
        interface: "ValidatedReplace<T,V>::new(initial,validator)->Result<Self,RejectedInitial<T,V,E>>, get(), replace(candidate)->Result<T,Rejected<T,E>>, try_update(operation)->Result<(),UpdateError<T,E,U>>",
        name: "Validated replace",
        purpose: "Own one validated value and replace it only after a candidate passes its retained validation rule.",
        assumption: "Caller validation and update callbacks must preserve logical immutability of borrowed values and keep the validation rule stable. Rejection returns the rejected owned candidate with its error.",
        example: "ValidatedReplace::new(initial, validator)",
        requires: &[],
        aliases: &["validated replace"],
    }
    "backend.recoverable_transition@0.1.0" => "recoverable_transition.rs" {
        binding: stringify!(use app_components::recoverable_transition::RecoverableTransition;),
        interface: "RecoverableTransition<T,R>::pending(input), apply(operation:FnOnce(T)->Result<R,(T,E)>)->(Self,Result<(),TransitionError<E>>), input()->Option<&T>, result()->Option<&R>",
        name: "Recoverable transition",
        purpose: "Advance a uniquely owned pending payload into a completed result while allowing a failed operation to return its payload for retry.",
        assumption: "Transition operation consumes the pending payload and must return it with a failure; once complete, the operation cannot run again.",
        example: "RecoverableTransition::pending(input)",
        requires: &[],
        aliases: &["recoverable transition"],
    }
    "backend.checked_batch@0.1.0" => "checked_batch.rs" {
        binding: stringify!(use app_components::checked_batch::CheckedBatch;),
        interface: "CheckedBatch<T>::check(values:Vec<T>,max_items,validate)->Result<Self,BatchCheckError<T,E>>, as_slice(), apply(operation)->Result<R,BatchApplyError<T,E>>, into_values()",
        name: "Checked batch",
        purpose: "Move owned records into a checked batch only after every caller-supplied validation succeeds.",
        assumption: "Validation and application observe logically immutable records. Failed application retains the checked records, but caller owns external side effects and any retry policy.",
        example: "CheckedBatch::check(values, max_items, validate)",
        requires: &[],
        aliases: &["checked batch", "validate then apply"],
    }
    "backend.versioned_value@0.1.0" => "versioned_value.rs" {
        binding: stringify!(use app_components::versioned_value::VersionedValue;),
        interface: "VersionedValue::new(value), get(), version(), update(expected_version, new_value), update_with(expected_version, make)",
        name: "Optimistic versioned value",
        purpose: "Update a value only when the caller names the version it based the change on.",
        assumption: "Stale writers get their value back with the current version. The maker closure runs only after the version check.",
        example: "Guard a shared configuration document against lost updates.",
        requires: &[],
        aliases: &["versioned value", "optimistic locking", "stale version check"],
    }
    "backend.undo_history@0.1.0" => "undo_history.rs" {
        binding: stringify!(use app_components::undo_history::UndoHistory;),
        interface: "UndoHistory::new(initial, capacity), current(), record(next), undo() -> Option<&T>, redo() -> Option<&T>",
        name: "Bounded undo history",
        purpose: "Keep bounded undo and redo stacks of snapshot states around a current value.",
        assumption: "Recording a new state clears redo. Undo depth is capped; the oldest states drop first.",
        example: "Offer undo in an editor without unbounded memory.",
        requires: &[],
        aliases: &["undo history", "undo redo stack", "state history"],
    }
    "backend.bounded_counter@0.1.0" => "bounded_counter.rs" {
        binding: stringify!(use app_components::bounded_counter::BoundedCounter;),
        interface: "BoundedCounter::new(min, max, initial), value(), try_add(delta), try_set(value), saturating_add(delta)",
        name: "Bounded counter",
        purpose: "Keep a counter within inclusive bounds, rejecting moves that would leave them.",
        assumption: "Rejected moves leave the value unchanged. Saturating moves clamp at the bounds.",
        example: "Track a level that must stay between empty and full.",
        requires: &[],
        aliases: &["bounded counter", "clamped counter", "range counter"],
    }
    "backend.eventual_value@0.1.0" => "eventual_value.rs" {
        binding: stringify!(use app_components::eventual_value::EventualValue;),
        interface: "EventualValue::new(value), set(value) -> u64, get(), get_if_newer(seen_version), replace_if(expected_version, value)",
        name: "Versioned eventual value",
        purpose: "Hold one value with a version readers poll to learn whether it changed.",
        assumption: "Every set bumps the version, even to an equal value. Versions saturate.",
        example: "Let pollers skip unchanged configuration cheaply.",
        requires: &[],
        aliases: &["eventual value", "versioned cell", "poll for changes"],
    }
}
