use crate::{
    bounded_blocking::BlockingPool,
    local_store::{LocalStore, StoreError},
    mailbox_capacity::MailboxCapacity,
    mutation::Mutation,
    request_client::{Rejected, request_channel},
    shutdown_signal::shutdown_signal,
    worker_service::{ServiceExit, worker_service},
};
use std::num::{NonZeroU32, NonZeroUsize};

#[derive(Debug, PartialEq, Eq)]
struct SaveNote {
    revision: u64,
    title: &'static str,
}

#[tokio::test(flavor = "current_thread")]
async fn drain_commits_accepted_updates_and_a_stale_writer_cannot_revert_them() {
    let directory = tempfile::tempdir().expect("new journal directory");
    let journal = directory.path().join("notes");
    let frame = NonZeroU32::new(4096).expect("frame bound");
    let capacity = MailboxCapacity::new(3).expect("bounded queue");
    let (client, requests) = request_channel::<SaveNote, _>(capacity);
    let (trigger, shutdown) = shutdown_signal();
    let save = |revision, title| client.try_submit(SaveNote { revision, title });
    let first = save(0, "Draft").expect("admission");
    let conflict = save(0, "Stale").expect("admission");
    let last = save(1, "Ready").expect("admission");
    assert!(matches!(
        save(2, "Overflow"),
        Err(Rejected::Full(SaveNote {
            title: "Overflow",
            ..
        }))
    ));

    trigger.drain();
    let path = journal.clone();
    let io = BlockingPool::new(capacity);
    let exit = worker_service(requests, shutdown, NonZeroUsize::MIN, move |note| {
        let path = path.clone();
        let pool = io.clone();
        async move {
            pool.run(move || {
                let mut notes = LocalStore::open(&path, frame)?;
                notes.commit(
                    note.revision,
                    &[Mutation::Put {
                        key: b"title".to_vec(),
                        value: note.title.as_bytes().to_vec(),
                    }],
                )
            })
            .await
            .expect("blocking task")
        }
    })
    .await
    .expect("worker exit");
    assert_eq!(exit, ServiceExit::Drained);
    assert_eq!(first.await.expect("reply").expect("commit"), 1);
    assert!(matches!(
        conflict.await.expect("reply"),
        Err(StoreError::Conflict {
            expected: 0,
            actual: 1
        })
    ));
    assert_eq!(last.await.expect("reply").expect("commit"), 2);
    assert!(matches!(save(2, "Closed"), Err(Rejected::Closed(_))));
    let reopened = LocalStore::open(&journal, frame).expect("replay");
    assert_eq!(reopened.revision(), 2);
    assert_eq!(reopened.get(b"title"), Some(b"Ready".as_slice()));
}
