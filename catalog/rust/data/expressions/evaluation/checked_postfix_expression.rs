//! Interpret a bounded stack-based program of typed integer expression instructions.

/// One typed postfix instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction<'a> {
    /// Push a literal integer.
    Literal(i64),
    /// Resolve a named variable through the caller.
    Variable(&'a str),
    /// Add the top two operands.
    Add,
    /// Subtract the right operand from the left.
    Subtract,
    /// Multiply the top two operands.
    Multiply,
    /// Divide the left operand by the right, truncating toward zero.
    Divide,
    /// Negate the top operand.
    Negate,
}

/// Expression evaluation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalError {
    /// Stack size would exceed the configured bound.
    StackLimit(usize),
    /// Stack allocation failed.
    Capacity(usize),
    /// Operator lacks required operands.
    Underflow(usize),
    /// Variable could not be resolved.
    UnknownVariable(usize),
    /// Arithmetic result cannot fit i64.
    Overflow(usize),
    /// Division by zero.
    DivisionByZero(usize),
    /// Program did not leave exactly one result.
    InvalidResultCount(usize),
}

fn reserve_operand(stack: &mut Vec<i64>, max_stack: usize, index: usize) -> Result<(), EvalError> {
    if stack.len() >= max_stack {
        return Err(EvalError::StackLimit(index));
    }
    stack.try_reserve(1).map_err(|_| EvalError::Capacity(index))
}

fn combine(
    stack: &mut Vec<i64>,
    index: usize,
    operation: impl FnOnce(i64, i64) -> Result<i64, EvalError>,
) -> Result<(), EvalError> {
    let right = stack.pop().ok_or(EvalError::Underflow(index))?;
    let left = stack.last_mut().ok_or(EvalError::Underflow(index))?;
    *left = operation(*left, right)?;
    Ok(())
}

/// Evaluate a typed postfix expression.
///
/// # Errors
/// Reports malformed programs, unknown variables, stack limits, allocation and arithmetic errors.
pub fn checked_postfix_expression(
    program: &[Instruction<'_>],
    max_stack: usize,
    mut resolve: impl FnMut(&str) -> Option<i64>,
) -> Result<i64, EvalError> {
    let mut stack = Vec::<i64>::new();
    for (index, &instruction) in program.iter().enumerate() {
        match instruction {
            Instruction::Literal(value) => {
                reserve_operand(&mut stack, max_stack, index)?;
                stack.push(value);
            }
            Instruction::Variable(name) => {
                reserve_operand(&mut stack, max_stack, index)?;
                stack.push(resolve(name).ok_or(EvalError::UnknownVariable(index))?);
            }
            Instruction::Negate => {
                let value = stack.last_mut().ok_or(EvalError::Underflow(index))?;
                *value = value.checked_neg().ok_or(EvalError::Overflow(index))?;
            }
            Instruction::Add => combine(&mut stack, index, |left, right| {
                left.checked_add(right).ok_or(EvalError::Overflow(index))
            })?,
            Instruction::Subtract => combine(&mut stack, index, |left, right| {
                left.checked_sub(right).ok_or(EvalError::Overflow(index))
            })?,
            Instruction::Multiply => combine(&mut stack, index, |left, right| {
                left.checked_mul(right).ok_or(EvalError::Overflow(index))
            })?,
            Instruction::Divide => combine(&mut stack, index, |left, right| {
                if right == 0 {
                    return Err(EvalError::DivisionByZero(index));
                }
                left.checked_div(right).ok_or(EvalError::Overflow(index))
            })?,
        }
    }
    if stack.len() != 1 {
        return Err(EvalError::InvalidResultCount(stack.len()));
    }
    stack.pop().ok_or(EvalError::InvalidResultCount(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_named_variables_and_preserves_operand_order() {
        use Instruction::*;
        assert_eq!(
            checked_postfix_expression(
                &[Variable("a"), Literal(3), Subtract, Literal(2), Multiply],
                2,
                |name| (name == "a").then_some(10)
            ),
            Ok(14)
        );
    }

    #[test]
    fn distinguishes_unknown_variable_underflow_and_extra_values() {
        use Instruction::*;
        assert_eq!(
            checked_postfix_expression(&[Variable("missing")], 1, |_| None),
            Err(EvalError::UnknownVariable(0))
        );
        assert_eq!(
            checked_postfix_expression(&[Literal(1), Add], 2, |_| None),
            Err(EvalError::Underflow(1))
        );
        assert_eq!(
            checked_postfix_expression(&[Literal(1), Literal(2)], 2, |_| None),
            Err(EvalError::InvalidResultCount(2))
        );
    }

    #[test]
    fn rejects_stack_limit_before_variable_resolution_and_arithmetic_failure() {
        use Instruction::*;
        assert_eq!(
            checked_postfix_expression(&[Variable("x")], 0, |_| panic!("stack full")),
            Err(EvalError::StackLimit(0))
        );
        assert_eq!(
            checked_postfix_expression(&[Literal(1), Literal(0), Divide], 2, |_| None),
            Err(EvalError::DivisionByZero(2))
        );
        assert_eq!(
            checked_postfix_expression(&[Literal(i64::MAX), Literal(1), Add], 2, |_| None),
            Err(EvalError::Overflow(2))
        );
    }
}
