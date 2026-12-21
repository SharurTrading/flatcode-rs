modules! {
    "data.token_cursor@0.1.0" => "token_cursor.rs" {
        binding: stringify!(use app_components::token_cursor::TokenCursor;),
        interface: "TokenCursor<'a,T>::new(tokens), position(), peek(), next_token()->Option<&'a T>, take(count)->Result<&'a[T],TokenEnd>, attempt(operation)",
        name: "Token cursor",
        purpose: "Navigate a borrowed token sequence and restore cursor state when a speculative fallible parse rejects.",
        assumption: "Only cursor state is transactional; parser callbacks are responsible for any separate state or external effects.",
        example: "TokenCursor::new(tokens)",
        requires: &[],
        aliases: &["token cursor"],
    }
    "data.parse_alternative@0.1.0" => "parse_alternative.rs" {
        binding: stringify!(use app_components::parse_alternative::parse_alternative;),
        interface: "parse_alternative(cursor:&mut TokenCursor<'a,T>,first,second)->Result<R,BranchError<E>>",
        name: "Parse alternative",
        purpose: "Try one parser branch and fall back only when that branch explicitly reports no match.",
        assumption: "Both branches operate on the same borrowed token cursor. A malformed recognized branch is returned as an error rather than silently invoking fallback.",
        example: "parse_alternative(&mut cursor, first, second)",
        requires: &["data.token_cursor@0.1.0"],
        aliases: &["parse alternative"],
    }
}
