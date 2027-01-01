# Coeff 5 à la demande

A tool for [Hammerfest](https://eternalfest.net). It tells a player what to do, one step at a time, so that an object of coefficient 5 or 6 appears. The player needs no mod: they only tell what they see.

## Open it on your computer

You need Node 22. There is nothing to install.

```bash
npm start
```

Then open <http://localhost:8000>.

## Put it online

The server has no dependency. It sends the page, and asks Eternalfest for the profile of a player: a browser does not let the page do it. `HOST` and `PORT` tell where it listens. Put a proxy with HTTPS in front of it.

```bash
docker build --tag hammerfest-coeff-5 .
```

```bash
docker run --publish 8000:8000 hammerfest-coeff-5
```

The folder `site/` also works alone, on any host of static files. The player must then paste their profile page, because nothing can follow its link.

## Test it

```bash
npm test
```

## Find your way in the code

| Folder | What it has | What it may import |
|---|---|---|
| `site/domain/` | The dice, the levels, the quests and the choice of a route. Only calculations | Nothing |
| `site/application/` | The game that the tool follows, and the reading of a profile. It receives the memory, the search and the source of profiles | `domain` |
| `site/adapters/` | These three, with a browser | `application`, `domain` |
| `site/page/` | The cards and the screen. `main.js` puts everything together | `application`, `domain` |
| `server/` | The small server | Nothing |

`tests/architecture.test.js` checks these imports.

- To add a step, add its card in `site/page/cards.js`.
- To add something that rolls the dice, add its cost in `site/domain/costs.js`.
- `site/domain/catalogue.js` comes from the files of the game. `write_catalogue.py` writes it.
