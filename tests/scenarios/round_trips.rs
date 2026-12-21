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
