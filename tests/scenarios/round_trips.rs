use crate::{
    borrow_ragged_rows::borrow_ragged_rows, byte_line_column::byte_line_column,
    decode_base64_standard::decode_base64_standard, decode_unsigned_leb128::decode_unsigned_leb128,
    encode_base64_standard::encode_base64_standard, encode_unsigned_leb128::encode_unsigned_leb128,
    flatten_ragged_rows::flatten_ragged_rows, integer_to_zigzag::integer_to_zigzag,
    line_column_byte::line_column_byte, pack_bit_fields::pack_bit_fields,
    premultiply_rgba::premultiply_rgba, unpack_bit_fields::unpack_bit_fields,
    unpremultiply_rgba::unpremultiply_rgba, zigzag_to_integer::zigzag_to_integer,
};

#[test]
fn diagnostic_locations_recover_every_utf8_boundary_including_eof() {
    let source = "工房\r\n\n📎 e\u{301}\n";
    for byte in 0..=source.len() {
        let location = byte_line_column(source, byte);
        let restored = location.and_then(|(line, column)| line_column_byte(source, line, column));
        assert_eq!(restored, source.is_char_boundary(byte).then_some(byte));
    }
}

#[test]
fn empty_rows_survive_storage_between_nonempty_rows() {
    let rows: &[&[u8]] = &[b"", b"front", b"", b"back", b""];
    let (data, offsets) = flatten_ragged_rows(rows).unwrap();
    assert_eq!(borrow_ragged_rows(&data, &offsets).as_deref(), Some(rows));
}

#[test]
fn signed_deltas_survive_zigzag_and_variable_length_encoding() {
    for delta in [i64::MIN, -65, -64, -1, 0, 1, 63, 64, i64::MAX] {
        let mut bytes = encode_unsigned_leb128(integer_to_zigzag(delta));
        let length = bytes.len();
        bytes.push(0);
        let (value, consumed) = decode_unsigned_leb128(&bytes).unwrap();
        assert_eq!(consumed, length);
        assert_eq!(zigzag_to_integer(value), delta);
    }
}

#[test]
fn base64_round_trips_each_padding_case_at_the_output_limit() {
    let bytes: Vec<u8> = (0..=u8::MAX).collect();
    for length in 0..=bytes.len() {
        let input = &bytes[..length];
        let encoded = encode_base64_standard(input, 344).unwrap();
        assert_eq!(
            decode_base64_standard(&encoded, length).as_deref(),
            Some(input)
        );
        if let Some(short) = length.checked_sub(1) {
            assert!(decode_base64_standard(&encoded, short).is_none());
        }
    }
}

#[test]
fn bit_fields_preserve_every_split_of_a_full_word() {
    for split in 1..64_u8 {
        let widths = [split, 64 - split];
        let word = 0xABCD_0123_4567_89EF;
        let values = unpack_bit_fields(word, &widths).unwrap();
        let fields = [(values[0], widths[0]), (values[1], widths[1])];
        assert_eq!(pack_bit_fields(&fields), Some(word));
    }
}

#[test]
fn reconstructing_a_color_keeps_every_representable_premultiplied_channel() {
    for alpha in 0..=u8::MAX {
        for channel in 0..=alpha {
            let stored = [channel, 0, alpha, alpha];
            let straight = unpremultiply_rgba(stored).unwrap();
            assert_eq!(premultiply_rgba(straight), stored);
        }
    }
}

#[test]
fn retry_after_a_short_write_commits_each_byte_once() {
    use crate::{
        pending_write::PendingWrite,
        scripted_writer::{ScriptedWriter, WriteStep},
    };
    use std::{io::ErrorKind, num::NonZeroUsize};

    let mut printer = ScriptedWriter::new(
        [
            WriteStep::Accept(NonZeroUsize::new(2).unwrap()),
            WriteStep::Error(ErrorKind::WouldBlock),
            WriteStep::Accept(NonZeroUsize::new(3).unwrap()),
        ]
        .into(),
    );
    let mut label = PendingWrite::new(b"label".to_vec());
    let failure = label.write_remaining(&mut printer).unwrap_err();
    assert_eq!(failure.cause.kind(), ErrorKind::WouldBlock);
    assert_eq!(printer.bytes(), b"la");
    assert_eq!(label.remaining(), b"bel");

    label.write_remaining(&mut printer).unwrap();
    assert_eq!(printer.bytes(), b"label");
    assert!(label.is_complete());
}

#[test]
fn bounded_relay_preserves_every_byte_across_scripted_interrupts_and_short_writes() {
    use crate::{
        bounded_relay::{BoundedRelay, RelayError},
        scripted_reader::{ReadStep, ScriptedReader},
        scripted_writer::{ScriptedWriter, WriteStep},
    };
    use std::{io::ErrorKind, num::NonZeroUsize};

    let mut source = ScriptedReader::new(
        [
            ReadStep::Error(ErrorKind::Interrupted),
            ReadStep::Bytes(b"pack-".iter().copied().collect()),
            ReadStep::Bytes(b"1234".iter().copied().collect()),
            ReadStep::End,
        ]
        .into(),
    );
    let mut spool = ScriptedWriter::new(
        [
            WriteStep::Accept(NonZeroUsize::new(2).unwrap()),
            WriteStep::Error(ErrorKind::WouldBlock),
            WriteStep::Accept(NonZeroUsize::new(10).unwrap()),
            WriteStep::Accept(NonZeroUsize::new(10).unwrap()),
        ]
        .into(),
    );
    let mut relay = BoundedRelay::new(9, NonZeroUsize::new(5).unwrap());

    let err = relay.relay(&mut source, &mut spool).unwrap_err();
    assert!(matches!(
        err,
        RelayError::Write(ref failure)
            if failure.written == 2 && failure.cause.kind() == ErrorKind::WouldBlock
    ));
    assert_eq!(spool.bytes(), b"pa");
    assert_eq!(relay.pending(), b"ck-");

    let copied = relay.relay(&mut source, &mut spool).unwrap();
    assert_eq!(copied, 9);
    assert_eq!(spool.bytes(), b"pack-1234");
    assert_eq!(relay.pending(), []);
}

#[test]
fn bounded_queue_preserves_order_and_ownership_for_two_distinct_callers() {
    use crate::bounded_queue::BoundedQueue;

    let mut orders = BoundedQueue::new(2).unwrap();
    orders.try_push(String::from("valve")).unwrap();
    orders.try_push(String::from("pump")).unwrap();
    let held_order = String::from("flush");
    let order_ptr = held_order.as_ptr();
    let returned_order = orders.try_push(held_order).unwrap_err().into_item();
    assert_eq!(returned_order.as_ptr(), order_ptr);
    let first_order = orders.pop().unwrap();
    orders.try_push(returned_order).unwrap();
    assert_eq!(
        [first_order, orders.pop().unwrap(), orders.pop().unwrap()],
        ["valve", "pump", "flush"]
    );

    let mut parcels = BoundedQueue::new(2).unwrap();
    parcels.try_push(10_u64).unwrap();
    parcels.try_push(11_u64).unwrap();
    let returned_parcel = parcels.try_push(12_u64).unwrap_err().into_item();
    let first_parcel = parcels.pop().unwrap();
    parcels.try_push(returned_parcel).unwrap();
    assert_eq!(
        [first_parcel, parcels.pop().unwrap(), parcels.pop().unwrap()],
        [10, 11, 12]
    );
}

#[test]
fn vectored_frames_round_trip_through_read_until_bounded_and_relay() {
    use crate::{
        bounded_relay::BoundedRelay,
        read_until_bounded::{DelimitedRecord, read_until_bounded},
        write_all_vectored_counted::write_all_vectored_counted,
    };
    use std::{io::Cursor, num::NonZeroUsize};

    let mut wire = Vec::new();
    for (tag, body) in [(b"ok:", b"alpha"), (b"er:", b"short")] {
        write_all_vectored_counted(&mut wire, &[tag, body, b"\n"]).unwrap();
    }

    let mut relayed = Vec::new();
    let mut relay = BoundedRelay::new(32, NonZeroUsize::new(5).unwrap());
    assert_eq!(
        relay.relay(&mut Cursor::new(&wire), &mut relayed).unwrap(),
        wire.len()
    );

    let mut reader = Cursor::new(relayed);
    assert_eq!(
        read_until_bounded(&mut reader, b'\n', 8).unwrap(),
        Some(DelimitedRecord {
            bytes: b"ok:alpha".to_vec(),
            terminated: true,
        })
    );
    assert_eq!(
        read_until_bounded(&mut reader, b'\n', 8).unwrap(),
        Some(DelimitedRecord {
            bytes: b"er:short".to_vec(),
            terminated: true,
        })
    );
    assert_eq!(read_until_bounded(&mut reader, b'\n', 8).unwrap(), None);
}

#[test]
fn sync_bounded_queue_and_shutdown_signal_account_for_every_job_on_abort() {
    use crate::{
        sync_bounded_queue::{PushError, SyncBoundedQueue},
        sync_shutdown_signal::{ShutdownMode, sync_shutdown_signal},
    };
    use std::{sync::Arc, thread};

    let queue = Arc::new(SyncBoundedQueue::new(2).unwrap());
    let (trigger, listener) = sync_shutdown_signal();

    queue.try_push(String::from("first")).unwrap();
    queue.try_push(String::from("second")).unwrap();
    let rejected = queue
        .try_push(String::from("third"))
        .unwrap_err()
        .into_item();
    assert_eq!(rejected, "third");

    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let late = {
        let q = Arc::clone(&queue);
        let l = listener.clone();
        thread::spawn(move || {
            entered_tx.send(()).unwrap();
            assert_eq!(l.wait_for_shutdown(), ShutdownMode::Abort);
            q.try_push(String::from("late")).unwrap_err().into_item()
        })
    };
    entered_rx.recv().unwrap();
    let unstarted = queue.abort().unwrap();
    trigger.abort();
    assert_eq!(unstarted, ["first", "second"]);
    assert_eq!(late.join().unwrap(), "late");
    assert!(matches!(
        queue.push(String::from("after")),
        Err(PushError::Closed(_))
    ));
}

#[test]
fn lazy_shared_semaphore_limits_concurrent_sync_queue_workers() {
    use crate::{
        sync_bounded_queue::SyncBoundedQueue, sync_once_init::SyncOnceInit,
        sync_semaphore::SyncSemaphore,
    };
    use std::{
        collections::BTreeSet,
        num::NonZeroUsize,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        thread,
    };

    let limiter = Arc::new(SyncOnceInit::new());
    let init_calls = Arc::new(AtomicUsize::new(0));
    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let queue = Arc::new(SyncBoundedQueue::new(4).unwrap());

    let workers: Vec<_> = (0..3)
        .map(|_| {
            let limiter = Arc::clone(&limiter);
            let init_calls = Arc::clone(&init_calls);
            let active = Arc::clone(&active);
            let peak = Arc::clone(&peak);
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                let mut done = Vec::new();
                while let Some(job) = queue.pop().unwrap() {
                    let sem = limiter
                        .get_or_try_init(|| {
                            init_calls.fetch_add(1, Ordering::SeqCst);
                            Ok::<_, ()>(SyncSemaphore::new(2))
                        })
                        .unwrap();
                    let _permit = sem.acquire(NonZeroUsize::MIN).unwrap();
                    let now_active = active.fetch_add(1, Ordering::SeqCst).saturating_add(1);
                    peak.fetch_max(now_active, Ordering::SeqCst);
                    thread::yield_now();
                    done.push(job);
                    active.fetch_sub(1, Ordering::SeqCst);
                }
                done
            })
        })
        .collect();

    for job in 0_u32..6 {
        queue.push(job).unwrap();
    }
    queue.close().unwrap();

    let mut completed = BTreeSet::new();
    for worker in workers {
        for job in worker.join().unwrap() {
            assert!(completed.insert(job), "job {job} ran twice");
        }
    }
    assert_eq!(init_calls.load(Ordering::SeqCst), 1);
    assert!(peak.load(Ordering::SeqCst) <= 2);
    assert_eq!(active.load(Ordering::SeqCst), 0);
    assert_eq!(completed, (0_u32..6).collect());
    assert_eq!(limiter.get().unwrap().unwrap().available(), Ok(2));
}
