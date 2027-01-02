# Change the keys of a run by hand

You need `mise run setup`. Each run has its keys in a text: `tas/order_15.11.1.txt`, `tas/order_82.1.txt`, `tas/order_82.2.txt`, `tas/order_82.3.txt`, `tas/order_54.6.txt`, `tas/order_54.12.1G.8.txt`, `tas/cenotaphe_de_byakuren.txt`, `tas/grotte_des_heros.txt`, `tas/route.txt` for the speedrun, and `tas/route_rng.txt` for the speedrun with objects. [What each part means](commands-and-files.md#texts-of-the-keys).

## Change an order

1. Open `tas/order_15.11.1.txt`. Change, add or remove lines. A new line only needs a number of frames and the keys:

   ```
   8 Left+Bomb
   ```

   Do not count the frames again: the first two columns are not read.

2. Ask the real game:

   ```console
   mise run inputs:apply order_15.11.1
   ```

If the order is still done, the command changes `tas/order_15.11.1.json`, then writes the text again with the right frames. Otherwise it says what went wrong, and the route stays as it was. Your text stays too: correct it and try again.

The command does not ask for a quicker run. Look at the frame of the crystal that it prints.

## Change a level of the speedrun

One more bomb, or one frame less, changes the dice: the keys of the next levels no longer work. So:

1. In `tas/route.txt`, change your level and remove all the levels after it.
2. Run `mise run inputs:apply speedrun`.
3. [Search the next levels again](find-a-route.md#for-the-speedrun).

For the speedrun with objects, do the same with `tas/route_rng.txt` and `speedrun_rng`. For the one through Diffiland, with `tas/route_any.txt` and `speedrun_any`.

## Then

[Film the new run](film-a-run.md). To go back to the keys of the route, run `mise run inputs` with the name of the run.
