//! Enemies that die because of the same bomb make a combo. The best one of a level tells how many letters of
//! CRYSTAL the next level draws, so it changes the luck of that level.

#[path = "support/speedrun.rs"]
mod speedrun;

use speedrun::{level, played_levels};

/// The run goes through another dimension there.
const LEVELS_AROUND_THE_CAVE_OF_NAUSEA: [&str; 3] = ["97", "\"97.0\"", "99"];

#[test]
fn the_best_combo_of_each_level_is_the_one_of_the_real_game() {
    let mut compared = 0;
    for pair in played_levels().windows(2) {
        let (played, next) = (&pair[0], &pair[1]);
        let letters_drawn = letters_drawn_in(&next.entrance);
        let is_told = !played.entrance.is_empty() && letters_drawn > 0;
        if is_told && !LEVELS_AROUND_THE_CAVE_OF_NAUSEA.contains(&played.name.as_str()) {
            let level = level(&played.name);
            let letters = played.play_again(&level).letters_of_the_next_level();
            assert_eq!(letters, letters_drawn, "after level {}", played.name);
            compared += 1;
        }
    }
    assert!(compared > 50, "only {compared} levels");
}

fn letters_drawn_in(entrance: &str) -> usize {
    let letters = entrance.split_whitespace().skip_while(|&word| word != "letters").nth(1);
    letters.map_or(0, |letters| letters.parse().unwrap())
}
