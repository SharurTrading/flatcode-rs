modules! {
    "storage.read_exact_or_end@0.1.0" => "read_exact_or_end.rs" {
        binding: stringify!(use app_components::read_exact_or_end::read_exact_or_end;),
        interface: "read_exact_or_end(reader:&mut impl Read,buffer:&mut[u8])->Result<ReadStatus,ReadFailure>",
        name: "Read exact or end",
        purpose: "Read exactly one fixed-width buffer while distinguishing clean end-of-input from a truncated record.",
        assumption: "Interrupted reads are retried; partial reads remain in the destination; an empty requested buffer completes without touching input.",
        example: "read_exact_or_end(&mut reader, &mut buffer)",
        requires: &[],
        aliases: &["read exact or end"],
    }
    "storage.bounded_read_to_end@0.1.0" => "bounded_read_to_end.rs" {
        binding: stringify!(use app_components::bounded_read_to_end::bounded_read_to_end;),
        interface: "bounded_read_to_end(reader:&mut impl Read,limit:usize)->Result<Vec<u8>,BoundedReadFailure>",
        name: "Bounded read to end",
        purpose: "Read bounded bytes to clean EOF without allocating proportional to the declared maximum.",
        assumption: "At the exact limit one extra byte is probed to distinguish clean EOF from excess input; errors retain all accepted bytes and any probed excess byte.",
        example: "bounded_read_to_end(&mut reader, limit)",
        requires: &[],
        aliases: &["bounded read to end", "limited reader"],
    }
    "storage.bounded_utf8_read@0.1.0" => "bounded_utf8_read.rs" {
        binding: stringify!(use app_components::bounded_utf8_read::bounded_utf8_read;),
        interface: "bounded_utf8_read(reader:&mut impl Read,limit:usize)->Result<String,TextReadError>",
        name: "Bounded UTF-8 read",
        purpose: "Read complete bounded UTF-8 text with distinct storage and decoding failures.",
        assumption: "Byte limit applies to encoded input; invalid UTF-8 returns the original byte buffer through the decoding error.",
        example: "bounded_utf8_read(&mut reader, limit)",
        requires: &["storage.bounded_read_to_end@0.1.0"],
        aliases: &["bounded utf8 read"],
    }
    "storage.read_length_prefixed_frame@0.1.0" => "read_length_prefixed_frame.rs" {
        binding: stringify!(use app_components::read_length_prefixed_frame::read_length_prefixed_frame;),
        interface: "read_length_prefixed_frame(reader:&mut impl Read,max_payload:usize)->Result<Option<Vec<u8>>,FrameReadError>",
        name: "Read length prefixed frame",
        purpose: "Read one little-endian u32 length-prefixed frame with bounded allocation and explicit partial-frame failures.",
        assumption: "Only an empty header read is clean end-of-input. A declared empty payload is a valid frame. Caller controls maximum payload length.",
        example: "read_length_prefixed_frame(&mut reader, max_payload)",
        requires: &["storage.read_exact_or_end@0.1.0"],
        aliases: &["read length prefixed frame"],
    }
    "storage.read_until_bounded@0.1.0" => "read_until_bounded.rs" {
        binding: stringify!(use app_components::read_until_bounded::read_until_bounded;),
        interface: "read_until_bounded(reader:&mut impl BufRead,delimiter:u8,limit:usize)->Result<Option<DelimitedRecord>,ReadUntilError>",
        name: "Read until bounded",
        purpose: "Read one delimited record from a buffered reader under a strict payload byte limit without silent truncation.",
        assumption: "Delimiter is excluded from limit and payload; clean EOF before any byte returns Ok(None); Interrupted is retried; errors retain the accepted prefix and Limit leaves excess bytes unread.",
        example: "read_until_bounded(&mut reader, b'\\n', max_bytes)",
        requires: &[],
        aliases: &[
            "bounded read line",
            "read until limit",
            "bounded delimiter read",
            "safe read_until",
        ],
    }
    "storage.counting_reader@0.1.0" => "counting_reader.rs" {
        binding: stringify!(use app_components::counting_reader::CountingReader;),
        interface: "CountingReader::new(inner), bytes_read(), get_ref(), into_inner()",
        name: "Counting reader",
        purpose: "Count bytes successfully read through a Read adapter.",
        assumption: "Only Ok byte counts accumulate; read errors propagate uncounted. Wrap before BufReader to count source bytes.",
        example: "Report how many bytes an import actually consumed.",
        requires: &[],
        aliases: &["counting reader", "byte counting reader", "read byte counter"],
    }
    "storage.peek_reader@0.1.0" => "peek_reader.rs" {
        binding: stringify!(use app_components::peek_reader::PeekReader;),
        interface: "PeekReader::new(inner), peek_byte() -> io::Result<Option<u8>>, into_inner() -> (Option<u8>, R)",
        name: "One-byte peek reader",
        purpose: "Peek at the next byte without consuming it, and never lose the peeked byte.",
        assumption: "The cached byte drains before inner bytes. into_inner returns the peeked byte beside the reader.",
        example: "Branch on a leading brace before choosing a parser.",
        requires: &[],
        aliases: &["peek reader", "peekable reader", "one byte lookahead", "pushback reader"],
    }
    "storage.replay_reader@0.1.0" => "replay_reader.rs" {
        binding: stringify!(use app_components::replay_reader::ReplayReader;),
        interface: "ReplayReader::new(inner, record_capacity_bytes), restart() -> bool, recorded_len(), can_replay(), into_parts()",
        name: "Replayable prefix reader",
        purpose: "Record a bounded prefix of a stream so it can be read again before continuing.",
        assumption: "Reading past the record capacity forfeits replay. During replay the inner reader is untouched.",
        example: "Sniff a header, restart, then parse the same bytes fully.",
        requires: &[],
        aliases: &["replay reader", "rewindable reader", "recording reader"],
    }
    "storage.frame_iterator@0.1.0" => "frame_iterator.rs" {
        binding: stringify!(use app_components::frame_iterator::LengthPrefixedFrames;),
        interface: "LengthPrefixedFrames::new(reader, max_payload), Iterator<Item = Result<Vec<u8>, FrameReadError>>, into_inner()",
        name: "Length-prefixed frame iterator",
        purpose: "Iterate length-prefixed frames until a clean end or the first error, yielded exactly once.",
        assumption: "After an error the stream cannot resynchronize, so iteration stays finished.",
        example: "Read every record from a framed file with collect.",
        requires: &["storage.read_length_prefixed_frame@0.1.0"],
        aliases: &["frame iterator", "framed reader iterator", "length prefixed stream"],
    }
}
