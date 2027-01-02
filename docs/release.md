# Release the films

Push a route and its libTAS movie to `main`. GitHub does the rest: it plays each run in the real game, films it, then creates a release with the films, the movies and the texts of the keys.

A release needs two things:

- The commit changes a movie of `tas/`, or `video/look-of-the-films.txt`. A change of the search, of the simulator or of the filming script alone releases nothing.
- Its message starts with one of these words, as in [Conventional Commits](https://www.conventionalcommits.org):

| Message | Example | Next version after 0.1.0 |
|---|---|---|
| `feat` | `feat(tas): add the order 15.12` | 0.2.0 |
| `perf`, `fix` | `perf(tas): leave level 12 after 270 frames` | 0.1.1 |

If a film does not look like the real game, or if a test fails, nothing is released.

The version is a tag of git. No commit is added to `main`.

The notes give the length of each film, in minutes and in pictures, and when its run was created. A run is created when its libTAS movie last changes. The name of each file says it too: `speedrun_v0.15.0_2027-01-02_11h20.mp4` is the speedrun in version 0.15.0, created on 2 January 2027 at 11:20, Paris time.

## Look at the films before the release

Each push on another branch makes the films too. Open its run in the [Actions tab](https://github.com/cmnemoi/hammerfest-tas-ai/actions) and download `film-speedrun`, `film-speedrun_rng`, `film-speedrun_any`, `film-order_15.11.1`, `film-order_82.1`, `film-order_82.2`, `film-order_82.3`, `film-order_54.6`, `film-order_54.12.1G.8`, `film-cenotaphe_de_byakuren` or `film-grotte_des_heros`.

GitHub makes a film again only when one of the files of its run changes: the route, the libTAS movie or the text of the keys. A new version of libTAS makes them all again. Otherwise it takes the film from its cache, which forgets what nobody used for 7 days. A branch can read the cache of `main`, and `main` cannot read the one of a branch: the first push on `main` makes the new films once more.

## Make all the films again

A change of the filming script or of Ruffle can change the look of the films while the runs stay the same. GitHub does not see it. Add 1 to the number in `video/look-of-the-films.txt`, in the same commit: GitHub then makes each film again, and releases them from `main`.

## Add a run

1. Put its route in `tas/`, with its libTAS movie.
2. Add it to `RUNS` in `tas/play.py`.
3. Add it to the matrix of the job `build` in `.github/workflows/ci-cd.yaml`. A test fails if you forget.
