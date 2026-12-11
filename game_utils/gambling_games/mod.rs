#![allow(dead_code)]

#[cfg(feature = "betting")]
mod bet;
#[cfg(feature = "blackjack")]
mod blackjack;
#[cfg(feature = "coin-flip")]
mod coin_flip;
#[cfg(feature = "craps")]
mod craps;
#[cfg(feature = "number-game")]
mod number_game;
#[cfg(feature = "random-game")]
mod random_game;
#[cfg(feature = "roulette")]
mod roulette;
#[cfg(feature = "slots")]
mod slots;

#[cfg(feature = "betting")]
pub use bet::bet;
#[cfg(feature = "blackjack")]
pub use blackjack::{
    blackjack_can_split, blackjack_hit, blackjack_payout, blackjack_score, blackjack_split,
    blackjack_stand, draw_card_rank, start_blackjack, BlackjackHand,
};
#[cfg(feature = "coin-flip")]
pub use coin_flip::{coin_flip, coin_flip_payout, CoinSide};
#[cfg(feature = "craps")]
pub use craps::{craps_payout, die_roll, play_craps, CrapsResult};
#[cfg(feature = "number-game")]
pub use number_game::{number_game, number_game_payout};
#[cfg(feature = "random-game")]
pub use random_game::random_game;
#[cfg(feature = "roulette")]
pub use roulette::{roulette_payout, roulette_spin, roulette_won, RouletteBet, RouletteResult};
#[cfg(feature = "slots")]
pub use slots::{slot_payout, slot_spin, spin};
