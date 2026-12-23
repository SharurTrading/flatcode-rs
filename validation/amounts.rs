//! Widened references keep overflows observable before converting back to the target type.
// Each product uses at most two 64-bit factors. Remainders and differences are widened first.
#![allow(clippy::arithmetic_side_effects)]
use crate::{
    add_band_charge::add_band_charge, ceil_product_ratio::ceil_product_ratio,
    checked_lcm::checked_lcm, checked_power_with_limit::checked_power_with_limit,
    euclidean_gcd::euclidean_gcd, interpolate_integer_endpoints::interpolate_integer_endpoints,
    rescale_range::rescale_range, round_ratio_half_even::round_ratio_half_even,
    signed_floor_division::signed_floor_division,
};
use std::num::{NonZeroI64, NonZeroU64};

#[test]
fn tier_limits_charge_only_units_inside_the_band() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u8, u8, u8, u64)>()
        .for_each(|&(prior, units, low, high, rate)| {
            let billed = (1..=units).filter(|&n| low < n && n <= high).count();
            let expected = u128::from(prior) + (billed as u128) * u128::from(rate);
            assert_eq!(
                add_band_charge(prior, units.into(), low.into(), high.into(), rate),
                u64::try_from(expected).unwrap_or(u64::MAX)
            );
        });
}

#[test]
fn rounding_selects_the_nearest_amount_and_breaks_ties_to_even() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64)>()
        .for_each(|&(amount, divisor)| {
            let divisor = NonZeroU64::new(divisor).unwrap_or(NonZeroU64::MIN);
            let half = NonZeroU64::new(2).expect("half units");
            assert!(round_ratio_half_even(amount | 1, half).is_multiple_of(2));
            let rounded = round_ratio_half_even(amount, divisor);
            let divisor = u128::from(divisor.get());
            let error = (u128::from(rounded) * divisor).abs_diff(u128::from(amount));
            assert!(error <= divisor / 2);
            if divisor.is_multiple_of(2) && error == divisor / 2 {
                assert!(rounded.is_multiple_of(2));
            }
        });
}

#[test]
fn ceiling_prices_round_up_only_when_a_fraction_remains() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64, u64)>()
        .for_each(|&(units, rate, size)| {
            let size = NonZeroU64::new(size).unwrap_or(NonZeroU64::MIN);
            let product = u128::from(units) * u128::from(rate);
            let denominator = u128::from(size.get());
            let expected = product / denominator + u128::from(!product.is_multiple_of(denominator));
            assert_eq!(
                ceil_product_ratio(units, rate, size),
                u64::try_from(expected).ok()
            );
        });
}

#[test]
fn signed_quotient_brackets_the_dividend_even_for_negative_divisors() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(i64, i64)>()
        .for_each(|&(value, d)| {
            let divisor = NonZeroI64::new(d).unwrap_or(NonZeroI64::MAX);
            let result = signed_floor_division(value, divisor);
            let d = i128::from(divisor.get());
            let value = i128::from(value);
            assert_eq!(result.is_none(), value == i128::from(i64::MIN) && d == -1);
            if let Some(q) = result {
                let remainder = value - i128::from(q) * d;
                assert!(remainder.abs() < d.abs());
                assert!(remainder == 0 || remainder.signum() == d.signum());
            }
        });
}

#[test]
fn common_multiple_and_divisor_factor_the_product() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64)>()
        .for_each(|&(a, b)| {
            let gcd = euclidean_gcd(a, b);
            let multiple = checked_lcm(a, b);
            if a == 0 || b == 0 {
                assert_eq!(gcd, a.max(b));
                assert_eq!(multiple, Some(0));
            } else {
                assert!(gcd > 0 && a.is_multiple_of(gcd) && b.is_multiple_of(gcd));
                let expected = (u128::from(a) * u128::from(b)) / u128::from(gcd);
                assert!(expected.is_multiple_of(a.into()) && expected.is_multiple_of(b.into()));
                assert_eq!(multiple, u64::try_from(expected).ok());
            }
        });
}

#[test]
fn power_limit_agrees_with_checked_integer_power() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u8, u64)>()
        .for_each(|&(base, power, limit)| {
            for base in [base, base % 16] {
                let expected = base.checked_pow(power.into()).filter(|n| *n <= limit);
                assert_eq!(
                    checked_power_with_limit(base, power.into(), limit),
                    expected
                );
            }
        });
}

#[test]
fn valid_interpolation_never_drops_a_value_or_crosses_an_endpoint() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(i32, i32, u64, u64)>()
        .for_each(|&(a, b, width, query)| {
            let width = width.max(1);
            for tick in [0, query.min(width), width] {
                let offset = (i128::from(b) - i128::from(a)) * i128::from(tick) / i128::from(width);
                let expected = i32::try_from(i128::from(a) + offset).expect("between endpoints");
                assert_eq!(
                    interpolate_integer_endpoints(0, width, tick, a, b),
                    Some(expected)
                );
                let end = i32::try_from(width).unwrap_or(i32::MAX);
                let position = i32::try_from(tick).unwrap_or(end);
                let scaled = rescale_range(position, (0, end), (a, b));
                assert!(scaled.is_some_and(|x| (a.min(b)..=a.max(b)).contains(&x)));
                if position == 0 {
                    assert_eq!(scaled, Some(a));
                }
                if position == end {
                    assert_eq!(scaled, Some(b));
                }
            }
        });
}
