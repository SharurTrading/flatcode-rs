modules! {
    "data.scripted_port@0.1.0" => "scripted_port.rs" {
        binding: stringify!(use app_components::scripted_port::ScriptedPort;),
        interface: "ScriptedPort<I,O,E>::new(expectations:VecDeque<ExpectedCall<I,O,E>>), call(input)->Result<O,ScriptCallError<I,E>>, next_expected(), finish()",
        name: "Scripted port",
        purpose: "Model a deterministic outbound port fake with an ordered script of expected inputs and owned results.",
        assumption: "Arguments must match the next expected call exactly; mismatches leave the script untouched. Modeled service failures differ from incorrect test interaction.",
        example: "ScriptedPort::new(expectations)",
        requires: &[],
        aliases: &["scripted port", "test double"],
    }
}
