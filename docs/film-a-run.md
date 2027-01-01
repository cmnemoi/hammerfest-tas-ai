# Film a run with its sound

You need `mise run setup`, and these programs:

- [libTAS 1.4.8](https://github.com/clementgallet/libTAS/releases/tag/v1.4.8)
- `ffmpeg` and `Xvfb`
- the libraries GTK 2 and XTest, [for the Flash Player of Adobe](check-in-flash-player.md)
- the font DejaVu Sans, for the order 82.3
- a Vulkan driver. On Debian and Ubuntu, `mesa-vulkan-drivers` works without a graphics card.

Then film one or several runs:

```console
mise run film speedrun speedrun_rng order_15.11.1 order_82.1 order_82.2 order_82.3 order_54.6 order_54.12.1G.8
```

For each run, `build/films/` receives the film (`.mp4`), the libTAS movie (`.ltm`) and the [text of the keys](commands-and-files.md#texts-of-the-keys) (`.txt`). The command also writes the movie and the text next to the route, in `tas/`: commit them with the route.

libTAS plays the run on a screen that you do not see and records each frame. Run one command at a time: a second libTAS on the same computer waits forever. The film starts after the menu. It has the sound effects, without the music, as in the presets of `hammerfest-tas`.

The game or libTAS sometimes crashes. The command then shows the error and records the run once more. A second crash makes it fail.

While libTAS records, the command also plays the run twice, because libTAS reports no error when Igor dies on the way:

1. In Ruffle without a screen. The command fails if the run misses its goal.
2. In the Flash Player of Adobe, which gives 12 pictures. The command fails if the film stops looking like them.

Flash Player [plays long frames otherwise](how-it-works.md#ruffle-and-the-flash-player-of-adobe). So for the orders 82.1 and 82.3, Ruffle gives the pictures too.

## Film without libTAS

This films a run without sound, straight from the simulator:

```console
python video/film_run.py build/speedrun.mp4 speedrun
```
