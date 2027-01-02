//! « Le Cénotaphe de Byakuren »

use super::{Contree, Fixes};
use crate::igor::sizes::WITH_HEAD_1;

pub const CENOTAPH: Contree = Contree {
    folder: "cenotaphe",
    actions_to_be_seen: &["customMsg"],
    unwritten_actions: &[
        "invertControls",
        "freefall",
        "meteors",
        "barrier",
        "removeBarrier",
        "openPortalHsv",
    ],
    fixes: Fixes { peels_that_stay: true, ..Fixes::NONE },
    igor: &WITH_HEAD_1,
};
