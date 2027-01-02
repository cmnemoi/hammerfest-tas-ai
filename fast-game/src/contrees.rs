//! What each contrée adds to the rules of the game. The rules of the game itself are everywhere else, and never name
//! a contrée.
//!
//! A new contrée gets its own file, and a line in `ALL`.

mod cenotaph;
mod citadelle;
mod derniers_ordres;
mod grotte;

use std::path::Path;

use crate::igor::sizes::{Pictures, WITH_HEAD_7};

const ALL: [&Contree; 4] =
    [&cenotaph::CENOTAPH, &citadelle::CITADELLE, &derniers_ordres::DERNIERS_ORDRES, &grotte::GROTTE];

/// The run is played in its deluxe mode, which corrects them all.
pub const OFFICIAL_GAME: Contree = Contree {
    folder: "hammerfest-deluxe",
    actions_to_be_seen: &[],
    unwritten_actions: &[],
    fixes: Fixes::ALL,
    igor: &WITH_HEAD_7,
};

#[derive(Debug)]
pub struct Contree {
    /// Where its levels are.
    folder: &'static str,
    /// The actions of its own scripts that change nothing for Igor, compared with the real game.
    pub actions_to_be_seen: &'static [&'static str],
    /// Those that change how he plays, which nobody has written here yet.
    pub unwritten_actions: &'static [&'static str],
    pub fixes: Fixes,
    /// His head is not the same everywhere, and shots touch his whole picture.
    pub igor: &'static Pictures,
}

/// The bugs of the first version of the game that a contrée corrects: see the file `BugFix` in its data.
#[derive(Clone, Copy, Debug)]
pub struct Fixes {
    /// A fruit that walks to and fro in a hole of one cell looks around again.
    pub fruits_stuck_in_a_column: bool,
    /// Two strawberries never miss each other.
    pub strawberries_that_miss: bool,
    /// The peel of a lychee leaves at once.
    pub peels_that_stay: bool,
    /// Crawlers and saws see where their platform ends, even on the first row.
    pub crawlers_on_the_first_row: bool,
}

impl Fixes {
    const NONE: Fixes = Fixes {
        fruits_stuck_in_a_column: false,
        strawberries_that_miss: false,
        peels_that_stay: false,
        crawlers_on_the_first_row: false,
    };

    const ALL: Fixes = Fixes {
        fruits_stuck_in_a_column: true,
        strawberries_that_miss: true,
        peels_that_stay: true,
        crawlers_on_the_first_row: true,
    };
}

impl Contree {
    /// The official game when the level is in the folder of no contrée.
    pub fn of(level: &Path) -> &'static Contree {
        let is_in = |folder: &str| level.components().any(|part| part.as_os_str() == folder);
        ALL.into_iter().find(|contree| is_in(contree.folder)).unwrap_or(&OFFICIAL_GAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_contree_corrects_its_own_bugs_of_the_game() {
        let crawlers_look_everywhere = |folder: &str| {
            let level = format!("games/{folder}/src/levels/01.lvl");
            Contree::of(Path::new(&level)).fixes.crawlers_on_the_first_row
        };

        assert!(crawlers_look_everywhere("hammerfest-deluxe"));
        assert!(!crawlers_look_everywhere("grotte-des-heros"));
        assert!(!crawlers_look_everywhere("derniers-ordres"));
    }

    #[test]
    fn a_level_follows_the_rules_of_the_contree_it_comes_from() {
        let folder_of = |level: &str| Contree::of(Path::new(level)).folder;

        assert_eq!(folder_of("../games/cenotaphe/src/levels/01.lvl"), "cenotaphe");
        assert_eq!(folder_of("../games/grotte-des-heros/src/levels/adv_puits/01.lvl"), "grotte-des-heros");
        assert_eq!(
            folder_of("games/hammerfest-deluxe/src/levels/adventure/level001.lvl"),
            "hammerfest-deluxe"
        );
        assert_eq!(folder_of("games/derniers-ordres/src/levels/deepnight/82.1/01.lvl"), "derniers-ordres");
    }
}
