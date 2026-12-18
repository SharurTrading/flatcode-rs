modules! {
    "storage.event_projection@0.1.0" => "event_projection.rs" {
        binding: stringify!(use app_components::event_projection::EventProjection;),
        interface: "EventProjection<S>::new(state,cursor); apply_page(events: &[(u64,T)], reduce) -> Result<(), ProjectionError<E>>; state(); cursor()",
        name: "Staged event projection update",
        purpose: "Stage an entire contiguous page through a reducer and publish state with its cursor only after success.",
        assumption: "Initial checkpoint is caller-validated. Reducer is pure and avoids external side effects.",
        example: "Rebuild a materialized view from a page of ordered events.",
        requires: &[],
        aliases: &[
            "projection checkpoint",
            "materialized event view",
            "event reducer",
            "replay transaction",
        ],
    }
}
