modules! {
    "data.fixed_hex_value@0.1.0" => "fixed_hex_value.rs" {
        binding: stringify!(use app_components::fixed_hex_value::FixedHexValue;),
        interface: "FixedHexValue<N>::from([u8;N]), FromStr, Display, bytes(), into_bytes(), Borrow<[u8;N]>",
        name: "Fixed hex value",
        purpose: "Represent a fixed-width byte identifier with exact hexadecimal parsing and canonical lowercase display.",
        assumption: "Input must contain exactly two ASCII hexadecimal digits per byte; either letter case parses; width is a caller-selected compile-time constant.",
        example: "FixedHexValue::from(bytes)",
        requires: &[],
        aliases: &["fixed hex value"],
    }
}
