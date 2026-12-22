modules! {
    "backend.request_mediator@0.1.0" => "request_mediator.rs" {
        binding: stringify!(use app_components::request_mediator::RequestMediator;),
        interface: "RequestMediator::new(), register<Q: Request,F: FnMut(&Q) -> Result<Q::Response,Q::Error> + 'static>(F) -> Result<(),DuplicateHandler<F>>, unregister<Q: Request>() -> bool, dispatch<Q: Request>(&Q) -> Result<Q::Response,DispatchError<Q::Error>>",
        name: "Typed synchronous request mediator",
        purpose: "Route requests by concrete Rust request type to unique registered handlers, preserving associated response and error types, reporting unknown request types, and recovering duplicate registrations.",
        assumption: "Single-threaded synchronous dispatch. The caller implements Request for each message type; callbacks own their captured state or borrow static state. Callbacks must not recursively borrow the mediator.",
        example: "Route independent reporting and lookup requests through a shared host mediator while keeping business handlers independently defined.",
        requires: &[],
        aliases: &["mediator pattern", "mediator", "typed command bus", "request reply dispatcher", "type keyed handlers", "in-process request routing"],
    }
    "backend.command_gateway@0.1.0" => "command_gateway.rs" {
        binding: stringify!(use app_components::command_gateway::CommandGateway;),
        interface: "CommandGateway::new(validators, idempotency_capacity, max_key_bytes), handle(key, input, routes, handlers) -> GatewayOutcome",
        name: "Validating command gateway",
        purpose: "Validate, route by decision table, and idempotently dispatch a command in one guarded path.",
        assumption: "Validation and routing failures never consume the idempotency key.",
        example: "Accept external commands once, only when valid and routable.",
        requires: &["backend.validation_pipeline@0.1.0", "backend.idempotent_dispatch@0.1.0", "backend.idempotency@0.1.0", "backend.decision_table@0.1.0"],
        aliases: &["command gateway", "validated dispatch", "command intake"],
    }
}
