modules! {
    "data.inline_stack@0.1.0" => "inline_stack.rs" {
        binding: stringify!(use app_components::inline_stack::InlineStack;),
        interface: "InlineStack<T,const N:usize>::default(), try_push(value)->Result<(),T>, pop(), last(), iter(), len(), is_empty()",
        name: "Inline stack",
        purpose: "Maintain a fixed-capacity owned LIFO stack inside an array without heap allocation or unsafe initialization.",
        assumption: "Capacity is determined by the const parameter; full insertion returns the original item; zero capacity is valid.",
        example: "InlineStack::<u8, 8>::default()",
        requires: &[],
        aliases: &["inline stack"],
    }
}
