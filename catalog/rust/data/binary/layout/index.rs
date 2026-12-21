modules! {
    "data.pack_bit_fields@0.1.0" => "pack_bit_fields.rs" {
        binding: stringify!(use app_components::pack_bit_fields::pack_bit_fields;),
        interface: "pack_bit_fields(fields: &[(u64, u8)]) -> Option<u64>",
        name: "Pack bit fields",
        purpose: "Pack unsigned fields into a word starting at the least significant bit.",
        assumption: "Each width must be 1 through 64, the sum at most 64, and each value must fit its declared width.",
        example: "pack_bit_fields(&fields)",
        requires: &[],
        aliases: &["pack bit fields"],
    }
    "data.unpack_bit_fields@0.1.0" => "unpack_bit_fields.rs" {
        binding: stringify!(use app_components::unpack_bit_fields::unpack_bit_fields;),
        interface: "unpack_bit_fields(word: u64, widths: &[u8]) -> Option<Vec<u64>>",
        name: "Unpack bit fields",
        purpose: "Extract consecutive low-order unsigned fields from a word and reject unexpected high bits.",
        assumption: "Widths are nonzero and total at most 64; unused high bits must be zero.",
        example: "unpack_bit_fields(word, &widths)",
        requires: &[],
        aliases: &["unpack bit fields"],
    }
    "data.bit_width_signed@0.1.0" => "bit_width_signed.rs" {
        binding: stringify!(use app_components::bit_width_signed::bit_width_signed;),
        interface: "bit_width_signed(value: i64) -> u32",
        name: "Bit width signed",
        purpose: "Determine the minimum two's-complement field width needed to encode a signed integer.",
        assumption: "Returns at least one bit, including for zero and negative one.",
        example: "bit_width_signed(value)",
        requires: &[],
        aliases: &["bit width signed"],
    }
    "data.sign_extend_field@0.1.0" => "sign_extend_field.rs" {
        binding: stringify!(use app_components::sign_extend_field::sign_extend_field;),
        interface: "sign_extend_field(word: u64, width: u32) -> Option<i64>",
        name: "Sign extend field",
        purpose: "Decode a value from an explicitly sized two's-complement field.",
        assumption: "Width is 1 through 64 and unused high bits must be zero.",
        example: "sign_extend_field(word, width)",
        requires: &[],
        aliases: &["sign extend field"],
    }
    "data.integer_to_zigzag@0.1.0" => "integer_to_zigzag.rs" {
        binding: stringify!(use app_components::integer_to_zigzag::integer_to_zigzag;),
        interface: "integer_to_zigzag(value: i64) -> u64",
        name: "Integer to zigzag",
        purpose: "Map a signed integer to alternating nonnegative encodings around zero.",
        assumption: "Uses the full i64 range and maps small magnitudes to small unsigned encodings.",
        example: "integer_to_zigzag(value)",
        requires: &[],
        aliases: &["integer to zigzag", "zigzag encode"],
    }
    "data.zigzag_to_integer@0.1.0" => "zigzag_to_integer.rs" {
        binding: stringify!(use app_components::zigzag_to_integer::zigzag_to_integer;),
        interface: "zigzag_to_integer(value: u64) -> i64",
        name: "Zigzag to integer",
        purpose: "Recover a signed integer from alternating nonnegative encodings around zero.",
        assumption: "Every u64 decodes to exactly one i64.",
        example: "zigzag_to_integer(value)",
        requires: &[],
        aliases: &["zigzag to integer", "zigzag decode"],
    }
    "data.rle_decode@0.1.0" => "rle_decode.rs" {
        binding: stringify!(use app_components::rle_decode::rle_decode;),
        interface: "rle_decode<T: Copy>(runs: &[(T, usize)], limit: usize) -> Option<Vec<T>>",
        name: "RLE decode",
        purpose: "Expand positive run counts subject to a caller-specified output element limit.",
        assumption: "Zero-length runs are invalid; allocation failure and excessive total length return None.",
        example: "rle_decode(&runs, limit)",
        requires: &[],
        aliases: &["rle decode"],
    }
    "data.decode_unsigned_deltas@0.1.0" => "decode_unsigned_deltas.rs" {
        binding: stringify!(use app_components::decode_unsigned_deltas::decode_unsigned_deltas;),
        interface: "decode_unsigned_deltas(first: u64, deltas: &[u64]) -> Option<Vec<u64>>",
        name: "Decode unsigned deltas",
        purpose: "Reconstruct cumulative unsigned values from an initial value and nonnegative deltas.",
        assumption: "All reconstructed values must fit u64; empty deltas yield only the initial value.",
        example: "decode_unsigned_deltas(first, &deltas)",
        requires: &[],
        aliases: &["decode unsigned deltas"],
    }
    "data.decode_packed_bcd@0.1.0" => "decode_packed_bcd.rs" {
        binding: stringify!(use app_components::decode_packed_bcd::decode_packed_bcd;),
        interface: "decode_packed_bcd(bytes: &[u8]) -> Option<u64>",
        name: "Decode packed BCD",
        purpose: "Decode packed binary-coded decimal with one decimal digit in each nibble.",
        assumption: "Both nibbles must be below ten; leading zeros are accepted; overflow returns None.",
        example: "decode_packed_bcd(&bytes)",
        requires: &[],
        aliases: &["decode packed bcd"],
    }
    "data.encode_packed_bcd@0.1.0" => "encode_packed_bcd.rs" {
        binding: stringify!(use app_components::encode_packed_bcd::encode_packed_bcd;),
        interface: "encode_packed_bcd(mut value: u64, bytes: usize) -> Option<Vec<u8>>",
        name: "Encode packed BCD",
        purpose: "Encode an unsigned number in fixed-width packed binary-coded decimal.",
        assumption: "Width is 1 through 10 bytes; returns None if digits do not fit.",
        example: "encode_packed_bcd(value, bytes)",
        requires: &[],
        aliases: &["encode packed bcd"],
    }
    "data.decode_boolean_bitmap@0.1.0" => "decode_boolean_bitmap.rs" {
        binding: stringify!(use app_components::decode_boolean_bitmap::decode_boolean_bitmap;),
        interface: "decode_boolean_bitmap(bytes: &[u8], bits: usize) -> Option<Vec<bool>>",
        name: "Decode boolean bitmap",
        purpose: "Expand a least-significant-bit-first bitmap while validating its exact size and padding.",
        assumption: "Byte length is the ceiling of bits over eight; unused high bits in the last byte must be zero.",
        example: "decode_boolean_bitmap(&bytes, bits)",
        requires: &[],
        aliases: &["decode boolean bitmap"],
    }
    "data.pack_boolean_bitmap@0.1.0" => "pack_boolean_bitmap.rs" {
        binding: stringify!(use app_components::pack_boolean_bitmap::pack_boolean_bitmap;),
        interface: "pack_boolean_bitmap(flags: &[bool]) -> Vec<u8>",
        name: "Pack boolean bitmap",
        purpose: "Pack boolean flags into bytes with least-significant-bit-first order and zero padding.",
        assumption: "Final byte is padded with zero high bits; empty input produces empty bytes.",
        example: "pack_boolean_bitmap(&flags)",
        requires: &[],
        aliases: &["pack boolean bitmap"],
    }
    "data.interleaved_channel@0.1.0" => "interleaved_channel.rs" {
        binding: stringify!(use app_components::interleaved_channel::interleaved_channel;),
        interface: "interleaved_channel<T>(samples: &[T], channels: std::num::NonZeroUsize, channel: usize) -> Option<impl Iterator<Item = &T>>",
        name: "Interleaved channel",
        purpose: "Read one channel from a frame-interleaved sequence without copying samples.",
        assumption: "Every frame must be complete and channel must be in range.",
        example: "interleaved_channel(&samples, channels, channel)",
        requires: &[],
        aliases: &["interleaved channel"],
    }
    "data.interleave_equal_channels@0.1.0" => "interleave_equal_channels.rs" {
        binding: stringify!(use app_components::interleave_equal_channels::interleave_equal_channels;),
        interface: "interleave_equal_channels<T: Copy>(channels: &[&[T]]) -> Option<Vec<T>>",
        name: "Interleave equal channels",
        purpose: "Interleave channels of identical length in frame-major order.",
        assumption: "All channels must have matching lengths; no channels produces an empty output.",
        example: "interleave_equal_channels(&channels)",
        requires: &[],
        aliases: &["interleave equal channels"],
    }
}
