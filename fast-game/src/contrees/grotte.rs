//! « La Grotte des Héros »

use super::{Contree, Fixes};

pub const GROTTE: Contree = Contree {
    folder: "grotte-des-heros",
    actions_to_be_seen: &["customMsg", "darkness"],
    unwritten_actions: &[],
    fixes: Fixes {
        fruits_stuck_in_a_column: true,
        strawberries_that_miss: true,
        lychees_that_lose_their_turn: true,
    },
};
