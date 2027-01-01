# How the order 82.1 is done

The level comes from [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres). Inside the game, it is level 41 of dimension 1. `mise run play order_82.1` plays it from the menu.

The menu of the contrée shows this order in red, the colour of the impossible ones. It can be done: an enemy goes through a wall while the map opens and closes.

## Goal

Kill the litchis that start at (15, 20) and (2, 17), then the small apricots that start at (0, 8), (7, 12) and (14, 13). The big crystal is then worth 62,500 points.

Places are in tiles, from the top left corner. The rules that put the level back to its beginning are those of [the order 15.11.1](order-15.11.1.md#goal).

## Why it looks impossible

- A litchi must die with its shell, so it must fall out of the level. The hole in reach is at the bottom left, at (1, 24) and (2, 24).
- This hole belongs to a closed room. The litchis can jump down into it, but they never walk into the hole by themselves.
- A bomb of Igor takes the shell off. Only a block of ice can push a litchi into the hole.
- So the room needs an enemy that can be frozen: one of the apricots.
- An apricot does not jump down. The way down to the room is a stack of blocks, from (6, 16) to (6, 18), and an apricot that climbs always passes above it.

An apricot rises 41 pixels at least when the game runs as usual. Below 40 pixels, it enters the stack from its side, and falls through it.

## How an apricot goes through the wall

The game measures the time between two frames, and moves everything further when it is slow. This measure is smoothed: it follows the last frames little by little. We call it the speed of the game: 0.8 as usual, 2.8 at most.

Two details make it a tool:

- The map, opened with C, stops the level but not the measure. So the speed can change while nobody moves.
- When two frames are half a second apart or more, the game does not trust the time and keeps the measure.

Ruffle plays a frame every 25 ms. After a long one it is late, and plays five frames at once: the last four last 0 ms for the game.

| While the map is open | What it does to the speed of the game |
|---|---|
| A frame of 500 ms | Ignored. The four next ones slow the game down by 19% |
| A frame of 499 ms | The game gets faster, up to 2.8 |

The apricot (7, 12) jumps. The map opens before the first two frames of this jump, and the first three play at 0.7, 0.2 and 0.2. It then opens twice more, and the next frames play at 2 and above. The steps become long in the middle of the jump, so the jump is cut short: 39.9 pixels. The apricot touches the side of the stack, enters it, and falls into the room.

The speed then comes back to 0.8 by itself.

Players already knew a part of this: holding C and D opens and closes the map at each frame, which slows the game down.

## The route

`tas/order_82.1.json` holds the keys and the long frames, with the options `boost` and `insight`. Frames are counted from the moment the level becomes playable. The ones where the map is open count too.

| Frame | What happens |
|---|---|
| 26-52 | The map opens, and makes the game quicker. The apricot (7, 12) then jumps from the right place. |
| 75-242 | The map opens four times. The apricot jumps, and enters the wall. |
| 257 | It lands in the room at the bottom left. |
| 340 | The litchi (2, 17) jumps down into the room. |
| 765 | The litchi (15, 20) jumps down too. |
| 867 | A bomb freezes the apricot of the room, and throws it on both litchis. |
| 925 | The litchi (15, 20) slides into the hole with its shell, and dies. |
| 1251 | The same apricot, frozen again, knocks the other litchi. |
| 1357 | This litchi falls into the hole too. |
| 1616 | At the right, the apricot (14, 13) in ice hits the apricot (0, 8), and kills it. |
| 1734 | A bomb has thrown the apricot of the room into the hole. |
| 1887 | A bomb throws the last apricot on the spears at (7, 11). |
| 1948 | Igor takes the crystal: 62,500 points. |

After frame 242, the map stays closed and each frame lasts 25 ms.

## Is it fair?

Ruffle plays the game at its own 40 frames per second, without any special option. The keys alone open the map. But 37 frames must last about half a second, to the millisecond. A slow computer makes such frames, and a player cannot choose them. Each community has to decide.

## What is not known

- The Flash Player of Adobe [does not play this route](how-it-works.md#ruffle-and-the-flash-player-of-adobe): it does not catch up after a long frame. We do not know if the order can be done there.
- The route was made to succeed, not to be quick. A quicker one must exist.
- We do not know if the way through the wall can work without long frames.
- The search for this route is not in the project. It needs a fast game where the map can open.
