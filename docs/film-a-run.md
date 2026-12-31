# Film a run with its sound

You need `mise run setup`, and these programs:

- [libTAS 1.4.8](https://github.com/clementgallet/libTAS/releases/tag/v1.4.8)
- `ffmpeg` and `Xvfb`
- a Vulkan driver. On Debian and Ubuntu, `mesa-vulkan-drivers` works without a graphics card.

Then film the speedrun, the order, or both:

```console
mise run film speedrun order
```

For each run, the command writes the libTAS movie next to the route, then the film in `build/films/`. The order takes a minute, the speedrun two.

libTAS plays the run on a screen that you do not see and records each frame. The film starts after the menu. It has the sound effects, without the music, as in the presets of `hammerfest-tas`.

## Film without libTAS

This films a run without sound, straight from the simulator:

```console
python video/film_run.py build/run.mp4
python video/film_run.py build/order.mp4 --order
```
