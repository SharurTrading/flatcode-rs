//! File boundaries, offsets, text encoding and record framing.
// Byte counts use widened arithmetic. Generated buffers are at most 255 elements.
#![allow(clippy::arithmetic_side_effects)]
use crate::{
    align_up_checked::align_up_checked, block_padding_length::block_padding_length,
    chunk_ranges::chunk_ranges, decode_json_pointer_token::decode_json_pointer_token,
    encode_json_pointer_token::encode_json_pointer_token, file_part_span::file_part_span,
    normalize_newlines::normalize_newlines, parse_json_pointer::parse_json_pointer,
    sliding_ranges::sliding_ranges, take_length_prefixed_record::take_length_prefixed_record,
    truncate_utf8_bytes::truncate_utf8_bytes, utf16_offset_to_byte::utf16_offset_to_byte,
};
use std::num::{NonZeroU64, NonZeroUsize};

#[test]
fn record_padding_reaches_the_first_representable_block_boundary() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64, u64)>()
        .for_each(|&(header, body, size)| {
            let size = NonZeroU64::new(size).unwrap_or(NonZeroU64::MIN);
            let block = u128::from(size.get());
            let length = u128::from(body) + u128::from(header);
            let end = u64::try_from(length.div_ceil(block) * block).ok();
            let pad = block_padding_length(body, header, size);
            assert_eq!(
                pad,
                end.and_then(|n| n.checked_sub(body)?.checked_sub(header))
            );
            assert_eq!(
                body.checked_add(header)
                    .and_then(|n| align_up_checked(n, size)),
                end
            );
        });
}

#[test]
fn parts_and_windows_match_slice_boundaries() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u8, u8)>()
        .for_each(|&(length, size)| {
            let bytes: Vec<_> = (0..length).collect();
            let size = NonZeroUsize::new(usize::from(size)).unwrap_or(NonZeroUsize::MIN);
            let chunks: Vec<_> = chunk_ranges(bytes.len(), size).collect();
            assert!(
                chunks
                    .iter()
                    .map(|r| &bytes[r.clone()])
                    .eq(bytes.chunks(size.get()))
            );
            assert!(
                sliding_ranges(bytes.len(), size)
                    .map(|r| &bytes[r])
                    .eq(bytes.windows(size.get()))
            );
            let part = NonZeroU64::try_from(size.get() as u64).expect("positive size");
            for (index, range) in chunks.iter().enumerate() {
                assert_eq!(
                    file_part_span(length.into(), part, index as u64),
                    Some(range.start as u64..range.end as u64)
                );
            }
            assert_eq!(
                file_part_span(length.into(), part, chunks.len() as u64),
                None
            );
        });
}

#[test]
fn a_length_prefix_never_consumes_the_following_record() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u8, u8, [u8; 16])>()
        .for_each(|&(length, limit, body)| {
            let length = length % 20;
            let bytes = [u32::from(length).to_le_bytes().as_slice(), &body].concat();
            for limit in [limit, length, length.saturating_sub(1)] {
                let expected = (length <= limit && usize::from(length) <= body.len())
                    .then(|| body.split_at(length.into()));
                assert_eq!(take_length_prefixed_record(&bytes, limit.into()), expected);
            }
            assert_eq!(take_length_prefixed_record(&bytes[..3], limit.into()), None);
        });
}

#[test]
fn editor_offsets_do_not_split_utf8_characters_or_surrogate_pairs() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<([char; 5], u8)>()
        .for_each(|&(characters, limit)| {
            let text: String = characters.into_iter().collect();
            let budget = usize::from(limit) % 22;
            let prefix = truncate_utf8_bytes(&text, budget);
            assert_eq!(prefix, &text[..text.floor_char_boundary(budget)]);
            let units = prefix.encode_utf16().count();
            assert_eq!(utf16_offset_to_byte(&text, units), Some(prefix.len()));
            if text[prefix.len()..].starts_with(|ch: char| ch.len_utf16() == 2) {
                assert_eq!(utf16_offset_to_byte(&text, units + 1), None);
            }
        });
}

#[test]
fn escaped_tokens_and_line_endings_survive_mixed_unicode() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[char; 3]>()
        .for_each(|&[a, b, c]| {
            let token = format!("{a}~/~1{b}\r\n{c}\r");
            let encoded = encode_json_pointer_token(&token);
            assert!(!encoded.contains('/'));
            assert_eq!(
                decode_json_pointer_token(&encoded).as_deref(),
                Some(token.as_str())
            );
            assert_eq!(
                parse_json_pointer(&format!("/{encoded}/")),
                Some(vec![token.clone(), String::new()])
            );
            assert_eq!(
                normalize_newlines(&token),
                token.replace("\r\n", "\n").replace('\r', "\n")
            );
        });
}
