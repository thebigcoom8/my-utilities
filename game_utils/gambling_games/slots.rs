pub fn spin() -> [u64; 3] {
    let middle_row = slot_spin();
    for row in 0..3 {
        print!("{}", if row == 1 { "-> " } else { "   " });
        let displayed_row = if row == 1 {
            middle_row
        } else {
            [
                crate::game_utils::generic::random_in_range(1, 8),
                crate::game_utils::generic::random_in_range(1, 8),
                crate::game_utils::generic::random_in_range(1, 8),
            ]
        };
        for num in displayed_row {
            print!("[{}] ", num);
        }
        println!();
    }

    middle_row
}

pub fn slot_spin() -> [u64; 3] {
    [
        crate::game_utils::generic::random_in_range(1, 8),
        crate::game_utils::generic::random_in_range(1, 8),
        crate::game_utils::generic::random_in_range(1, 8),
    ]
}

pub fn slot_payout(result: [u64; 3], wager: u64) -> u64 {
    if result[0] == result[1] && result[1] == result[2] {
        crate::game_utils::generic::payout(wager, 10)
    } else if (result[0] == result[1] && result[0] >= 5)
        || (result[0] == result[2] && result[0] >= 5)
        || (result[1] == result[2] && result[1] >= 5)
    {
        crate::game_utils::generic::payout(wager, 2)
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::slot_payout;

    #[test]
    fn slot_results_follow_the_casino_payouts() {
        assert_eq!(slot_payout([7, 7, 7], 10), 100);
        assert_eq!(slot_payout([5, 5, 2], 10), 20);
        assert_eq!(slot_payout([3, 3, 2], 10), 0);
    }
}
