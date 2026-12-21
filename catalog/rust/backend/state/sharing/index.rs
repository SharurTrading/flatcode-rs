modules! {
    "backend.shared_revision_snapshot@0.1.0" => "shared_revision_snapshot.rs" {
        binding: stringify!(use app_components::shared_revision_snapshot::SharedRevisionSnapshot;),
        interface: "SharedRevisionSnapshot<T>::new(initial), snapshot()->Result<Snapshot<T>,SnapshotPoisoned>, replace(expected,candidate)->Result<Snapshot<T>,SnapshotReplaceError<T>>",
        name: "Shared revision snapshot",
        purpose: "Share immutable snapshots across threads while committing replacements only for the expected current revision.",
        assumption: "Snapshots are logically immutable; retained reader handles remain valid after replacement; lock poisoning and revision exhaustion are explicit failures.",
        example: "SharedRevisionSnapshot::new(initial)",
        requires: &[],
        aliases: &["shared revision snapshot"],
    }
}
