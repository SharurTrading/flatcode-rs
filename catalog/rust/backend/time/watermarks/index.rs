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
    "backend.stream_watermarks@0.1.0" => "stream_watermarks.rs" {
        binding: stringify!(use app_components::stream_watermarks::StreamWatermarks;),
        interface: "StreamWatermarks::advance(stream, watermark_tick, now_tick) -> bool, global_watermark(now, idle_timeout_ticks) -> Option<u64>",
        name: "Multi-stream watermark",
        purpose: "Track the minimum watermark across streams that are not idle.",
        assumption: "Per-stream watermarks never move backward. Idle streams stop holding the global watermark back.",
        example: "Release event-time windows once every active input passes them.",
        requires: &[],
        aliases: &["stream watermarks", "global watermark", "event time progress"],
    }
    "backend.heartbeat_watermark@0.1.0" => "heartbeat_watermark.rs" {
        binding: stringify!(use app_components::heartbeat_watermark::HeartbeatWatermark;),
        interface: "HeartbeatWatermark::new(), advance(stream, watermark, now), global_watermark(now, idle_timeout), silent_streams(now, timeout)",
        name: "Heartbeat-gated watermark",
        purpose: "Take the global watermark as the minimum over streams whose heartbeat is still fresh.",
        assumption: "Every advance heartbeats. Silent streams are excluded from gating and reported separately.",
        example: "Release event-time windows without waiting on a dead input.",
        requires: &["backend.stream_watermarks@0.1.0", "backend.heartbeat_tracker@0.1.0"],
        aliases: &["heartbeat watermark", "liveness watermark", "silent stream exclusion"],
    }
}
