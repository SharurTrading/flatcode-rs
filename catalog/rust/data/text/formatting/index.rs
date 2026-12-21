modules! {
    "data.format_bounded@0.1.0" => "format_bounded.rs" {
        binding: stringify!(use app_components::format_bounded::format_bounded;),
        interface: "format_bounded(arguments:fmt::Arguments<'_>,max_bytes)->Result<String,BoundedFormatError>",
        name: "Format bounded",
        purpose: "Render Rust formatting arguments under an explicit UTF-8 byte limit and distinguish formatter errors from budget failures.",
        assumption: "All formatter fragments are checked before append; partial output is discarded on failure; requested upper limit is not preallocated.",
        example: "format_bounded(arguments, max_bytes)",
        requires: &[],
        aliases: &["format bounded"],
    }
    "data.joined_display@0.1.0" => "joined_display.rs" {
        binding: stringify!(use app_components::joined_display::JoinedDisplay;),
        interface: "JoinedDisplay<'a,T>::new(items:&'a[T],separator:&'a str), Display",
        name: "Joined display",
        purpose: "Format a borrowed sequence of Display values with separators directly into the caller's formatter.",
        assumption: "Separator appears only between items; underlying formatter failures propagate; no independent joined String is allocated by the adapter.",
        example: "JoinedDisplay::new(&items, &separator)",
        requires: &[],
        aliases: &["joined display"],
    }
    "data.quoted_display@0.1.0" => "quoted_display.rs" {
        binding: stringify!(use app_components::quoted_display::QuotedDisplay;),
        interface: "QuotedDisplay<'a>::new(text:&'a str)->Result<Self,QuoteDisplayError>, Display",
        name: "Quoted display",
        purpose: "Format borrowed text in a validated double-quoted notation with explicit escapes for supported control characters.",
        assumption: "Backslash, quote, newline, carriage return and tab are escaped; other ASCII controls are rejected before formatting.",
        example: "QuotedDisplay::new(&text)",
        requires: &[],
        aliases: &["quoted display"],
    }
}
