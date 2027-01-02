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
| `mise run inputs RUN...` | Writes the keys of runs as a text for people | ✓ |
| `mise run inputs:apply RUN...` | Reads these texts back, and changes the routes if the real game accepts them | ✓ |
| `mise run shorten RUN` | Looks for quicker ways through the levels of a run that keep the rest of it, and changes the route if the real game accepts them | ✓ |
| `mise run finish-contree NAME FIRST LAST FILE` | Looks for a way through the hard levels of a contrée, and writes the route after each one | ✓ |
| `mise run film RUN...` | Writes the libTAS movies and the texts of runs, films them with their sound, and compares the films with the real game | ✓ |

`RUN` is `speedrun`, `speedrun_rng`, `speedrun_any`, `order_15.11.1`, `order_82.1`, `order_82.2`, `order_82.3`, `order_54.6`, `order_54.12.1G.8`, `cenotaphe_de_byakuren` or `grotte_des_heros`. Each script of `tas/` and `video/` tells its arguments at the top of its file.

## Files

| Path | What it holds |
|---|---|
| `simulator/` | The real game in a patched Ruffle, without a screen |
| `fast-game/` | The rules of the game in Rust, and the search |
| `fast-game/tests/recordings/` | Games of the real one, frame by frame |
| `tas/` | The programs that link the two, and the routes |
| `tas/route.json`, `tas/route.ltm`, `tas/route.txt` | The speedrun, its libTAS movie, and its keys as a text |
| `tas/route_rng.json`, `.ltm`, `.txt` | The same for the speedrun with objects |
| `tas/route_any.json`, `.ltm`, `.txt` | The same for the speedrun through Diffiland |
| `tas/order_NAME.json`, `.ltm`, `.txt` | The same for an order |
| `tas/cenotaphe_de_byakuren.json`, `.ltm`, `.txt` | The same for Le Cénotaphe de Byakuren |
| `tas/grotte_des_heros.json`, `.ltm`, `.txt` | The same for La Grotte des Héros |
| `analysis/levels/`, `analysis/stats.json` | What we measured in the video of the record |
| `analysis/plans/` | A plan per level. The search does not follow them |
| `video/` | The films, and the scripts that read the video of the record |
| `release/` | The template of the release notes |
| `research/` | What we measured to make the search quicker |
| `routing/` | The choice of the exits over several levels |
| `hammerfest-tas/` | The tools to make a TAS by hand, and the source of the contrées |
| `games/cenotaphe/` | The source of Le Cénotaphe de Byakuren |
| `games/grotte-des-heros/` | The source of La Grotte des Héros |

## Routes

A route is a JSON file:

| Key | Value |
|---|---|
| `options` | The options of the game: `nightmare`, `boost`, `noeffect`, `bombexpert`, `ninja`... |
| `time_of_the_first_roll` | The seed of the dice, in microseconds since 1970 |
| `levels[].level` | The number of the level, or its name in another dimension: `"97.0"` for the cave of nausea, `"82.0"` to `"82.4"` for Diffiland |
| `levels[].entrance` | The state of the game when Igor arrives: his place, his speed, the dice |
| `levels[].holds` | The keys and for how many frames: `["LU", 8]` holds left and up for 8 frames. A third number is how many milliseconds each of these frames lasts, instead of 25 |
| `levels[].wait` | The frames without keys before the next level |

The keys are `L`, `R`, `U`, `D`, `S` for the bombs, `C` for the map, `P` for the pause, `E` for Enter, `K`, `T`, and `X`. With the option `insight`, `X` changes how the game shows the order of the enemies: an outline around the next one, a number on each, or nothing.

## Texts of the keys

```
level 26, then 80 frames without keys
# at  second   for  keys
  591   14.78     2  Right+Jump        # knocked: litchi 1, litchi 2, litchi 3
  593   14.82     2  Left
```

| Part | Meaning |
|---|---|
| `options`, `first roll` | The options of the game, and the seed of the dice as a date |
| `level N, then W frames without keys` | The number of the level, or 97.0 for the cave of nausea, and the wait before the next one |
| `at`, `second` | When the action starts, from the first frame of the level. A second is 40 frames of the usual length |
| `for` | How many frames it lasts |
| `keys` | `Left`, `Right`, `Jump`, `Down`, `Bomb`, `Map`, `Pause` and `Insight` (the key X), linked by `+`. `-` is no key. `-@499ms` lasts 499 ms instead of 25, and `-@0ms` is a frame that Ruffle plays late, at once with the one before |
| After `#` | What the real game shows at that frame, or at the frame written first |

Enemies of the same kind have a number: the first litchi of the level is `litchi 1`. `another enemy` is one that the script of the level creates. Places are in tiles, from the top left corner. Only `for` and `keys` are read back.

## Scripts that read the record

They need the video of the record in `build/video/wr.mp4`, and work for that video only. Run them from `build/video/`, in this order:

1. `decode_keys.py N` and `detect_kills.py N`, for N from 0 to 3
2. `merge.py`, `read_level.py`, `stats.py`, `level_files.py`

Their results are already in `analysis/`.
