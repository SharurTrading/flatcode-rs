modules! {
    "data.checked_postfix_expression@0.1.0" => "checked_postfix_expression.rs" {
        binding: stringify!(use app_components::checked_postfix_expression::checked_postfix_expression;),
        interface: "checked_postfix_expression(program:&[Instruction<'_>],max_stack,resolve:impl FnMut(&str)->Option<i64>)->Result<i64,EvalError>",
        name: "Checked postfix expression",
        purpose: "Interpret a bounded stack-based program of typed integer expression instructions.",
        assumption: "Programs are supplied as instructions, not arbitrary executable text; variable resolution and positive stack bound belong to the caller.",
        example: "checked_postfix_expression(&program, max_stack, resolve)",
        requires: &[],
        aliases: &["checked postfix expression"],
    }
    "data.bounded_boolean_rule@0.1.0" => "bounded_boolean_rule.rs" {
        binding: stringify!(use app_components::bounded_boolean_rule::bounded_boolean_rule;),
        interface: "bounded_boolean_rule<K,E>(rule:&BooleanRule<K>,max_nodes,resolve:FnMut(&K)->Result<bool,E>)->Result<bool,RuleError<E>>",
        name: "Bounded boolean rule",
        purpose: "Evaluate a closed boolean rule tree with short-circuit semantics and a bounded iterative traversal.",
        assumption: "Predicate meaning remains caller-owned; only visited expression nodes consume budget; errors from visited predicates propagate.",
        example: "bounded_boolean_rule(&rule, max_nodes, resolve)",
        requires: &[],
        aliases: &["bounded boolean rule"],
    }
}
