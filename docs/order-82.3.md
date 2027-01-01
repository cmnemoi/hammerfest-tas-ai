# How the order 82.3 is done

The level comes from [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres). Inside the game, it is level 47 of the contrée. `mise run play order_82.3` plays it from the menu.

This order was thought impossible, and we thought so too. It can be done: the clock of the game goes back to zero after 50 days, and two litchis then fall through the floor.

## Goal

Kill two pears, two kiwis, a pear, then the litchis that start at (13, 22) and (5, 7). The big crystal is then worth 122,500 points.

Places are in tiles, from the top left corner. The rules that put the level back to its beginning are those of [the order 15.11.1](order-15.11.1.md#goal).

## Why it looks impossible

- A litchi must die with its shell, so it must fall out of the level.
- Nothing falls out of this level. A wall closes each side, up to the top of the screen and above. The floor of row 23 joins them, without a hole.
- We tried billions of random moves of a litchi, at each speed that the game can have. None left the level.

All this stays true while the time of the game goes forward.

## How a litchi goes through the floor

The game measures the time between two frames, and moves everything further when it is slow. We call this measure the speed of the game: 0.8 as usual. The game keeps it under 2.8, but sets no lower limit.

The clock that gives the time is a number of milliseconds on 32 bits. After 4,294,967,296 ms, which are 49 days and 17 hours, it starts again from 0. The time between two frames is then negative, and so is the speed of the game. It comes back to 0.8 little by little.

When the speed is negative, everything moves backwards. A litchi that a bomb throws up goes down. The game looks for a floor only under what falls by its own speed, and this litchi has the speed of something that rises. So it goes through the floor, and dies with its shell.

The map does the rest. Opened with C, it stops the level but not the measure of the time. Igor can wait there for 50 days while nobody moves.

## The route

`tas/order_82.3.json` holds the keys and the long frames, with the options `boost` and `insight`. Frames are counted from the moment the level becomes playable. The ones where the map is open count too.

| Frame | What happens |
|---|---|
| 439 | The first pear dies. |
| 672 | The second pear dies. |
| 719 | One bomb kills both kiwis and the last pear. |
| 1009 | Both litchis stand on the floor of row 23. A black bomb throws them up. |
| 1010 | The map opens before they leave the floor. |
| 1011 | A frame of 6 hours and 46 minutes. |
| 1016 | A frame of 49 days and 13 hours. The clock goes back to 0 during this one. |
| 1192 | The speed of the game is back to about -2. The map closes. |
| 1195 | Both litchis have gone through the floor, and die in the right order. |
| 1305 | Igor takes the crystal: 122,500 points. |

One wait of 49 days and 17 hours is enough for the game. The movie needs two frames because of libTAS: it prepares the sound of each frame, and its count overflows for most frames of this length. It survives these two.

The film does not hide the wait, but makes it shorter. The picture stands still for 5 seconds, while a counter goes up to 49 days and 19 hours, with the words "attente accélérée". The movie is the proof: `tas/order_82.3.ltm` holds the exact length of each frame, and anyone can [play it again](play-in-libtas.md).

## Is it fair?

The keys alone open and close the map, and the game runs without any special option. But the page must stay open for 50 days.

The moment does not need the precision of a TAS. We played a single wait, then the usual frames of 25 ms, and closed the map at 16 moments between 6.3 and 7.4 seconds after the clock went back to 0. The litchis died in order 14 times. So a player could do it, with a lot of patience. Each community has to decide.

## What is not known

- Nobody waited for 50 real days: the clock jumps, in the simulator and in libTAS.
- The Flash Player of Adobe [does not play this route](how-it-works.md#ruffle-and-the-flash-player-of-adobe). Its clock does not go back to 0: it becomes negative, after 24.9 days. With a shorter wait, both litchis died in order there too, but Igor did not take the crystal. We did not look for the right keys.
- The route was made to succeed, not to be quick.
- The search for this route is not in the project.
