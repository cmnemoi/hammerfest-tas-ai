//! « La Citadelle du Jugement »

use super::{Contree, Fixes};
use crate::igor::sizes::WITH_HEAD_1;

pub const CITADELLE: Contree = Contree {
    folder: "citadelle-du-jugement",
    // `setupLives` gives Igor the lives that he has from the start: nothing changes for who never dies.
    actions_to_be_seen: &["darkness", "setupLives"],
    unwritten_actions: &[],
    fixes: Fixes { fruits_stuck_in_a_column: false, crawlers_on_the_first_row: false, ..Fixes::ALL },
    igor: &WITH_HEAD_1,
};
