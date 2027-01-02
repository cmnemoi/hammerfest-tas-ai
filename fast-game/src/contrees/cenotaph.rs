//! « Le Cénotaphe de Byakuren »

use super::{Contree, Fixes};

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
};
