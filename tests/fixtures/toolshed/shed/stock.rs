use super::fees::late_fee;
use crate::commands::Changes;
use crate::domain::Tool;

pub(crate) fn add(state: &mut Changes<'_>, tool_id: u64, deposit: u64) -> Option<()> {
    let tool = Tool {
        deposit,
        borrower: 0,
    };
    state.put_tools(tool_id, tool);
    Some(())
}

pub(crate) fn quote(state: &Changes<'_>, tool_id: u64, days: u64) -> String {
    state
        .get_tools(tool_id)
        .and_then(|tool| late_fee(&tool, days))
        .map_or_else(|| "-".to_owned(), |fee| fee.to_string())
}
