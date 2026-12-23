//! Follow submitted work through queues, persistence, replay and shutdown.
use crate::{
    add_band_charge::add_band_charge,
    job_board::{JobBoard, SubmitError},
    latest_pipeline::{PipelineExit, latest_pipeline},
    mailbox_capacity::MailboxCapacity,
    request_client::{Rejected, request_channel},
    revision_mailbox::revision_mailbox,
    revision_status::{CurrentStatus, RevisionStatus},
    save_session::{LocalStore, Mutation, SaveSession, SaveStatus, StoreError},
    shutdown_signal::shutdown_signal,
    worker_service::{ServiceExit, worker_service},
};
use std::{
    num::{NonZeroU32, NonZeroUsize},
    sync::mpsc,
    time::Duration,
};
use tokio::sync::watch;

fn put(key: u8, value: u8) -> Mutation {
    Mutation::Put {
        key: vec![key],
        value: vec![value],
    }
}

#[test]
fn background_save_replays_only_confirmed_edits_after_a_stale_commit()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("inventory");
    let limit = NonZeroU32::new(256).expect("frame size");
    let mut store = LocalStore::open(&path, limit)?;
    assert_eq!(store.commit(0, &[put(1, 10), put(2, 20)])?, 1);
    assert!(matches!(
        store.commit(0, &[put(1, 99)]),
        Err(StoreError::Conflict { actual: 1, .. })
    ));
    let mut session = SaveSession::start(store)?;
    session.changed();
    session
        .try_save(vec![
            put(2, 25),
            Mutation::Delete { key: vec![2] },
            put(3, 30),
        ])
        .expect("first save");
    session.changed();
    let status = session.finish();
    if let SaveStatus::Failed(error) | SaveStatus::Uncertain(error) = &status {
        return Err(error.to_string().into());
    }
    assert!(matches!(status, SaveStatus::Modified));
    let reopened = LocalStore::open(&path, limit)?;
    assert_eq!(reopened.revision(), 2);
    assert_eq!(reopened.get(&[1]), Some([10].as_slice()));
    assert_eq!(reopened.get(&[2]), None);
    assert_eq!(reopened.get(&[3]), Some([30].as_slice()));
    Ok(())
}

#[test]
fn queued_cancellation_and_duplicate_rejection_do_not_reach_the_writer() {
    let (started, ready) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let (written, log) = mpsc::channel();
    let mut board = JobBoard::start(NonZeroUsize::MIN, move |item, _: &dyn Fn(())| {
        if item == 10 {
            started.send(()).expect("notify test");
            gate.recv_timeout(Duration::from_secs(5))
                .expect("release processor");
        }
        written.send(item).expect("record delivery");
        Ok::<_, ()>(())
    })
    .expect("start serial processor");
    board.submit("first", 10).expect("admit");
    ready
        .recv_timeout(Duration::from_secs(5))
        .expect("active first job");
    board.submit("second", 20).expect("one waiting slot");
    assert!(matches!(
        board.submit("second", 21),
        Err(SubmitError::Duplicate("second", 21))
    ));
    assert_eq!(board.cancel(&"second"), Some(20));
    board.submit("third", 30).expect("released slot");
    release.send(()).expect("resume");
    board.shutdown().expect("join worker");
    assert_eq!(log.into_iter().collect::<Vec<_>>(), [10, 30]);
}

#[tokio::test(flavor = "current_thread")]
async fn draining_billing_preserves_admitted_invoices_and_rejects_later_orders() {
    let (client, requests) = request_channel(MailboxCapacity::new(2).expect("two invoices"));
    let (trigger, shutdown) = shutdown_signal();
    let first = client.try_submit(11).expect("admit first");
    let second = client.try_submit(u64::MAX).expect("admit second");
    assert!(matches!(client.try_submit(31), Err(Rejected::Full(31))));
    trigger.drain();
    let service = worker_service(
        requests,
        shutdown,
        NonZeroUsize::MIN,
        |quantity| async move {
            let base = add_band_charge(0, quantity, 0, 10, 4);
            add_band_charge(base, quantity, 10, 30, 2)
        },
    );
    let exit = tokio::time::timeout(Duration::from_secs(5), service)
        .await
        .expect("service exits")
        .expect("tasks complete");
    assert_eq!(exit, ServiceExit::Drained);
    assert_eq!(first.await.expect("first invoice"), 42);
    assert_eq!(second.await.expect("second invoice"), 80);
    assert!(matches!(client.try_submit(32), Err(Rejected::Closed(32))));
}

#[tokio::test(flavor = "current_thread")]
async fn changing_the_query_never_displays_an_old_result_as_current() {
    let (mut queries, input) = revision_mailbox();
    let (output, mut view) = watch::channel(RevisionStatus::Idle);
    let (trigger, shutdown) = shutdown_signal();
    let task = tokio::spawn(latest_pipeline(
        input,
        output,
        shutdown,
        |query| async move {
            let mut index = crate::record_index::RecordIndex::default();
            index.replace(1, (), "blue van");
            index.replace(2, (), "red truck");
            index.page(query.value, 0, NonZeroUsize::MIN).1
        },
    ));
    let old = queries.submit("blue").expect("live search");
    let displayed = |revision| {
        move |state: &RevisionStatus<Vec<u64>>| {
            matches!(state.current(Some(revision)), CurrentStatus::Finished(_))
        }
    };
    {
        let stale = tokio::time::timeout(Duration::from_secs(5), view.wait_for(displayed(old)))
            .await
            .expect("first result")
            .expect("open");
        assert_eq!(stale.current(Some(old)), CurrentStatus::Finished(&vec![1]));
    }
    let new = queries.submit("red").expect("second search");
    assert_eq!(view.borrow().current(Some(new)), CurrentStatus::Pending);
    {
        let latest = tokio::time::timeout(Duration::from_secs(5), view.wait_for(displayed(new)))
            .await
            .expect("second result")
            .expect("open");
        assert_eq!(latest.current(Some(new)), CurrentStatus::Finished(&vec![2]));
    }
    trigger.abort();
    assert_eq!(task.await.expect("joined"), PipelineExit::Shutdown);
}
