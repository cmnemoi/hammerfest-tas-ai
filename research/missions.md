# Search without a reference movie

This experiment starts with one level file and a serialized entrance. No recorded keys, speedrun, hand-authored route or previous success is required. The entrance must include the initial game state, including the dice. An entrance from the benchmark is a test fixture. For a new challenge, record its own start.

## Run one mission

After mise run setup, from the project root on Linux, run

```sh
cargo test --manifest-path fast-game/Cargo.toml mission
cargo build --manifest-path fast-game/Cargo.toml --release --bin mission --bin find_routes
head -1 fast-game/bench/entrances.txt | fast-game/target/release/mission \
  hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl \
  1500 350 1 4,16,64,200 freeze:2 exit
```

This example asks Igor to freeze two enemies simultaneously at some point and then leave. It does not assert feasibility. The numbers are the maximum duration in frames, the early stopping target in frames, the first of four seeds, and widths to try. Set the target to zero to keep improving through all widths. Standard output holds the fastest candidate in find_routes format, or nothing on failure. Progress goes to standard error. A candidate can be slower than the target.

Goals are ordered. Several may be met on one frame. Use visit:4:10 for a cell (column then row), freeze:2 for two or more frozen enemies, portal for an open portal, or exit to leave by the configured exit. An earlier condition need not stay true. Goals are checked on each frame even within held keys. Each stage keeps its own beam. Moving to a cell is ranked by estimated walking time. Freezing favours frozen count and proximity to a healthy enemy. Exit uses the existing estimates and foresight. A new condition needs a predicate and estimate in Goal. This prototype does not track arbitrary past events, enforce an exact kill order, maximize score or chain multiple levels.

Every width starts independently with the same four seeds. It inherits only a shorter horizon after a success. Width 4 can be cheap when it succeeds. When every trial fails, 4 + 16 + 64 + 200 can cost more than 200 alone. The fixed-width comparator uses the same solver. The production comparator uses a different search with more exploration and polishing. The solver replays results in Rust. It does not run Ruffle. Check the goal and timing in the original game before adopting any inputs.

## Paired experiments

```sh
python3 -m unittest discover -s research -p test_missions.py
python3 research/missions.py 350 freeze:2 exit --level 10 > build/freezes.jsonl
python3 research/missions.py 350 exit --production --level 10 > build/exits.jsonl
```

Select feasible targets in advance on disjoint pilot seeds. Compare the same entrance, target, seed group and CPU allocation. Omit --level to schedule all 30 benchmark entrances. The default groups start at 1, 5 and 9. Use --dry-run to check the matrix. Each command has a 600 second timeout. The reported duration includes process startup and ends when the command returns. It is not the time of the first internal discovery. A timeout and a search with no route both count as misses.

Report hit rates on all cases, solution frames, and paired time ratios on joint successes. Also report total elapsed time per hit including failures. Do not extrapolate the ratio of beam widths to a wall-clock gain. The 24-hour estimate for an entire speedrun cannot serve as a baseline for this single-level experiment.

## Status

The three Python tests passed and the matrix was enumerated. The development environment lacks Cargo, mise and the real game. Rust compilation, performance and game validation are outstanding. No speedup has been established.
