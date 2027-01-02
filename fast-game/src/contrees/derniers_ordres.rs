//! « Derniers Ordres »

use super::{Contree, Fixes};
use crate::igor::sizes::WITH_HEAD_1;

pub const DERNIERS_ORDRES: Contree = Contree {
    folder: "derniers-ordres",
    actions_to_be_seen: &["fakelid"],
    unwritten_actions: &[],
    fixes: Fixes::NONE,
    igor: &WITH_HEAD_1,
};
