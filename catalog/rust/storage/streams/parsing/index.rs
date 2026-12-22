modules! {
    "storage.borrowed_byte_cursor@0.1.0" => "borrowed_byte_cursor.rs" {
        binding: stringify!(use app_components::borrowed_byte_cursor::BorrowedByteCursor;),
        interface: "BorrowedByteCursor<'a>::new(bytes), position(), take(count)->Result<&'a[u8],CursorError>, read_u16_le(), read_u32_le(), next_length_prefixed(max_payload)->Result<Option<&'a[u8]>,CursorError>",
        name: "Borrowed byte cursor",
        purpose: "Borrow a byte buffer through a checked cursor with atomic reads and explicit clean-end distinction.",
        assumption: "Failed fixed-width or framed reads leave position unchanged; empty frame payload is valid and distinct from end of input.",
        example: "BorrowedByteCursor::new(bytes)",
        requires: &[],
        aliases: &["borrowed byte cursor"],
    }
    "storage.varint_codec@0.1.0" => "varint_codec.rs" {
        binding: stringify!(use app_components::varint_codec::encode_u64_varint;),
        interface: "encode_u64_varint(value, out), encoded_len(value), decode_u64_varint(input) -> Result<(u64, usize), VarintError>",
        name: "Unsigned varint codec",
        purpose: "Encode and decode canonical unsigned LEB128 varints with explicit incomplete, overflow, and non-canonical errors.",
        assumption: "Decode reports bytes consumed and leaves trailing input untouched. Overlong encodings are rejected.",
        example: "Frame journal records with variable-length headers.",
        requires: &[],
        aliases: &["varint codec", "leb128", "variable length integer"],
    }
}
