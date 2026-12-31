//! Tells how else a route may end, so that Igor enters the next level at another place or with other dice.
//!
//! Usage: `finish_otherwise LEVEL_FILE ROUTES_WANTED`, with the entrance then the keys in the standard input.
//!
//! It writes the routes like `find_routes`.

use std::error::Error;
use std::io::read_to_string;
use std::path::Path;

use fast_game::{Level, finish_otherwise, read_holds};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [level, routes_wanted] = &arguments[..] else {
        return Err("usage: finish_otherwise LEVEL_FILE ROUTES_WANTED".into());
    };
    let level = Level::load(Path::new(level))?;
    let input = read_to_string(std::io::stdin())?;
    let (entrance, holds) = input.split_once('\n').ok_or("give the entrance, then the keys")?;
    let routes = finish_otherwise(&read_holds(holds)?, &level, entrance.parse()?);
    for route in routes.iter().take(routes_wanted.parse()?) {
        println!("0 {} {}", route.frames(), route.holds());
    }
    Ok(())
}
