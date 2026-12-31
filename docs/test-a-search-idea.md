# Test an idea for the search

The search follows a few guesses, such as "jump from the ground first". Before you keep a new one, check that it finds quicker routes in the same computing time.

Add it to the `Heuristics` of `fast-game`, then run the bench without it and with it:

```console
cd fast-game
cargo run --release --bin bench_search -- jumps_from_the_ground 0.5 1 4 < bench/entrances.txt > before.txt
cargo run --release --bin bench_search -- jumps_from_the_ground,foresight 0.5 1 4 < bench/entrances.txt > after.txt
python ../tas/compare_searches.py before.txt after.txt
```

The arguments are the guesses, the seconds given to each search, then the first and the last seed. Each run takes 15 seconds on 4 cores.

Try three sets of seeds before you decide. On those we tried, `foresight` won each time. Surfing and the cost of useless bombs did not.
