//! Try deleting spans of inputs. Read an entrance, holds, then pairs of start and length.
//! Only the real game can decide whether a quicker exit preserves the rest of the run.

use std::error::Error;
use std::io::read_to_string;
use std::path::Path;

use fast_game::{Game, Keys, Level, Outcome, Route, read_holds};

const MAX_CANDIDATES: usize = 6;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("usage: cuts LEVEL_FILE")?;
    let level = Level::load(Path::new(&path))?;
    let input = read_to_string(std::io::stdin())?;
    let mut lines = input.lines();
    let entrance = lines.next().ok_or("missing entrance")?.parse()?;
    let keys = read_holds(lines.next().ok_or("missing holds")?)?;
    let mut game = Game::start(&level, entrance);
    let mut checkpoints = Vec::with_capacity(keys.len());
    for &held in &keys {
        if game.outcome() != Outcome::Playing {
            break;
        }
        checkpoints.push(game.clone());
        game.play(held);
    }
    if checkpoints.len() != keys.len() || game.outcome() != Outcome::Left {
        eprintln!("Skipping a reference exit not reproduced by the fast game");
        return Ok(());
    }

    let mut found = Vec::new();
    for line in lines {
        let (start, length) = line.split_once(' ').ok_or("expected start and length")?;
        let start = start.parse::<usize>()?;
        let length = length.parse::<usize>()?;
        if start >= keys.len() || length == 0 || length >= keys.len() || length > keys.len() - start {
            return Err("invalid cut".into());
        }
        let mut branch = checkpoints[start].clone();
        for (elapsed, held) in trial(&keys, start, length).skip(start).enumerate() {
            branch.play(held);
            if branch.outcome() == Outcome::Playing {
                continue;
            }
            if branch.outcome() == Outcome::Left {
                let frames = start + elapsed + 1;
                let drift = (branch.igor_position().x - game.igor_position().x).abs();
                found.push((branch.dice() != game.dice(), drift, frames, start, length));
            }
            break;
        }
    }
    // Reserve half the attempts for the fastest exits even when the dice or position changed.
    found.sort_by_key(|cut| cut.2);
    let fastest = found.iter().take(MAX_CANDIDATES / 2).copied().collect::<Vec<_>>();
    found.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.total_cmp(&right.1)));
    let mut printed = Vec::new();
    for (_, _, frames, start, length) in fastest.into_iter().chain(found) {
        let route = Route { keys: trial(&keys, start, length).take(frames).collect(), bombs_for_nothing: 0 };
        if !printed.contains(&route) {
            println!("0 {frames} {}", route.holds());
            printed.push(route);
            if printed.len() == MAX_CANDIDATES {
                break;
            }
        }
    }
    Ok(())
}

fn trial(keys: &[Keys], start: usize, length: usize) -> impl Iterator<Item = Keys> + '_ {
    let end = start + length;
    let last = if end == keys.len() { keys[start - 1] } else { keys[keys.len() - 1] };
    keys[..start].iter().chain(&keys[end..]).copied().chain(std::iter::repeat(last)).take(keys.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorter_suffix_repeats_the_last_remaining_key() {
        let keys = read_holds("R*2 L*3").unwrap();
        assert_eq!(trial(&keys, 2, 3).collect::<Vec<_>>(), read_holds("R*4").unwrap());
        assert_eq!(trial(&keys, 0, 2).collect::<Vec<_>>(), read_holds("L*4").unwrap());
    }
}
