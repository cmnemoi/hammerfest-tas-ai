//! What each contrée adds to the rules of the game. The rules of the game itself are everywhere else, and never name
//! a contrée.
//!
//! A new contrée gets its own file, and a line in `ALL`.

mod cenotaph;
mod derniers_ordres;
mod grotte;

use std::path::Path;

const ALL: [&Contree; 3] = [&cenotaph::CENOTAPH, &derniers_ordres::DERNIERS_ORDRES, &grotte::GROTTE];

/// The official game: nothing more than its own rules.
pub const OFFICIAL_GAME: Contree = Contree {
    folder: "hammerfest-deluxe",
    actions_to_be_seen: &[],
    unwritten_actions: &[],
    fixes: Fixes::NONE,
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
}

/// The bugs of the official game that a contrée corrects: see `BugFix.json` in its files.
#[derive(Clone, Copy, Debug)]
pub struct Fixes {
    /// A fruit that walks to and fro in a hole of one cell looks around again.
    pub fruits_stuck_in_a_column: bool,
    /// Two strawberries never miss each other.
    pub strawberries_that_miss: bool,
    /// A lychee without its peel acts when it did with it, and its peel leaves at once.
    pub lychees_that_lose_their_turn: bool,
}

impl Fixes {
    const NONE: Fixes = Fixes {
        fruits_stuck_in_a_column: false,
        strawberries_that_miss: false,
        lychees_that_lose_their_turn: false,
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
