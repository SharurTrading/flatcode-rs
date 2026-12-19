use app_components::time_window::within_window as inside_inspection_window;
use app_components::time_window::within_window as inside_retry_window;

#[test]
fn a_network_budget_preserves_device_ids_when_some_devices_are_unreachable() {
    use app_components::{
        knapsack_selection::knapsack_selection, weighted_distances::weighted_distances,
    };

    let links = [vec![(1, 7), (2, 2)], vec![], vec![(1, 1)], vec![]];
    let costs = weighted_distances(&links, 0, |&link| link).expect("valid links");
    let devices = [(3, 99), (1, 7), (2, 4), (2, 4)];
    let (ids, candidates): (Vec<_>, Vec<_>) = devices
        .iter()
        .enumerate()
        .filter_map(|(id, &(site, value))| {
            let cost = usize::try_from(costs[site]?).ok()?;
            Some((id, (cost, value)))
        })
        .unzip();
    let plan = knapsack_selection(&candidates, 4, 20).expect("four rows of five cells");
    let selected: Vec<_> = plan.item_indices.iter().map(|&index| ids[index]).collect();
    assert_eq!(selected, [2, 3]);
    assert_eq!(plan.used_weight, 4);
    assert_eq!(plan.total_value, 8);
}

#[test]
fn a_reset_or_a_missing_period_breaks_a_run_of_high_traffic() {
    use app_components::{
        period_counter_totals::counter_periods, threshold_runs::consecutive_runs,
    };
    use std::num::NonZeroU64;

    let samples = [
        (40, 8),
        (41, 14),
        (45, 20),
        (50, 7),
        (55, 15),
        (65, 24),
        (70, 31),
    ];
    let width = NonZeroU64::new(5).expect("positive width");
    let periods = counter_periods(&samples, 40, width).expect("ordered observations");
    let minimum = NonZeroU64::new(2).expect("positive length");
    let bursts = consecutive_runs(&periods, minimum, |period| {
        (period.reset_count == 0 && period.total_increase >= 6).then_some(period.period_index)
    });
    let indices: Vec<Vec<_>> = bursts
        .iter()
        .map(|run| run.iter().map(|period| period.period_index).collect())
        .collect();
    assert_eq!(indices, [vec![0, 1], vec![5, 6]]);
}

#[test]
fn a_clinic_can_locate_an_invalid_booking_through_the_shared_slots_api() {
    use app_components::shared_slots::{CalendarError, ReversedInterval, shared_slots};
    use std::num::NonZeroU64;

    let end = 4;
    let room = [1..3, 8..end];
    assert_eq!(
        shared_slots(&[&[], &room], 0..10, NonZeroU64::MIN),
        Err(CalendarError::ReversedBusy(ReversedInterval {
            calendar_index: 1,
            interval_index: 1,
        }))
    );
}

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

#[test]
fn print_requests_reach_the_right_printer_only_after_validation() {
    use app_components::{
        handler_chain::{HandlerChain, Handling},
        request_service_builder::{RequestFailure, RequestServiceBuilder},
    };
    use std::num::NonZeroUsize;

    let mut printers = HandlerChain::new();
    printers.push(|job: String| match job.as_str() {
        "photo" => Handling::Handled("photo booth"),
        "proof" => Handling::Failed {
            request: job,
            error: "out of ink",
        },
        _ => Handling::Declined(job),
    });
    printers.push(|_| Handling::Handled("office printer"));

    let limit = NonZeroUsize::new(5).unwrap();
    let mut service = RequestServiceBuilder::new(limit)
        .with_decoder(|bytes: &[u8]| std::str::from_utf8(bytes).map(str::to_owned))
        .build(move |job| match printers.dispatch(job) {
            Handling::Handled(printer) => Ok(printer),
            Handling::Failed { error, .. } => Err(error),
            Handling::Declined(_) => Err("no printer"),
        });

    assert_eq!(service.serve(b"photo"), Ok("photo booth"));
    assert_eq!(service.serve(b"memo"), Ok("office printer"));
    assert_eq!(
        service.serve(b"proof"),
        Err(RequestFailure::Handle("out of ink"))
    );
    assert!(matches!(
        service.serve(&[0xff]),
        Err(RequestFailure::Decode(_))
    ));
    assert_eq!(
        service.serve(b"poster"),
        Err(RequestFailure::TooLarge { length: 6, limit })
    );
}
