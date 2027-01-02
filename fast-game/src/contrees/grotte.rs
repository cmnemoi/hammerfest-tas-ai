//! « La Grotte des Héros »

use super::{Contree, Fixes};
use crate::igor::sizes::WITH_HEAD_9;

pub const GROTTE: Contree = Contree {
    folder: "grotte-des-heros",
    actions_to_be_seen: &["customMsg", "darkness"],
    unwritten_actions: &[],
    fixes: Fixes { crawlers_on_the_first_row: false, ..Fixes::ALL },
    igor: &WITH_HEAD_9,
};
