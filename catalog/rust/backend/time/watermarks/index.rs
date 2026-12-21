modules! {
    "backend.event_time_buffer@0.1.0" => "event_time_buffer.rs" {
        binding: stringify!(use app_components::event_time_buffer::EventTimeBuffer;),
        interface: "EventTimeBuffer<T>::new(capacity), push(timestamp,value)->Result<(),RejectedEvent<T>>, advance(watermark)->Result<Vec<(u64,T)>,WatermarkError>",
        name: "Event time buffer",
        purpose: "Hold out-of-order events until an advancing event-time watermark releases an ordered prefix.",
        assumption: "Watermark is inclusive; late events are rejected with their original values; arrival order breaks equal-timestamp ties.",
        example: "EventTimeBuffer::new(capacity)",
        requires: &[],
        aliases: &["event time buffer"],
    }
}
