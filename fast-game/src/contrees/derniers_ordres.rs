//! « Derniers Ordres »

use super::{Contree, Fixes};

pub const DERNIERS_ORDRES: Contree = Contree {
    folder: "derniers-ordres",
    actions_to_be_seen: &["fakelid"],
    unwritten_actions: &[],
    fixes: Fixes::NONE,
};
