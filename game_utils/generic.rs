use crate::utils::random_u64;

/// Returns a random value in the half-open range `min..max`.
///
/// Panics if `min` is greater than or equal to `max`.
pub fn random_in_range(min: u64, max: u64) -> u64 {
    assert!(min < max, "random range must not be empty");
    min + random_u64() % (max - min)
}

/// Calculates a wager's payout, including the returned stake.
pub fn payout(wager: u64, multiplier: u64) -> u64 {
    wager.saturating_mul(multiplier)
}

/// Calculates a wager's payout when it wins, or zero when it loses.
pub fn payout_if_won(won: bool, wager: u64, multiplier: u64) -> u64 {
    if won {
        payout(wager, multiplier)
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{payout, payout_if_won, random_in_range};

    #[test]
    fn random_values_stay_in_the_requested_half_open_range() {
        for _ in 0..100 {
            let value = random_in_range(4, 9);
            assert!((4..9).contains(&value));
        }
    }

    #[test]
    fn payouts_include_the_stake_and_saturate_on_overflow() {
        assert_eq!(payout(10, 3), 30);
        assert_eq!(payout(u64::MAX, 2), u64::MAX);
        assert_eq!(payout_if_won(true, 10, 2), 20);
        assert_eq!(payout_if_won(false, 10, 2), 0);
    }
}
