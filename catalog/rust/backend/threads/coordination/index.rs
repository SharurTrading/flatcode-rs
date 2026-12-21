modules! {
    "backend.sync_latest_value@0.1.0" => "sync_latest_value.rs" {
        binding: stringify!(use app_components::sync_latest_value::SyncLatestValue;),
        interface: "SyncLatestValue<T>::new(), publish(value)->Result<Option<T>,PublishError<T>>, take()->Result<Option<T>,TakeError>, close()->Result<(),TakeError>",
        name: "Sync latest value",
        purpose: "Exchange only the latest owned value through a synchronized single-slot mailbox.",
        assumption: "Publishing replaces a previously unread value and returns the replaced value; close prevents new publication but a retained value remains readable; poison is reported.",
        example: "SyncLatestValue::new()",
        requires: &[],
        aliases: &["sync latest value"],
    }
}
