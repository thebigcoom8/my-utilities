#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrapsResult {
    pub rolls: Vec<u64>,
    pub point: u64,
    pub won: bool,
}

pub fn play_craps() -> CrapsResult {
    let mut rolls = Vec::new();
    let first = die_roll();
    let second = die_roll();
    rolls.push(first + second);
    let point = first + second;

    if point == 7 || point == 11 {
        return CrapsResult {
            rolls,
            point,
            won: true,
        };
    }
    if point == 2 || point == 3 || point == 12 {
        return CrapsResult {
            rolls,
            point,
            won: false,
        };
    }

    for _ in 0..8 {
        let reroll = die_roll() + die_roll();
        rolls.push(reroll);
        if reroll == point {
            return CrapsResult {
                rolls,
                point,
                won: true,
            };
        }
        if reroll == 7 {
            break;
        }
    }

    CrapsResult {
        rolls,
        point,
        won: false,
    }
}

pub fn craps_payout(result: &CrapsResult, wager: u64) -> u64 {
    crate::game_utils::generic::payout_if_won(result.won, wager, 2)
}

pub fn die_roll() -> u64 {
    crate::game_utils::generic::random_in_range(1, 7)
}

#[cfg(test)]
mod tests {
    use super::{craps_payout, CrapsResult};

    #[test]
    fn craps_result_uses_the_requested_wager() {
        let result = CrapsResult {
            rolls: vec![7],
            point: 7,
            won: true,
        };
        assert_eq!(craps_payout(&result, 10), 20);
    }
}
