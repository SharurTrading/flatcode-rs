//! Expand omitted cells within explicit groups.

/// A row without a valid group value.
#[derive(Debug, PartialEq, Eq)]
pub struct FillError {
    /// Position of the row.
    pub row: usize,
}
/// Carries the most recent present value within a group.
///
/// # Errors
/// A new group without a value, or an initial row without a group start, is rejected.
pub fn fill_merged_cells<T>(rows: &[(bool, Option<T>)]) -> Result<Vec<&T>, FillError> {
    let mut current = None;
    let mut output = Vec::new();
    for (row, (starts, value)) in rows.iter().enumerate() {
        if *starts {
            current = None;
        } else if row == 0 {
            return Err(FillError { row });
        }
        if let Some(value) = value {
            current = Some(value);
        }
        output.push(current.ok_or(FillError { row })?);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_within_group_and_updates_present_values() {
        assert_eq!(
            fill_merged_cells(&[
                (true, Some("a")),
                (false, None),
                (false, Some("b")),
                (false, None),
                (true, Some("c"))
            ]),
            Ok(vec![&"a", &"a", &"b", &"b", &"c"])
        );
    }

    #[test]
    fn does_not_leak_value_across_group_boundary() {
        assert_eq!(
            fill_merged_cells(&[(true, Some(1)), (true, None)]),
            Err(FillError { row: 1 })
        );
    }

    #[test]
    fn rejects_missing_initial_group_and_accepts_empty_input() {
        assert_eq!(
            fill_merged_cells(&[(false, Some(1))]),
            Err(FillError { row: 0 })
        );
        assert_eq!(fill_merged_cells(&[] as &[(bool, Option<u8>)]), Ok(vec![]));
    }
}
