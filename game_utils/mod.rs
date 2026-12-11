pub mod generic;

#[cfg(feature = "clicker-game")]
pub mod clicker_game;

#[cfg(any(
    feature = "betting",
    feature = "blackjack",
    feature = "coin-flip",
    feature = "craps",
    feature = "number-game",
    feature = "random-game",
    feature = "roulette",
    feature = "slots",
))]
pub mod gambling_games;
