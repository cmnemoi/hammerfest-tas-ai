# AI-assisted Hammerfest TAS

An AI agent tries to build a tool-assisted speedrun of Hammerfest, category
[any% no wrong warp, no RNG](https://www.speedrun.com/hammerfest?h=any-noww-no-rng&x=wk61ryxd-ylqdwpmn.1gn636ol),
by finding its own plan for each level instead of copying the record.

To make a TAS by hand, use [hammerfest-tas](https://github.com/cmnemoi/hammerfest-tas). It is a submodule here.

## How it works

```mermaid
flowchart LR
  V[Record video] -->|keys, enemy deaths, splits| A[One plan per level]
  G[Game source and maps] --> A
  E[State of the real game<br>at the entrance of a level] --> F
  F[Fast copy of the game in Rust<br>thousands of games per second] -->|quickest routes| R[Real game in Ruffle<br>savestates, no screen]
  R -->|the route that works best| E
  R -->|differs| F
```

- `simulator/` runs the real game in a patched Ruffle without a screen. Each savestate is a forked process.
- `fast-game/` holds the rules of the game in Rust, with the same dice, and the search. Its tests compare every frame with recordings of the real game.
- `tas/chain.py` finds a route for each level, starting where the previous one was left, with the luck of the real game. `tas/route.json` is the result.
- `analysis/plans/` holds one plan per level, checked by `tas/check_plans.py`. The search does not follow them yet.
- `video/` films the route in the real game, and compares it with the record.

A level ends when Igor crosses the bottom line, one frame after the last enemy at the earliest.
So each search minimises the frame where Igor leaves the level.

## Results

The route goes through level 0 then levels 10 to 19 in one go in the real game, without any savestate.
Levels 20 and up are not done. The run plays the same in libTAS 1.4.8 with Ruffle 0.8.0 as in the
simulator: same dice and same place of Igor at each of the 3109 frames.

## Play the route in libTAS

Open `tas/route.ltm`. It is written from `tas/route.json`, and a test fails when it is not up to date. This writes it
again, with the movie of the order below:

```sh
python tas/libtas_movie.py
```

This prints the clock that libTAS must have at the launch: it is 100 ms before the seed of the dice, kept in
`tas/route.json`, because the clock runs while the game loads. In `hammerfest-tas`, this is the `clock` of the
preset. The first 602 frames of the movie are the menu.

The movie holds the settings that Ruffle needs, `40` frames per second and `clock_gettime() monotonic` time
tracking. Without the second one Ruffle can freeze: it waits for the clock to advance, but libTAS only advances
it when a frame is drawn.

Do not fast-forward through the click on Play. The click asks the server for the game, and the game starts when
the answer comes. libTAS does not control how long that takes: in fast-forward the answer sometimes comes one
frame late, and every key is then one frame early. Once Igor is there, fast-forward is safe.

| Level | Frames | Record |
|---|---|---|
| 10 | 128 | 204 |
| 11 | 202 | 345 |
| 12 | 273 | 369 |
| 13 | 270 | 358 |
| 14 | 216 | 295 |
| 15 | 199 | 350 |
| 16 | 350 | 479 |
| 17 | 280 | 393 |
| 18 | 187 | 329 |
| 19 | 218 | 485 |

A second is 40 frames. Frames count from the moment the level becomes playable.

## Play an order of Les derniers ordres

The simulator also plays the contrée [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres).
Here the goal is not speed but an order: the enemies of a level must die in a set order.

```sh
python tas/order.py                                       # play the order 15.11.1 in the real game
python video/film_run.py build/order_15.11.1.mp4 --order  # film it
```

This looks for a quicker way, with the entrance of the current one:

```sh
(cd fast-game && cargo build --release)
python tas/find_order.py 30 1    # 30 rounds with the seed 1, 12 minutes on 4 cores
```

Only an order that the real game confirms, and that is quicker, replaces `tas/order_15.11.1.json`. One part of the
search knows this level: `fast-game/src/search/order/strawberry_throw.rs`. Another order needs its own.

The order 15.11.1 is done in 632 frames, 15.8 seconds, with real keys and without losing a life.
`analysis/orders/15.11.1.md` tells how.

`tas/order_15.11.1.ltm` is its libTAS movie, of 1574 frames. It gives the same order in libTAS 1.4.8 with Ruffle 0.8.0.
It needs the only option `boost`, and the same clock as the speedrun. So `hammerfest-tas` needs this preset in
`presets/derniers-ordres.toml`, to launch with `hftas run -g derniers-ordres order-15.11.1`:

```toml
[presets."order-15.11.1"]
options = ["boost"]
clock = 2026-10-04T19:33:38.901Z
```

## Install

You need git, a C compiler and the [Linux libraries Ruffle needs](https://github.com/ruffle-rs/ruffle/tree/master/desktop#linux).
[mise](https://mise.jdx.dev) installs the other tools.

```sh
mise install
mise run setup
mise run check
```

`setup` downloads the game from Eternalfest and builds Ruffle 0.8.0, which takes several minutes.
No game file is stored in this repository.

## Try it

```sh
mise run check                              # play the route in the real game
python video/film_run.py build/run.mp4      # film it
python tas/check_plans.py                   # check the plans
```

Is a guess of the search worth it? The bench gives the same computing time to each search, with and without it:

```sh
cd fast-game
cargo run --release --bin bench_search -- jumps_from_the_ground 0.5 1 4 < bench/entrances.txt > before.txt
cargo run --release --bin bench_search -- jumps_from_the_ground,foresight 0.5 1 4 < bench/entrances.txt > after.txt
python ../tas/compare_searches.py before.txt after.txt
```

Each of the two takes 15 seconds on 4 cores. The searches are 40 times shorter than they were at first, and keep
fewer games, but they give the same verdicts: over three sets of seeds, the foresight wins each time, surfing and
the cost of useless bombs never do.

The other scripts in `video/` need the record video as `build/video/wr.mp4` and run from `build/video/`, in this order:
`decode_keys.py N` and `detect_kills.py N` for N from 0 to 3, then `merge.py`, `read_level.py`, `stats.py`, `level_files.py`.
They only work for this video. Their results are already in `analysis/`.
