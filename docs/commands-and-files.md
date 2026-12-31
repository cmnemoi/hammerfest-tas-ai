# Commands and files

## Commands

| Command | What it does | Needs `setup` |
|---|---|---|
| `mise run install` | Fetches the submodules, installs the Python packages and the git hooks | |
| `mise run setup` | Does `install`, then downloads the game and builds the real one in `build/` | |
| `mise run check` | Runs the checks of the CI: `lint`, `test:python` and `test:fast-game` | |
| `mise run lint` | Runs the checks of `.pre-commit-config.yaml` on each file | |
| `mise run format` | Formats the code, and fixes what ruff can fix | |
| `mise run test:python` | Tests the Python code and checks the plans of the levels | |
| `mise run test:fast-game` | Compares the fast game with recordings of the real one | |
| `mise run play RUN...` | Plays runs in the real game | ✓ |
| `mise run film RUN...` | Writes the libTAS movies of runs, films them with their sound, and compares the films with the real game | ✓ |

`RUN` is `speedrun`, `order_15.11.1`, `order_82.2` or `order_54.6`. Each script of `tas/` and `video/` tells its arguments at the top of its file.

## Files

| Path | What it holds |
|---|---|
| `simulator/` | The real game in a patched Ruffle, without a screen |
| `fast-game/` | The rules of the game in Rust, and the search |
| `fast-game/tests/recordings/` | Games of the real one, frame by frame |
| `tas/` | The programs that link the two, and the routes |
| `tas/route.json`, `tas/route.ltm` | The speedrun, and its libTAS movie |
| `tas/order_NAME.json`, `tas/order_NAME.ltm` | An order, and its libTAS movie |
| `analysis/levels/`, `analysis/stats.json` | What we measured in the video of the record |
| `analysis/plans/` | A plan per level. The search does not follow them |
| `video/` | The films, and the scripts that read the video of the record |
| `release/` | The template of the release notes |
| `research/` | What we measured to make the search quicker |
| `routing/` | The choice of the exits over several levels |
| `hammerfest-tas/` | The tools to make a TAS by hand, and the source of the contrées |

## Routes

A route is a JSON file:

| Key | Value |
|---|---|
| `options` | The options of the game: `nightmare`, `boost`, `noeffect`... |
| `time_of_the_first_roll` | The seed of the dice, in microseconds since 1970 |
| `levels[].level` | The number of the level |
| `levels[].entrance` | The state of the game when Igor arrives: his place, his speed, the dice |
| `levels[].holds` | The keys and for how many frames: `["LU", 8]` holds left and up for 8 frames |
| `levels[].wait` | The frames without keys before the next level |

The keys are `L`, `R`, `U`, `D`, and `S` for the bombs.

## Scripts that read the record

They need the video of the record in `build/video/wr.mp4`, and work for that video only. Run them from `build/video/`, in this order:

1. `decode_keys.py N` and `detect_kills.py N`, for N from 0 to 3
2. `merge.py`, `read_level.py`, `stats.py`, `level_files.py`

Their results are already in `analysis/`.
