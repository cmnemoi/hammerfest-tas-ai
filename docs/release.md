# Release the films

Push a route and its libTAS movie to `main`. GitHub does the rest: it plays each run in the real game, films it, then creates a release with the films and the movies.

A release needs two things:

- The commit changes a movie of `tas/`, or `video/film_with_sound.py`. A change of the search alone releases nothing.
- Its message starts with one of these words, as in [Conventional Commits](https://www.conventionalcommits.org):

| Message | Example | Next version after 0.1.0 |
|---|---|---|
| `feat` | `feat(tas): add the order 15.12` | 0.2.0 |
| `perf`, `fix` | `perf(tas): leave level 12 after 270 frames` | 0.1.1 |

If a film does not look like the real game, or if a test fails, nothing is released.

The version is a tag of git. No commit is added to `main`.

## Look at the films before the release

Each push on another branch makes the films too. Open its run in the [Actions tab](https://github.com/cmnemoi/hammerfest-tas-ai/actions) and download `film-speedrun` or `film-order`.
