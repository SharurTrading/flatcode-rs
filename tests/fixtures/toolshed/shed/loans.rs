use super::fees::late_fee;
use crate::commands::Changes;

pub(crate) fn lend(state: &mut Changes<'_>, member_id: u64, tool_id: u64) -> Option<()> {
    let mut member = state.get_members(member_id)?;
    let mut tool = state.get_tools(tool_id)?;
    if member_id == 0 || tool.borrower != 0 {
        return None;
    }
    member.balance = member.balance.checked_sub(tool.deposit)?;
    member.held = member.held.checked_add(tool.deposit)?;
    tool.borrower = member_id;
    state.put_members(member_id, member);
    state.put_tools(tool_id, tool);
    Some(())
}

pub(crate) fn take_back(state: &mut Changes<'_>, tool_id: u64, days: u64) -> Option<()> {
    let mut tool = state.get_tools(tool_id)?;
    if tool.borrower == 0 {
        return None;
    }
    let mut member = state.get_members(tool.borrower)?;
    let refund = tool.deposit.checked_sub(late_fee(&tool, days)?)?;
    member.held = member.held.checked_sub(tool.deposit)?;
    member.balance = member.balance.checked_add(refund)?;
    state.put_members(tool.borrower, member);
    tool.borrower = 0;
    state.put_tools(tool_id, tool);
    Some(())
}
