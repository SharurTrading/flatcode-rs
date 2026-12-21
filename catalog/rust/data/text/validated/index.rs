modules! {
    "data.validated_ascii_slug@0.1.0" => "validated_ascii_slug.rs" {
        binding: stringify!(use app_components::validated_ascii_slug::AsciiSlug;),
        interface: "AsciiSlug::try_from(String), FromStr, Display, as_str(), into_string(), Borrow<str>",
        name: "Validated ASCII slug",
        purpose: "Validate an owned ASCII slug for stable lowercase identifier use without silent normalization.",
        assumption: "Slug contains lowercase ASCII letters, decimal digits and isolated interior hyphens; empty, leading, trailing and repeated hyphens are rejected.",
        example: "AsciiSlug::try_from(slug)",
        requires: &[],
        aliases: &["validated ascii slug"],
    }
    "data.checked_text_replace@0.1.0" => "checked_text_replace.rs" {
        binding: stringify!(use app_components::checked_text_replace::checked_text_replace;),
        interface: "checked_text_replace(text:&mut String,span:Range<usize>,replacement:&str,max_bytes:usize)->Result<(),TextReplaceError>",
        name: "Checked text replace",
        purpose: "Replace one validated UTF-8 byte span atomically after checking resulting size and allocation.",
        assumption: "Span is half-open, must lie on complete UTF-8 boundaries, and refers to the current text; resulting bytes must fit caller budget.",
        example: "checked_text_replace(&mut text, span, &replacement, max_bytes)",
        requires: &[],
        aliases: &["checked text replace"],
    }
    "data.borrowed_text_span@0.1.0" => "borrowed_text_span.rs" {
        binding: stringify!(use app_components::borrowed_text_span::BorrowedTextSpan;),
        interface: "BorrowedTextSpan<'a>::new(source:&'a str,span:Range<usize>)->Result<Self,SpanError>, text(), range(), subspan(relative:Range<usize>)->Result<Self,SpanError>",
        name: "Borrowed text span",
        purpose: "Retain checked source byte coordinates and a borrowed view of complete UTF-8 text.",
        assumption: "Every span lies within its source and begins and ends at scalar boundaries; relative subspans must remain inside the parent span.",
        example: "BorrowedTextSpan::new(&source, span)",
        requires: &[],
        aliases: &["borrowed text span"],
    }
    "data.utf8_line_index@0.1.0" => "utf8_line_index.rs" {
        binding: stringify!(use app_components::utf8_line_index::Utf8LineIndex;),
        interface: "Utf8LineIndex<'a>::new(text,max_lines)->Result<Self,LineIndexError>, line_count(), byte_to_line_column(offset)->Result<(usize,usize),CoordinateError>, line_column_to_byte(line,column)->Result<usize,CoordinateError>",
        name: "UTF-8 line index",
        purpose: "Index LF-separated source lines once and convert between UTF-8 byte positions and Unicode scalar columns.",
        assumption: "LF marks line boundaries; CR remains a scalar; a terminal LF creates a trailing empty line; line and column coordinates are zero-based.",
        example: "Utf8LineIndex::new(text, max_lines)",
        requires: &[],
        aliases: &["utf8 line index", "source line index"],
    }
    "data.bounded_text_builder@0.1.0" => "bounded_text_builder.rs" {
        binding: stringify!(use app_components::bounded_text_builder::BoundedTextBuilder;),
        interface: "BoundedTextBuilder::new(max_bytes), append(&str)->Result<(),TextAppendError>, append_line(&str)->Result<(),TextAppendError>, append_format(fmt::Arguments)->Result<(),FormatAppendError>, as_str(), into_string()",
        name: "Bounded text builder",
        purpose: "Construct UTF-8 text under a fixed byte budget with atomic fragment and line append operations.",
        assumption: "Every append must fit the remaining budget and reserve sufficient storage before mutation.",
        example: "BoundedTextBuilder::new(max_bytes)",
        requires: &["data.format_bounded@0.1.0"],
        aliases: &["bounded text builder", "bounded string builder"],
    }
    "data.ascii_folded_key@0.1.0" => "ascii_folded_key.rs" {
        binding: stringify!(use app_components::ascii_folded_key::AsciiFoldedKey;),
        interface: "AsciiFoldedKey::try_from(String), as_str(), into_string(), Display, Borrow<str>",
        name: "ASCII folded key",
        purpose: "Canonicalize ASCII case for an owned key while rejecting non-ASCII inputs with their original value.",
        assumption: "Only ASCII case is folded; canonical text is lowercase and equality, ordering and hashing match the canonical string.",
        example: "AsciiFoldedKey::try_from(name)",
        requires: &[],
        aliases: &["ascii folded key"],
    }
    "data.apply_text_edit_batch@0.1.0" => "apply_text_edit_batch.rs" {
        binding: stringify!(use app_components::apply_text_edit_batch::apply_text_edit_batch;),
        interface: "apply_text_edit_batch(text:&mut String,edits:&[TextEdit<'_>],max_bytes)->Result<String,TextEditFailure>",
        name: "Apply text edit batch",
        purpose: "Apply a validated batch of UTF-8 replacements using original byte coordinates and return the previous text for undo.",
        assumption: "Edit spans must be ordered, nonoverlapping and on UTF-8 boundaries. Equal-position insertions preserve supplied order.",
        example: "apply_text_edit_batch(&mut text, &edits, max_bytes)",
        requires: &[],
        aliases: &["apply text edit batch"],
    }
    "data.bounded_nonblank_text@0.1.0" => "bounded_nonblank_text.rs" {
        binding: stringify!(use app_components::bounded_nonblank_text::BoundedNonblankText;),
        interface: "BoundedNonblankText::new(value:String,max_bytes)->Result<Self,NonblankError>, as_str(), trimmed(), replace(candidate)->Result<String,NonblankError>, into_string()",
        name: "Bounded nonblank text",
        purpose: "Own text that remains nonblank and within a fixed encoded-byte limit across replacement.",
        assumption: "Original leading and trailing whitespace is preserved; trimmed access is a borrowed view. Invalid replacements return their original string.",
        example: "BoundedNonblankText::new(value, max_bytes)",
        requires: &[],
        aliases: &["bounded nonblank text"],
    }
}
