//! The guesses that can be switched on and off, to measure what each one brings.

use std::{fmt, str::FromStr};

/// How many tastes in a hundred follow a guess.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Share(i32);

impl Share {
    pub const NONE: Share = Share(0);
    pub const ALL: Share = Share(100);
    const HALF: Share = Share(50);

    /// Whether the taste that drew this number, from 1 to 100, follows the guess.
    pub fn includes(self, drawn: i32) -> bool {
        drawn <= self.0
    }
}

/// A guess is used for the run only once it has passed the bench: see `Heuristics::PROVEN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heuristics {
    /// A frozen enemy is a weapon against the others.
    pub surf: Share,
    /// A bomb that touches nobody is a mistake.
    pub bombs_for_nothing: Share,
    /// Igor or his bomb waits where the enemies are about to be.
    pub foresight: Share,
    /// Igor cannot jump from the void to come back to the enemies.
    pub jumps_from_the_ground: Share,
    /// Until a route is known, an exploration goes on from the middle of those that failed. This is a share
    /// of the explorations, not of the tastes.
    pub archive: Share,
    /// The way to the enemies starts from the ray that gives the bombs they need.
    pub start_from_the_rays: Share,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownHeuristic(String);

impl fmt::Display for UnknownHeuristic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "unknown heuristic {}: use surf, bombs_for_nothing, foresight, jumps_from_the_ground or archive, with a share like surf:50",
            self.0
        )
    }
}

impl std::error::Error for UnknownHeuristic {}

impl Heuristics {
    /// Looking ahead passed the bench. The jumps do not change its median, but correct a mistake
    /// without which level 16 has no route. The archive does not change it either, but fewer searches of
    /// the hard levels end without any route.
    pub const PROVEN: Heuristics = Heuristics {
        foresight: Share::ALL,
        jumps_from_the_ground: Share::ALL,
        archive: Share::HALF,
        start_from_the_rays: Share::HALF,
        ..Heuristics::NONE
    };
    pub const NONE: Heuristics = Heuristics {
        surf: Share::NONE,
        bombs_for_nothing: Share::NONE,
        foresight: Share::NONE,
        jumps_from_the_ground: Share::NONE,
        archive: Share::NONE,
        start_from_the_rays: Share::NONE,
    };
}

impl FromStr for Heuristics {
    type Err = UnknownHeuristic;

    /// Reads `surf,bombs_for_nothing:50`, or `-` for none.
    fn from_str(text: &str) -> Result<Heuristics, UnknownHeuristic> {
        let mut heuristics = Heuristics::NONE;
        for word in text.split(',').filter(|word| *word != "-") {
            let unknown = || UnknownHeuristic(word.to_owned());
            let (name, share) = match word.split_once(':') {
                Some((name, share)) => (name, Share(share.parse().map_err(|_| unknown())?)),
                None => (word, Share::ALL),
            };
            match name {
                "surf" => heuristics.surf = share,
                "bombs_for_nothing" => heuristics.bombs_for_nothing = share,
                "jumps_from_the_ground" => heuristics.jumps_from_the_ground = share,
                "foresight" => heuristics.foresight = share,
                "archive" => heuristics.archive = share,
                "start_from_the_rays" => heuristics.start_from_the_rays = share,
                _ => return Err(unknown()),
            }
        }
        Ok(heuristics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guess_that_is_not_named_is_off() {
        assert_eq!("-".parse(), Ok(Heuristics::NONE));
        assert_eq!("surf".parse(), Ok(Heuristics { surf: Share::ALL, ..Heuristics::NONE }));
    }

    #[test]
    fn a_guess_can_be_kept_for_some_of_the_tastes() {
        let half: Heuristics = "surf:50".parse().unwrap();

        assert!(half.surf.includes(50));
        assert!(!half.surf.includes(51));
    }

    #[test]
    fn a_guess_with_a_wrong_name_is_refused() {
        assert!("surf,surfing".parse::<Heuristics>().is_err());
    }
}
