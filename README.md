# AI-assisted Hammerfest TAS

An AI agent tries to build a tool-assisted speedrun of Hammerfest, category
[any% no wrong warp, no RNG](https://www.speedrun.com/hammerfest?h=any-noww-no-rng&x=wk61ryxd-ylqdwpmn.1gn636ol),
by finding its own plan for each level instead of copying the record.

To make a TAS by hand, use [hammerfest-tas](https://github.com/cmnemoi/hammerfest-tas). It is a submodule here.

This is an experiment: the scripts are dense and only cover the first steps.

## How it works

```mermaid
flowchart LR
  V[Record video] -->|keys, enemy deaths, splits| A[One analysis per level]
  G[Game source and maps] --> A
  A -->|ideas to try| F[Fast C++ copy of the game<br>thousands of games per second]
  F -->|best key sequences| R[Real game in Ruffle<br>savestates, no screen]
  R -->|confirmed| T[TAS]
  R -->|differs| F
```

1. `video/` reads the keys shown on screen in the record video, the level number and the enemy deaths.
2. `analysis/` holds the result: one file per level with the map, the runner's keys and the level script.
3. `tas/fast/` replays the game rules in C++ to search quickly. It is an approximation and uses its own random numbers. `fast-game/` is its replacement in Rust, tested frame by frame against recordings of the real game. For now it only knows how Igor moves.
4. `simulator/` runs the real game in a patched Ruffle without a screen. Each savestate is a forked process.

A level ends when Igor crosses the bottom line, one frame after the last enemy at the earliest.
So each search minimises the frame where Igor leaves the level.

## Results

| | Status |
|---|---|
| Level 0 | Replays exactly in the simulator, but goes to level 1, not to level 10 like the record |
| Level 10 | Cleared in 127 frames (3.17 s). The runner's keys take 202 frames (5.05 s) from the same start |
| Level 2 | Search failed |
| Levels 11 and up | Fast copy only, not confirmed in the real game |
| libTAS | No movie yet. Nothing has been checked there |

Frames count from the moment the level becomes playable.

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
python tas/replay_level10.py     # our level 10 against the runner's
python tas/exit_timing.py        # how early can Igor leave level 10?
```

Search a level with the fast copy (level, seconds, search number):

```sh
cd tas/fast
g++ -O3 -std=c++20 -o search.bin search.cpp
./search.bin 11 60 1
```

The scripts in `video/` need the record video as `build/video/wr.mp4` and run from `build/video/`, in this order:
`decode_keys.py N` and `detect_kills.py N` for N from 0 to 3, then `merge.py`, `read_level.py`, `stats.py`, `level_files.py`.
They only work for this video. Their results are already in `analysis/`.
