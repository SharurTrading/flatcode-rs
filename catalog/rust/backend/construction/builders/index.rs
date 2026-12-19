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
}
