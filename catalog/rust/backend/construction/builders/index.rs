modules! {
    "backend.request_service_builder@0.1.0" => "request_service_builder.rs" {
        binding: stringify!(use app_components::request_service_builder::RequestServiceBuilder;),
        interface: "RequestServiceBuilder::new(NonZeroUsize), with_decoder(D) -> DecodedServiceBuilder<D>, DecodedServiceBuilder::build(H) -> RequestService<D,H>, RequestService::serve(&mut self, &[u8]) -> Result<Reply,RequestFailure<DecodeError,HandleError>> where D: FnMut(&[u8]) -> Result<Request,DecodeError>, H: FnMut(Request) -> Result<Reply,HandleError>",
        name: "Typed staged builder for a bounded request service",
        purpose: "Require a byte limit, decoder and type-compatible handler at construction. Reject oversized inputs before either stage runs, skip handling after decode failure and distinguish handler errors.",
        assumption: "Limit is the input length in bytes and includes its exact boundary. Stages execute synchronously with exclusive service access. Callers supply application rules, side effects and resource bounds beyond input size.",
        example: "Assemble a report endpoint from a text decoder and typed report handler with a configured request size limit.",
        requires: &[],
        aliases: &["typestate builder", "builder pattern", "staged builder", "required builder fields", "typed service construction", "request service pipeline", "bounded request handler"],
    }
    "backend.staged_pipeline_builder@0.1.0" => "staged_pipeline_builder.rs" {
        binding: stringify!(use app_components::staged_pipeline_builder::StagedPipelineBuilder;),
        interface: "StagedPipelineBuilder::new(), stage(name, stage_fn) -> Self, stage_names(), finish() -> Result<StagePipeline, EmptyPipeline>",
        name: "Validating stage pipeline builder",
        purpose: "Collect named pipeline stages and refuse to build an empty pipeline.",
        assumption: "Stage names are labels and may repeat; failures report by stage index.",
        example: "Fail fast when no transform stages were wired.",
        requires: &["backend.stage_pipeline@0.1.0"],
        aliases: &["pipeline builder", "staged pipeline builder", "validated pipeline"],
    }
}
