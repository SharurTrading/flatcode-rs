modules! {
    "data.basis_points@0.1.0" => "basis_points.rs" {
        binding: stringify!(use app_components::basis_points::BasisPoints;),
        interface: "BasisPoints::try_from(u16), get(), complement(), apply_floor(amount:u64), apply_ceil(amount:u64)",
        name: "Basis points",
        purpose: "Represent a validated percentage in basis points and apply it exactly to unsigned quantities.",
        assumption: "Basis points are integers from zero through 10000 inclusive; floor and ceiling conversions explicitly choose fractional rounding.",
        example: "BasisPoints::try_from(rate)",
        requires: &[],
        aliases: &["basis points"],
    }
    "data.byte_quantity@0.1.0" => "byte_quantity.rs" {
        binding: stringify!(use app_components::byte_quantity::ByteQuantity;),
        interface: "ByteQuantity::from_bytes(bytes:u64), FromStr, Display, bytes(), checked_add(other), checked_mul(count)",
        name: "Byte quantity",
        purpose: "Represent an exact byte quantity with explicit decimal and binary parsing units.",
        assumption: "Quantities are unsigned integer bytes; parsing requires a recognized suffix, rejects fractional amounts and distinguishes syntax from size overflow.",
        example: "ByteQuantity::from_bytes(bytes)",
        requires: &[],
        aliases: &["byte quantity"],
    }
}
