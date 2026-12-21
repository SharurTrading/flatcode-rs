modules! {
    "data.quoted_text_value@0.1.0" => "quoted_text_value.rs" {
        binding: stringify!(use app_components::quoted_text_value::quoted_text_value;),
        interface: "quoted_text_value(input:&str)->Result<Cow<'_,str>,QuotedError>",
        name: "Quoted text value",
        purpose: "Parse a complete double-quoted text value while borrowing ordinary unescaped content and owning only decoded content.",
        assumption: "Supported escapes are backslash, double quote, n, r and t; raw quotes and ASCII controls inside the quoted value are rejected.",
        example: "quoted_text_value(&input)",
        requires: &[],
        aliases: &["quoted text value"],
    }
    "data.spanned_words@0.1.0" => "spanned_words.rs" {
        binding: stringify!(use app_components::spanned_words::SpannedWords;),
        interface: "SpannedWords<'a>::new(text:&'a str), Iterator<Item=SpannedWord<'a>>",
        name: "Spanned words",
        purpose: "Iterate borrowed Unicode whitespace-delimited words with their original UTF-8 byte spans.",
        assumption: "Uses Unicode whitespace classification; separators are omitted and words are never empty.",
        example: "SpannedWords::new(&text)",
        requires: &[],
        aliases: &["spanned words"],
    }
    "data.line_records@0.1.0" => "line_records.rs" {
        binding: stringify!(use app_components::line_records::LineRecords;),
        interface: "LineRecords<'a>::new(source), Iterator<Item=LineRecord<'a>>",
        name: "Line records",
        purpose: "Iterate borrowed logical source lines while retaining original byte spans and explicit line-ending kind.",
        assumption: "LF and CRLF are recognized; lone CR remains content; a terminal newline yields one trailing empty line.",
        example: "LineRecords::new(source)",
        requires: &[],
        aliases: &["line records"],
    }
}
