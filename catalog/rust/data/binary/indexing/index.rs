modules! {
    "data.gray_counter_encode@0.1.0" => "gray_counter_encode.rs" {
        binding: stringify!(use app_components::gray_counter_encode::gray_counter_encode;),
        interface: "gray_counter_encode(value: u64) -> u64",
        name: "Gray counter encode",
        purpose: "Convert a binary counter value to reflected Gray code.",
        assumption: "Every input fits its corresponding Gray code; neighboring nonwrapping counter values differ in one bit.",
        example: "gray_counter_encode(value)",
        requires: &[],
        aliases: &["gray counter encode"],
    }
    "data.gray_counter_decode@0.1.0" => "gray_counter_decode.rs" {
        binding: stringify!(use app_components::gray_counter_decode::gray_counter_decode;),
        interface: "gray_counter_decode(gray: u64) -> u64",
        name: "Gray counter decode",
        purpose: "Recover the original value of a reflected binary Gray counter.",
        assumption: "Every u64 Gray word maps bijectively to a binary counter value.",
        example: "gray_counter_decode(gray)",
        requires: &[],
        aliases: &["gray counter decode"],
    }
    "data.morton_encode_2d@0.1.0" => "morton_encode_2d.rs" {
        binding: stringify!(use app_components::morton_encode_2d::morton_encode_2d;),
        interface: "morton_encode_2d(x: u32, y: u32) -> u64",
        name: "Morton encode 2D",
        purpose: "Interleave unsigned coordinates into a 64-bit Morton code.",
        assumption: "Least-significant x bits occupy even positions and y bits occupy odd positions.",
        example: "morton_encode_2d(x, y)",
        requires: &[],
        aliases: &["morton encode 2d", "z order curve"],
    }
    "data.morton_decode_2d@0.1.0" => "morton_decode_2d.rs" {
        binding: stringify!(use app_components::morton_decode_2d::morton_decode_2d;),
        interface: "morton_decode_2d(code: u64) -> (u32,u32)",
        name: "Morton decode 2D",
        purpose: "Recover unsigned coordinates from interleaved Morton bits.",
        assumption: "Even bit positions correspond to x, odd positions to y.",
        example: "morton_decode_2d(code)",
        requires: &[],
        aliases: &["morton decode 2d"],
    }
    "data.rank_bits_prefix@0.1.0" => "rank_bits_prefix.rs" {
        binding: stringify!(use app_components::rank_bits_prefix::rank_bits_prefix;),
        interface: "rank_bits_prefix(words: &[u64], end: usize) -> Option<usize>",
        name: "Rank bits prefix",
        purpose: "Count set bits before an exclusive bit position in a packed least-significant-bit-first word sequence.",
        assumption: "End must be within available bits; padding is included if caller declares it in end.",
        example: "rank_bits_prefix(&words, end)",
        requires: &[],
        aliases: &["rank bits prefix"],
    }
    "data.select_nth_set_bit@0.1.0" => "select_nth_set_bit.rs" {
        binding: stringify!(use app_components::select_nth_set_bit::select_nth_set_bit;),
        interface: "select_nth_set_bit(words: &[u64], mut rank: usize) -> Option<usize>",
        name: "Select nth set bit",
        purpose: "Locate the zero-based bit position of the requested zero-based set-bit rank.",
        assumption: "Bits are ordered from low to high within each word, then in word input order.",
        example: "select_nth_set_bit(&words, rank)",
        requires: &[],
        aliases: &["select nth set bit"],
    }
}
