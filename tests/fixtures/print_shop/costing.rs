pub fn price_job(copies: u64, cents_per_pack: u64) -> u64 {
    let packs = copies.div_ceil(50);
    let full_price = packs.min(2).saturating_mul(cents_per_pack);
    let discounted_rate = cents_per_pack.saturating_sub(cents_per_pack / 4);
    full_price.saturating_add(packs.saturating_sub(2).saturating_mul(discounted_rate))
}
