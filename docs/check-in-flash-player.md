# Check a run in the Flash Player of Adobe

Do this once a route is finished: Ruffle only imitates Flash Player, and the two can play a run differently.

You need Linux on a 64-bit Intel or AMD processor, `mise run setup`, and these programs:

- `Xvfb`
- the libraries GTK 2 and XTest. On Debian and Ubuntu, they are `libgtk2.0-0` and `libxtst6`. On Ubuntu 24.04, the first one is `libgtk2.0-0t64`.

Then check one or several runs:

```console
mise run play:flash speedrun order_54.6
```

The first time, the command downloads the last Flash Player for Linux from Adobe, and puts it in `build/`.

An order takes about a minute, and the speedrun about 8 minutes. For each run, you see one of these answers:

| Answer | What to do |
|---|---|
| `plays the same game as Ruffle` | Nothing: the run is right. |
| `plays the same game as Ruffle, but rolls the dice at another moment at the frames...` | Nothing: the dice are the same again just after these frames, and until the end. |
| `plays another game, the dice are not the same from frame N on` | Look at the keys and at the length of the frames just before the frame N. The command fails. |

The orders 82.1 and 82.3 give the last answer. [Why Ruffle and Flash Player can differ](how-it-works.md#ruffle-and-the-flash-player-of-adobe) tells more.
