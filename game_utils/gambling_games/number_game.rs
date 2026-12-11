pub fn number_game(guess: u64) -> (u64, bool) {
    let answer = crate::game_utils::generic::random_in_range(1, 11);
    (answer, guess == answer)
}

pub fn number_game_payout(won: bool, wager: u64) -> u64 {
    crate::game_utils::generic::payout_if_won(won, wager, 3)
}
