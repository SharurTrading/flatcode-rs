//! Evaluate a closed boolean rule tree with short-circuit semantics and a bounded iterative traversal.

/// Closed boolean rule vocabulary.
pub enum BooleanRule<K> {
    /// Literal boolean result.
    Constant(bool),
    /// Caller-resolved predicate identity.
    Predicate(K),
    /// Negate one child expression.
    Not(Box<BooleanRule<K>>),
    /// Every child must be true; empty conjunction is true.
    All(Vec<BooleanRule<K>>),
    /// At least one child must be true; empty disjunction is false.
    Any(Vec<BooleanRule<K>>),
}

/// Rule evaluation failure.
#[derive(Debug, PartialEq, Eq)]
pub enum RuleError<E> {
    /// Visited-node limit exceeded before evaluating another expression.
    Budget,
    /// Iterative traversal stack could not grow.
    Capacity,
    /// Caller predicate resolution failed.
    Predicate(E),
}

enum Frame<'a, K> {
    Not,
    All(std::slice::Iter<'a, BooleanRule<K>>),
    Any(std::slice::Iter<'a, BooleanRule<K>>),
}

/// Evaluate a rule with bounded, nonrecursive traversal.
///
/// # Errors
/// Reports visited-node budget, traversal storage or caller predicate failures.
pub fn bounded_boolean_rule<K, E>(
    rule: &BooleanRule<K>,
    max_nodes: usize,
    mut resolve: impl FnMut(&K) -> Result<bool, E>,
) -> Result<bool, RuleError<E>> {
    let mut remaining = max_nodes;
    let mut stack = Vec::new();
    let mut pending = Some(rule);
    let mut value = false;
    loop {
        if let Some(rule) = pending.take() {
            remaining = remaining.checked_sub(1).ok_or(RuleError::Budget)?;
            match rule {
                BooleanRule::Constant(constant) => value = *constant,
                BooleanRule::Predicate(key) => {
                    value = resolve(key).map_err(RuleError::Predicate)?;
                }
                BooleanRule::Not(child) => {
                    stack.try_reserve(1).map_err(|_| RuleError::Capacity)?;
                    stack.push(Frame::Not);
                    pending = Some(child);
                    continue;
                }
                BooleanRule::All(children) => {
                    let mut children = children.iter();
                    if let Some(first) = children.next() {
                        stack.try_reserve(1).map_err(|_| RuleError::Capacity)?;
                        stack.push(Frame::All(children));
                        pending = Some(first);
                        continue;
                    }
                    value = true;
                }
                BooleanRule::Any(children) => {
                    let mut children = children.iter();
                    if let Some(first) = children.next() {
                        stack.try_reserve(1).map_err(|_| RuleError::Capacity)?;
                        stack.push(Frame::Any(children));
                        pending = Some(first);
                        continue;
                    }
                    value = false;
                }
            }
        }
        match stack.pop() {
            None => return Ok(value),
            Some(Frame::Not) => value = !value,
            Some(Frame::All(mut children)) => {
                if value && let Some(next) = children.next() {
                    stack.push(Frame::All(children));
                    pending = Some(next);
                }
            }
            Some(Frame::Any(mut children)) => {
                if !value && let Some(next) = children.next() {
                    stack.push(Frame::Any(children));
                    pending = Some(next);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_circuits_unneeded_predicates() {
        use BooleanRule::*;
        let rule = All(vec![
            Any(vec![Constant(true), Predicate("unused")]),
            Constant(false),
            Predicate("also unused"),
        ]);
        assert_eq!(
            bounded_boolean_rule(&rule, 4, |_| panic!("short circuited")),
            Ok::<_, RuleError<()>>(false)
        );
    }

    #[test]
    fn evaluates_negation_and_empty_groups() {
        use BooleanRule::*;
        let rule = All(vec![All(vec![]), Not(Box::new(Any(vec![]))), Predicate(7)]);
        assert_eq!(
            bounded_boolean_rule(&rule, 5, |value| Ok::<_, ()>(*value == 7)),
            Ok(true)
        );
    }

    #[test]
    fn distinguishes_resource_budget_from_predicate_error() {
        use BooleanRule::*;
        let rule = Not(Box::new(Predicate(1)));
        assert_eq!(
            bounded_boolean_rule(&rule, 1, |_| panic!("budget exhausted")),
            Err::<bool, RuleError<()>>(RuleError::Budget)
        );
        assert_eq!(
            bounded_boolean_rule(&rule, 2, |_| Err::<bool, _>("unknown")),
            Err(RuleError::Predicate("unknown"))
        );
    }
}
