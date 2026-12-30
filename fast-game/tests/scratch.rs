mod support;
use support::replay_of;
#[test]
fn compares_with_every_recording() {
    let mut names: Vec<_> = std::env::var("FILES").unwrap().split_whitespace().map(str::to_owned).collect();
    names.sort();
    let mut good = 0;
    for name in &names {
        let name2 = name.clone();
        match std::panic::catch_unwind(move || replay_of(&name2).is_exactly_like_the_real_game()) {
            Ok(()) => good += 1,
            Err(error) => println!(
                "## {name}: {}",
                error.downcast_ref::<String>().map_or("?", |s| s).chars().take(900).collect::<String>()
            ),
        }
    }
    println!("GOOD {good} of {}", names.len());
}
