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
}
