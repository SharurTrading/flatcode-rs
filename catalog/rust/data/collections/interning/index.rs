modules! {
    "data.bounded_string_interner@0.1.0" => "bounded_string_interner.rs" {
        binding: stringify!(use app_components::bounded_string_interner::BoundedStringInterner;),
        interface: "BoundedStringInterner::new(max_symbols,max_bytes), intern(value:String)->Result<Symbol,InternError>, resolve(Symbol), lookup(&str), len(), bytes()",
        name: "Bounded string interner",
        purpose: "Intern owned strings into stable compact symbol identities with explicit retained-symbol and UTF-8 byte budgets.",
        assumption: "Symbol handles belong to their originating interner and remain valid for its lifetime; repeated equal strings reuse a symbol and do not consume additional logical budget.",
        example: "BoundedStringInterner::new(max_symbols, max_bytes)",
        requires: &[],
        aliases: &["bounded string interner"],
    }
}
