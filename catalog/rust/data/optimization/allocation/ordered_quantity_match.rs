//! Match available integer quantities to requested quantities in caller-defined priority order.

/// Amount matched from one supply position to one demand position.
#[derive(Debug, PartialEq, Eq)]
pub struct QuantityTransfer {
    /// Original supply position.
    pub source: usize,
    /// Original demand position.
    pub destination: usize,
    /// Positive matched amount.
    pub amount: u64,
}

/// Complete ordered matching plan and residual amounts.
#[derive(Debug, PartialEq, Eq)]
pub struct QuantityMatch {
    /// Ordered positive transfers.
    pub transfers: Vec<QuantityTransfer>,
    /// Residual supply per original position.
    pub unused_supply: Vec<u64>,
    /// Residual unmet demand per original position.
    pub unmet_demand: Vec<u64>,
}

/// Match supply and demand without consuming more than the available quantities.
#[must_use]
pub fn ordered_quantity_match(supply: &[u64], demand: &[u64]) -> QuantityMatch {
    let mut unused_supply = supply.to_vec();
    let mut unmet_demand = demand.to_vec();
    let (mut source, mut destination) = (0_usize, 0_usize);
    let mut transfers = Vec::new();
    while let (Some(available), Some(wanted)) = (
        unused_supply.get_mut(source),
        unmet_demand.get_mut(destination),
    ) {
        if *available == 0 {
            source = source.saturating_add(1);
        } else if *wanted == 0 {
            destination = destination.saturating_add(1);
        } else {
            let amount = (*available).min(*wanted);
            *available = available.saturating_sub(amount);
            *wanted = wanted.saturating_sub(amount);
            transfers.push(QuantityTransfer {
                source,
                destination,
                amount,
            });
        }
    }
    QuantityMatch {
        transfers,
        unused_supply,
        unmet_demand,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_partial_quantities_in_supplied_order() {
        assert_eq!(
            ordered_quantity_match(&[4, 0, 3], &[2, 4, 5]),
            QuantityMatch {
                transfers: vec![
                    QuantityTransfer {
                        source: 0,
                        destination: 0,
                        amount: 2
                    },
                    QuantityTransfer {
                        source: 0,
                        destination: 1,
                        amount: 2
                    },
                    QuantityTransfer {
                        source: 2,
                        destination: 1,
                        amount: 2
                    },
                    QuantityTransfer {
                        source: 2,
                        destination: 2,
                        amount: 1
                    }
                ],
                unused_supply: vec![0, 0, 0],
                unmet_demand: vec![0, 0, 4],
            }
        );
    }

    #[test]
    fn reports_unmatched_supply_and_zero_requests() {
        assert_eq!(
            ordered_quantity_match(&[9], &[0, 3]),
            QuantityMatch {
                transfers: vec![QuantityTransfer {
                    source: 0,
                    destination: 1,
                    amount: 3
                }],
                unused_supply: vec![6],
                unmet_demand: vec![0, 0],
            }
        );
    }

    #[test]
    fn conserves_amounts_for_small_supply_and_demand_vectors() {
        for encoded in 0..729_u32 {
            let values = std::array::from_fn::<_, 6, _>(|index| {
                u64::from(encoded / 3_u32.pow(u32::try_from(index).expect("small index")) % 3)
            });
            let result = ordered_quantity_match(&values[..3], &values[3..]);
            for index in 0..3 {
                let outgoing = result
                    .transfers
                    .iter()
                    .filter(|item| item.source == index)
                    .map(|item| item.amount)
                    .sum::<u64>();
                let incoming = result
                    .transfers
                    .iter()
                    .filter(|item| item.destination == index)
                    .map(|item| item.amount)
                    .sum::<u64>();
                assert_eq!(outgoing + result.unused_supply[index], values[index]);
                assert_eq!(incoming + result.unmet_demand[index], values[index + 3]);
            }
            assert!(
                result.unused_supply.iter().all(|&value| value == 0)
                    || result.unmet_demand.iter().all(|&value| value == 0)
            );
        }
    }
}
