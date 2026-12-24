use crate::domain::Tool;

const FREE_DAYS: u64 = 7;
const LATE_FEE_PER_DAY: u64 = 2;

pub(super) fn late_fee(tool: &Tool, days: u64) -> Option<u64> {
    let fee = days
        .saturating_sub(FREE_DAYS)
        .checked_mul(LATE_FEE_PER_DAY)?;
    Some(fee.min(tool.deposit))
}
