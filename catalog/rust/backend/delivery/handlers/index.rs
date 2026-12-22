modules! {
    "backend.handler_chain@0.1.0" => "handler_chain.rs" {
        binding: stringify!(use app_components::handler_chain::HandlerChain;),
        interface: "HandlerChain<'a,Q,R,E>::new(), push(impl FnMut(Q) -> Handling<Q,R,E> + 'a), dispatch(Q) -> Handling<Q,R,E>",
        name: "Ordered accepting or declining request handlers",
        purpose: "Pass an owned request through heterogeneous handlers in registration order, stop on acceptance or failure, and return the owned request if nobody accepts.",
        assumption: "Single-threaded synchronous callbacks; declining handlers must return requests intact and safe for fallback. Accepting handlers own recovery and return a failed request with its typed error.",
        example: "Try runtime-configured import handlers until one recognizes a file format, retaining unsupported input for recovery.",
        requires: &[],
        aliases: &["chain of responsibility", "fallthrough request handlers", "short-circuit handler chain", "recover unhandled request"],
    }
    "backend.middleware_stack@0.1.0" => "middleware_stack.rs" {
        binding: stringify!(use app_components::middleware_stack::MiddlewareStack;),
        interface: "MiddlewareStack<'a,Q,R,E>::new(), push(impl for<'next> FnMut(Q, Next<'next,'a,Q,R,E>) -> Result<R,E> + 'a), run(Q, impl FnMut(Q) -> Result<R,E>) -> Result<R,E>; Next::run(self,Q) -> Result<R,E>",
        name: "Nested synchronous request middleware",
        purpose: "Wrap a terminal handler with runtime-selected middleware in append order, support request and result transformations or early rejection, and give each layer an at-most-once continuation.",
        assumption: "Single-threaded synchronous callbacks; caller bounds stack depth and defines error propagation, recovery and side effects inside layers. Calling the continuation consumes it.",
        example: "Compose request admission and outcome auditing around a service operation with scoped before and after logic.",
        requires: &[],
        aliases: &["middleware pipeline", "decorator", "around advice", "interceptor stack", "request response middleware", "onion middleware"],
    }
    "backend.stage_pipeline@0.1.0" => "stage_pipeline.rs" {
        binding: stringify!(use app_components::stage_pipeline::StagePipeline;),
        interface: "StagePipeline<'a,T,E>::new(), push(impl FnMut(T) -> Result<T,RejectedStage<T,E>> + 'a), run(T) -> Result<T,PipelineFailure<T,E>>",
        name: "Ordered transform pipeline with recoverable input",
        purpose: "Apply heterogeneous same-type stages in append order, stop at the first rejection, and retain that stage's zero-based index, rejected value and error.",
        assumption: "Single-threaded synchronous callbacks; every failing stage must recover its input. Earlier transformations and effects persist. Retrying from the beginning requires caller-defined retry safety.",
        example: "Compose configured text normalization and validation stages, returning the value at the first failed step.",
        requires: &[],
        aliases: &["transformation pipeline", "processing stages", "fallible pipeline", "recover rejected input", "pipe and filter"],
    }
    "backend.validation_pipeline@0.1.0" => "validation_pipeline.rs" {
        binding: stringify!(use app_components::validation_pipeline::collect_validation_errors;),
        interface: "collect_validation_errors(&value, validators) -> Vec<E>, first_validation_error(&value, validators) -> Result<(), E>, is_valid(&value, validators)",
        name: "Ordered validation pipeline",
        purpose: "Run ordered function-pointer validators either collecting every error in order or stopping at the first.",
        assumption: "Validators are pure, non-panicking checks over a borrowed value.",
        example: "Collect all signup form errors at once, or fail fast on the first.",
        requires: &[],
        aliases: &["validation pipeline", "collect all errors", "fail-fast validation", "validator chain"],
    }
    "backend.idempotent_dispatch@0.1.0" => "idempotent_dispatch.rs" {
        binding: stringify!(use app_components::idempotent_dispatch::IdempotentDispatch;),
        interface: "IdempotentDispatch::new(capacity, max_key_bytes), dispatch(key, handler) -> Result<DispatchOutcome<R>, DispatchError<E>>, claimed_count()",
        name: "Idempotent handler dispatch",
        purpose: "Run a handler only on the first claim of an idempotency key; forget the claim when the handler fails.",
        assumption: "Claims live as long as the dispatcher. A claim error never runs the handler.",
        example: "Process a payment webhook once per delivery id.",
        requires: &["backend.idempotency@0.1.0"],
        aliases: &["idempotent dispatch", "exactly-once handler", "dedup dispatch"],
    }
}
