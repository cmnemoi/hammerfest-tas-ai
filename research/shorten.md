# A short pass over the no-object run

Use an existing complete route as the starting point. This experiment looks for local improvements. It cannot replace a fresh search for long jumps, new tactics or a different itinerary.

From the project root after mise run setup, with the mise environment active, run

```sh
cargo test --manifest-path fast-game/Cargo.toml --bin cuts
cargo build --manifest-path fast-game/Cargo.toml --release --bin cuts
python -m unittest discover -s tas -p test_shorten.py
python tas/shorten.py --dry-run
time python tas/shorten.py --workers 4 --seconds 720
```

The budget is soft. A batch or replay already started may finish later. The final replay is outside the budget. Check that the progress log reaches 103. Use an empty build/shorter.json destination for comparisons. The script writes there only after a strict gain and a successful full replay from the beginning in Ruffle. It keeps an existing faster file. It leaves tas/route.json and the libTAS movie alone.

## Work counted on f7708fc

The 94 stages after level 0 include 97.0 instead of 98. They have 30,238 playable frames. Delete one to twelve consecutive inputs at each possible frame. Within a fixed deletion length, moving one frame to the right changes the result only when the two boundary keys differ. This leaves 198,819 distinct cuts out of 356,652. Repeating the final remaining key lets Igor finish up to one frame before the reference exit. Several cuts can still produce the same played route.

Each Rust process replays one recorded stage and saves its states. A cut starts from its first changed frame. At most 46,834,024 additional Game::play calls are needed over the whole run. Death, unknown rules and early exits reduce this number. A mismatch on the reference skips that stage. These counts come from Python, with no Rust or Ruffle timing.

Rust proposes at most six shorter endings per stage, favouring speed and then similar dice and horizontal position. Ruffle checks the crossing and the recorded transition length. A different arrival is allowed if the next recorded stage can bring Igor back to the original entrance after it. The acceptance check compares the serialized entrance, not all Flash state. The final replay checks the entire chain of exits. A failed replay aborts the export. Confirm any candidate separately in libTAS before adoption.

## Comparison

Record machine, core count, revision, full command, elapsed time, rejected stages and saved frames. Keep the same seed and options. A 24-hour estimate implies a target of 864 seconds including verification. Beating that deadline alone does not establish a 100-fold improvement. Compare actual wall time to a fixed frame target reached by both searches. A quick pass that returns the original route has found no improvement. On a highly polished run a change of tactics may be necessary.
