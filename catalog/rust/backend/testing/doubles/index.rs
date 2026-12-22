modules! {
    "backend.manual_clock@0.1.0" => "manual_clock.rs" {
        binding: stringify!(use app_components::manual_clock::ManualClock;),
        interface: "ManualClock::new(start_tick), now_tick(), advance(delta_ticks), set(tick), advance_to(tick)",
        name: "Manual test clock",
        purpose: "A tick clock for tests that only moves when the test advances it.",
        assumption: "Reads never advance time. Backward moves are rejected with state unchanged; advance saturates.",
        example: "Step a retry schedule deterministically through its deadlines.",
        requires: &[],
        aliases: &["manual clock", "fake clock", "test clock", "controlled clock"],
    }
    "backend.scripted_failures@0.1.0" => "scripted_failures.rs" {
        binding: stringify!(use app_components::scripted_failures::FailureScript;),
        interface: "FailureScript::fail_then_succeed(failures), from_script(script, after_script), should_fail(), failures_remaining(), reset()",
        name: "Scripted failure sequence",
        purpose: "Decide per call whether a test double fails, replaying the same script after reset.",
        assumption: "True means fail. After the script, the after-script value answers forever.",
        example: "Make a fake store fail twice so a retry loop proves it recovers.",
        requires: &[],
        aliases: &["scripted failures", "failure script", "fail then succeed", "failure injection"],
    }
    "backend.recording_sink@0.1.0" => "recording_sink.rs" {
        binding: stringify!(use app_components::recording_sink::RecordingSink;),
        interface: "RecordingSink::new(), record(item), record_all(items), recorded(), take_recorded(), last(), count()",
        name: "Recording test sink",
        purpose: "Record every item a test hands to a sink for later assertion.",
        assumption: "Recording grows without bound until cleared or taken; it is a test double, not a production sink.",
        example: "Assert the exact events a workflow emitted, in order.",
        requires: &[],
        aliases: &["recording sink", "spy sink", "capturing sink", "test sink"],
    }
    "backend.sequential_ids@0.1.0" => "sequential_ids.rs" {
        binding: stringify!(use app_components::sequential_ids::SequentialIds;),
        interface: "SequentialIds::new(first_id), next_id(), peek_next(), issued(), reset(first_id)",
        name: "Sequential id source",
        purpose: "Issue deterministic sequential ids for tests.",
        assumption: "Saturates at the u64 maximum instead of wrapping. Reset zeroes the issued count.",
        example: "Give fixture records predictable ids 1, 2, 3.",
        requires: &[],
        aliases: &["sequential ids", "deterministic ids", "fake id source"],
    }
    "backend.countdown_latch@0.1.0" => "countdown_latch.rs" {
        binding: stringify!(use app_components::countdown_latch::CountDownLatch;),
        interface: "CountDownLatch::new(count), count_down(), wait_until_zero(timeout) -> bool, count(), is_zero()",
        name: "Count-down latch for tests",
        purpose: "Block test threads until a countdown reaches zero or a timeout passes.",
        assumption: "A poisoned lock is recovered so one panicking thread cannot wedge waiters. Zero timeout polls once.",
        example: "Hold a worker test until both producers finish.",
        requires: &[],
        aliases: &["countdown latch", "test latch", "wait for workers"],
    }
    "backend.fake_handler@0.1.0" => "fake_handler.rs" {
        binding: stringify!(use app_components::fake_handler::FakeHandler;),
        interface: "FakeHandler::new(responses, exhausted_error), handle(input) -> Result<R, E>, calls(), remaining_responses()",
        name: "Scripted handler double",
        purpose: "Answer handler calls from a scripted response queue while recording every input.",
        assumption: "Exhausting the script returns the configured error. Recorded inputs grow without bound.",
        example: "Drive a retry loop through two failures then success.",
        requires: &[],
        aliases: &["fake handler", "scripted handler", "handler double"],
    }
    "backend.fake_sleeper@0.1.0" => "fake_sleeper.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::fake_sleeper::FakeSleeper;),
        interface: "FakeSleeper::new(), sleep(duration).await, recorded(), total_requested(), clear()",
        name: "Recording fake sleeper",
        purpose: "Record requested sleep durations in async tests without really waiting.",
        assumption: "Sleeps resolve after one yield. Recordings grow until cleared.",
        example: "Assert a retry loop asked for the right delays.",
        requires: &[],
        aliases: &["fake sleeper", "sleep double", "recorded delays"],
    }
    "backend.gated_handler@0.1.0" => "gated_handler.rs" {
        binding: stringify!(use app_components::gated_handler::GatedHandler;),
        interface: "GatedHandler::new(responses, exhausted_error, latch_count, timeout), handle(input), release_one(), calls()",
        name: "Latch-gated handler double",
        purpose: "Block a scripted handler behind a count-down latch so tests control when it proceeds.",
        assumption: "Timed-out calls are not recorded. The latch releases every later call once open.",
        example: "Hold a request in flight while asserting intermediate state.",
        requires: &["backend.countdown_latch@0.1.0", "backend.fake_handler@0.1.0"],
        aliases: &["gated handler", "blocking double", "latch handler"],
    }
}
