use crate::commands::Changes;

pub(crate) fn pay_in(state: &mut Changes<'_>, member_id: u64, amount: u64) -> Option<()> {
    let mut member = state.get_members(member_id).unwrap_or_default();
    member.balance = member.balance.checked_add(amount)?;
    member.balance.checked_add(member.held)?;
    state.put_members(member_id, member);
    Some(())
}
