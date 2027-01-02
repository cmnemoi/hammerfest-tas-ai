# How Le Cénotaphe de Byakuren is finished

[Le Cénotaphe de Byakuren](https://gitlab.com/eternalfest/games/cenotaphe) is a contrée about the black lamp, known as very hard. Igor has six bombs at once, and no life to lose. `mise run play cenotaphe_de_byakuren` plays it from the menu.

## Goal

Finish the contrée. The AI received no other hint than the shortcut: K and T at the first level lead straight to the hard rooms, past the levels that teach the black lamp. It watched no video of it. It read the files of the game, tried keys in a copy of it, then asked the real game.

Then the AI did it again with the option `boost` (« Tornade »), which makes Igor run 1.3 times as fast. This second run is the one below. It is 42 seconds shorter, and most of what is left is waiting: three rooms make Igor wait for a fixed time.

## What the black lamp allows

- A bomb dropped in the air sends Igor up again. It is a rule of the base game, and the explosion itself does not move him: his bombs are classic ones, without the option « Explosifs instables ».
- With six bombs at once, he climbs without any platform: he drops one as soon as he falls again, then steps to its other side.
- In the same way, bombs push a frozen enemy up.

## The route

`tas/cenotaphe_de_byakuren.json` holds the keys, with the option `boost`. In this file, the room 1 is the level 2, and so on. The frames go from the moment when Igor can move to his exit.

| Room | Frames | Without the boost | What Igor does |
|---|---|---|---|
| 1, the cherry | 326 | 403 | He goes over the wall, freezes the cherry from below, and a second bomb pushes her into the void. He falls after her. |
| 2, the strawberry | 705 | 1252 | He goes through the teleporters and the rays that throw him, comes back with black bombs, and kills the strawberry. |
| 3, the pineapple | 868 | 1505 | He freezes the pineapple, throws it up its column and over the wall, then passes between two spears and climbs to the other side. |
| 4, the teleporters | 337 | 515 | He climbs a shaft whose floor is made of spears, and jumps into the teleporter at the top. |
| 5, the last challenge | 7144 | 7256 | He must survive a countdown in a rain of meteors, with spears on the whole floor. He climbs above the screen, where the ball of fire cannot reach him. He dives before the end of the countdown, and reaches the floor when the spears go away. |
| 6, the free fall | 3523 | 3523 | Nothing: he falls, and the game tells him that he has succeeded. |
| 7, the end | 3526 | 3590 | He waits beside the place of the last portal, and jumps into it as soon as it opens. The game ends there. |

In the room 5, the contrée swaps left and right at frame 3566. The keys after it are swapped too.

## How it was found

| Room | Search |
|---|---|
| 1 to 4 | The fast game tries many keys at each step, and keeps the situations that are the closest to the goal of the moment. |
| 3 | For each situation, the search first lets the bombs explode, to see where they will push the pineapple. |
| 2, 4 | For each situation, it also plays a simple reflex: drop a bomb as soon as Igor falls, then walk to the other side. What counts is how high this takes him. |
| 5 | The same reflex keeps Igor in the air. A search then finds the dive. |
| 6, 7 | A few tries in the real game were enough. |

The fast game first had to learn the rules of the contrée. It plays the rooms 1 to 4 exactly like the real one, and the flight of the room 5 too.

## What is not known

These programs are not in the repository: they were written for these rooms only.

The rooms 1 to 4 can still be quicker: a search like this one does not try everything. The waits cannot. The countdown of the room 5 lasts about 7,135 frames, the free fall and the last portal 3,500 frames each, whatever Igor does. He cannot pass the spears of the room 5 before its end: a fall quick enough to cross them does not exist here.
