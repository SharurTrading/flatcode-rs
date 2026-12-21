modules! {
    "data.fixed_width_byte_fields@0.1.0" => "fixed_width_byte_fields.rs" {
        binding: stringify!(use app_components::fixed_width_byte_fields::fixed_width_byte_fields;),
        interface: "fixed_width_byte_fields<'a>(row: &'a [u8], widths: &[usize]) -> Option<Vec<&'a [u8]>>",
        name: "Fixed width byte fields",
        purpose: "Split a fixed-width byte record into exactly declared field lengths.",
        assumption: "Field widths may be zero; sum of widths must equal row byte count.",
        example: "fixed_width_byte_fields(&row, &widths)",
        requires: &[],
        aliases: &["fixed width byte fields"],
    }
    "data.fixed_width_scalar_fields@0.1.0" => "fixed_width_scalar_fields.rs" {
        binding: stringify!(use app_components::fixed_width_scalar_fields::fixed_width_scalar_fields;),
        interface: "fixed_width_scalar_fields<'a>(row: &'a str, widths: &[usize]) -> Option<Vec<&'a str>>",
        name: "Fixed width scalar fields",
        purpose: "Split a Unicode text record into fixed counts of Unicode scalar values.",
        assumption: "Field widths count scalars rather than bytes or grapheme clusters; all fields must consume the record exactly.",
        example: "fixed_width_scalar_fields(&row, &widths)",
        requires: &[],
        aliases: &["fixed width scalar fields"],
    }
}
