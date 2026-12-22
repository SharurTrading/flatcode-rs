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
    "backend.rate_limited_handler@0.1.0" => "rate_limited_handler.rs" {
        binding: stringify!(use app_components::rate_limited_handler::RateLimitedHandler;),
        interface: "RateLimitedHandler::new(capacity_tokens, refill_tokens_per_tick, now_tick), handle(cost_tokens, now_tick, handler)",
        name: "Rate-limited handler",
        purpose: "Spend token-bucket tokens before running a handler, reporting rate limiting without running it.",
        assumption: "Tokens pay for the attempt: handler failure does not refund. Caller supplies nondecreasing ticks.",
        example: "Throttle an expensive endpoint per token cost.",
        requires: &["backend.token_bucket@0.1.0"],
        aliases: &["rate-limited handler", "throttled handler", "handler token bucket"],
    }
    "backend.circuit_breaking_handler@0.1.0" => "circuit_breaking_handler.rs" {
        binding: stringify!(use app_components::circuit_breaking_handler::CircuitBreakingHandler;),
        interface: "CircuitBreakingHandler::new(failure_threshold, cooldown_ticks), handle(now_tick, handler) -> CircuitOutcome<R, E>",
        name: "Circuit-breaking handler",
        purpose: "Refuse to run a handler while its circuit breaker is open, feeding outcomes back to the breaker.",
        assumption: "Every handler error counts as a failure; map benign errors before wrapping if they must not trip the breaker.",
        example: "Fail fast while a downstream dependency is known-bad.",
        requires: &["backend.circuit_breaker@0.1.0"],
        aliases: &["circuit breaker handler", "fail-fast handler gate"],
    }
    "backend.retrying_handler@0.1.0" => "retrying_handler.rs" {
        binding: stringify!(use app_components::retrying_handler::RetryingHandler;),
        interface: "RetryingHandler::new(first_delay_ticks, max_delay_ticks, deadline_tick), attempt(now_tick, handler) -> AttemptOutcome<R, E>",
        name: "Deadline retrying handler",
        purpose: "Run a handler and report either completion, the tick to retry at, or exhaustion.",
        assumption: "The caller owns waiting between attempts; this state machine never sleeps.",
        example: "Drive retries from an event loop without blocking it.",
        requires: &["backend.deadline_backoff@0.1.0"],
        aliases: &["retrying handler", "retry state machine", "retry at tick"],
    }
    "backend.timeout_budget_handler@0.1.0" => "timeout_budget_handler.rs" {
        binding: stringify!(use app_components::timeout_budget_handler::handle_within_budget;),
        interface: "handle_within_budget(budget, now_tick, handler) -> BudgetOutcome<R, E>",
        name: "Deadline-budget handler gate",
        purpose: "Skip work whose budget expired and distinguish on-time, late, and failed results.",
        assumption: "The handler reports its finish tick. Late results return to the caller, never roll back.",
        example: "Refuse a request stage whose deadline already passed.",
        requires: &["runtime.deadline_budget@0.1.0"],
        aliases: &["timeout budget handler", "deadline handler", "late result classification"],
    }
}
