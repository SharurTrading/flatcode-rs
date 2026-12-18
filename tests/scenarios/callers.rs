use app_components::time_window::within_window as inside_inspection_window;
use app_components::time_window::within_window as inside_retry_window;

#[derive(Debug, Eq, PartialEq)]
enum Inspection {
    Assigned,
    NeedsReview,
}

fn inspection(scheduled_minute: u64, current_minute: u64, inspector_available: bool) -> Inspection {
    if inspector_available && inside_inspection_window(scheduled_minute, current_minute, 15) {
        Inspection::Assigned
    } else {
        Inspection::NeedsReview
    }
}

fn retry_delivery(sent_ms: u64, now_ms: u64, attempts: u32) -> bool {
    attempts < 3 && inside_retry_window(sent_ms, now_ms, 500)
}

#[test]
fn inspections_require_staff_even_during_the_grace_period() {
    assert_eq!(inspection(60, 59, true), Inspection::NeedsReview);
    assert_eq!(inspection(60, 75, false), Inspection::NeedsReview);
    assert_eq!(inspection(60, 75, true), Inspection::Assigned);
    assert_eq!(inspection(60, 76, true), Inspection::NeedsReview);
}

#[test]
fn delivery_retries_stop_at_either_limit() {
    assert!(retry_delivery(100, 600, 2));
    assert!(!retry_delivery(100, 601, 2));
    assert!(!retry_delivery(100, 600, 3));
}
