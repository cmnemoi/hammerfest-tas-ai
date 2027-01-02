# How it works

```mermaid
flowchart LR
  E[State of the real game<br>when Igor enters a level] --> F
  F[Fast game in Rust<br>thousands of games per second] -->|quickest routes| R[Real game in Ruffle<br>without a screen]
  R -->|the best one it confirms| E
  R -->|a difference| F
```

## Two copies of the game

The real game is a Flash program. We run it in [Ruffle](https://ruffle.rs), patched to work without a screen and to come back to an earlier moment: each savestate is a copy of the process. It is exact, and too slow to try millions of games.

So we wrote the rules again in Rust, in `fast-game/`. This copy plays thousands of games per second, but we can get a rule wrong. The tests compare it with recordings of the real game, frame by frame: the places, the speeds, and the state of the dice. When the copy meets a rule that we have not written, it stops there, and the search drops that game.

### The rules of each contrée

A contrée can have rules that the official game does not have. They are apart from the others, in `fast-game/src/contrees/`: one file per contrée. It says:

- which bugs of the first version of the game it corrects: each game has its own list, in a file named `BugFix`. The official game corrects them all in its deluxe mode, « La Grotte des Héros » only some of them;
- which actions of its scripts are only there to be seen;
- which actions change how Igor plays, and are not written yet.

The fast game refuses a level whose script does something that it does not know. So a new contrée needs a new file and a line in `fast-game/src/contrees.rs`. The rules of the other contrées do not move.

The real game has the last word. A route is kept if the real game leaves the level at the frame that the search announced.

## Why the dice matter

Enemies move at random, and the game draws each number from the same dice. One more bomb rolls the dice more times, and the enemies then act differently. The state of the dice is part of the entrance of a level, so a quicker route in level 12 changes the luck of level 13, and level 13 has to be searched again.

The seed comes from the clock, at the first roll. This is why a libTAS movie needs its own clock. Ruffle takes 100 ms to load the game, so the clock starts 100 ms before the seed.

## How the fast game searches a level

An exploration plays a few games side by side. It tries keys in each of them, holds them for 6 to 16 frames, then keeps the most promising games. To judge a game, it also looks at what happens next if Igor waits for 57 frames.

These guesses are often wrong: two explorations from the same place rarely end at the same frame. So many small explorations find more than a few large ones, and the best of them become the start of the next ones:

- **Lineages:** each new beginning starts a lineage, with one route. The quickest lineages get most of the work.
- **Explorations:** most of them start from the middle of a route, at a random frame. They keep 2 to 64 games, and each size gets about as much time as the others.
- **New beginnings:** 5 tasks out of 100 start again from the entrance, in case the first idea was a bad one.
- **Polishing:** 5 tasks out of 100 change a few frames of a route at random, 200 times, and keep what is not slower.

The search chooses 64 tasks at once, plays them on all the cores, then learns from them. So the same seed always gives the same routes, whatever the number of cores.

## How the fast game finishes a hard level

In a hard level, the last fruits may be so hard to reach that no exploration ever kills them all. So the search hunts one fruit after the other:

- **Steps:** it keeps the best beginnings for each number of fruits left. It goes on from them until another fruit dies, more often from those that led to a quick death.
- **Explorations:** they keep 2 to 64 games, as in the search of a route. But they hold the keys for 2 to 16 frames, because some fruits only die by a quick dodge.
- **Errands:** Igor sometimes needs the bombs of a ray, or some bombs after he has lost his own. Each errand has its own search, that goes straight to the ray: the way matters less than what comes next.

It stops as soon as the fruits are all dead and Igor has left. The route is then long, because nothing has made it shorter yet.

A hunt that wants to be quick does not stop there. It goes through the level several times from the entrance, and only the quickest way out counts.

### Three styles of hunts

- **In crowds:** each of the 96 explorations from a step keeps 80 games and tries all the keys. A pass through the level takes 5 minutes or more on one core.
- **Thorough:** 96 explorations too, but of all sizes, and most of them are small.
- **Swift:** only 16 small explorations from a step, so many passes.

None is the best everywhere. This is the quickest way out of four hunts on levels of La Grotte des Héros, in frames. Each hunt had 2 to 8 minutes of computing time, about the same for all the styles on a level. "—" was not measured.

| Level | In crowds | Thorough | Swift |
|---|---|---|---|
| 0 | 939 | 1838 | None |
| 5 | — | 560 | 598 |
| 9 | — | 877 | None |
| 9, from another place | — | None | 654 |
| 13 | None | 1588 | 1402 |
| 14 | — | 1104 | 1353 |
| 17 | — | None | 2437 |

So [the command that finishes a contrée](finish-a-hard-contree.md) runs all of them at the same time. One hunt alone leaves half of the cores idle: on the level 5, three of them took 36 seconds one after the other, and 21 seconds together.

## How Igor always finds an umbrella

Without the option `noeffect`, each level that is not a boss hides an object. It appears after 256 cycles, which is 320 frames. The game draws it with the dice, in the first frame of the level. Most objects help little. Three of them skip levels:

| Object | Levels skipped | Chance |
|---|---|---|
| Red umbrella | 1 | 3.3 % |
| Blue umbrella | 2 | 1.7 % |
| Green umbrella | 3 | 1.7 % |

Igor appears in the next level 16 frames after he takes one, instead of 66. So a green umbrella crosses three levels in 336 frames. Without objects, three levels take about 1280 frames.

The dice that Igor leaves in a level choose the object of the next one. He has 320 frames to wait, and each bomb or each move that disturbs an enemy changes the dice. The search plays thousands of ways to wait, and keeps one after which the next level hides a green umbrella. The seed of the run does the same for level 10.

No umbrella goes past a boss, and the levels of the bosses hide nothing. Igor plays them as in the other speedrun. There, luck decides the time: the level before a boss can be left with many different dice at the same frame. The chain has a quick look at the boss with 60 of them, and searches the best ones for longer.

## How unstable explosives skip 76 levels

With the option « Explosifs instables » (`bombexpert`), the bombs of Igor throw him. One of them can throw him through a ceiling.

A bomb opens the portal of level 6, which leads to a bonus room. The room is a closed box. But a bomb can throw Igor through its ceiling. He then falls outside its walls, out of the screen, as if he left the level by the bottom. Below the room there is an empty level, then Diffiland. The last level of Diffiland has a portal to level 83. So the run plays the levels 0, 1, 2, 5 and 6, then the bonus room (6.0), the empty level (6.1) and Diffiland (82.0 to 82.4), and goes on from level 83.

A bomb can also leave Igor knocked. He then obeys no key for up to 100 frames, even in the next level: the entrance of a level tells how long.

## How one death empties a level

With the option « Ninjutsu » (`ninja`), the dice give a skull to one enemy, and hearts to some of the others. Once Igor kills the one with the skull, all the others vanish. If he kills one with a heart, he dies, even with a shield. An enemy that is alone gets no mark, and neither do spears and saws.

So a fight is much shorter: level 89 takes 75 frames instead of 202 in the speedrun without objects. To take an umbrella, Igor waits for 320 frames. That is still the quickest way through three levels, but to leave a single level it is quicker to fight.

## How Igor fights Tuberculoz

The boss of level 101 has ten lives for Igor. It loses one each time a frozen orange slides into it, then nothing can hurt it for 120 frames. So a perfect fight hurts it again every 120 frames.

The oranges come out of the bombs of the boss. It throws two of them when the dice say so, where the dice say so, and only if fewer than three oranges are left. The quickest wound comes from a bomb that Igor leaves next to one of these: the orange is frozen and pushed as soon as it is born. A wound also stops the attack that the boss was preparing.

The search climbs the fight one wound after the other. It keeps the 200 best ways to give each wound, and starts again from them to give the next one. Each pass does all of this again, and goes back more often to the ways that led to a quick next wound. At the same frame, a way that leaves oranges for later is better.

Igor changes the dice each time he drops a bomb. So no luck is needed at the entrance, and every run of level 101 can use this search.

## The letters of CRISTAL

A level gives a letter of CRISTAL every 10 seconds, as long as it has enemies. When Igor has the seven different letters, all the enemies disappear at once. So the seventh letter ends a long level early. This does not work on Tuberculoz.

The dice choose the letters that a level may give, when Igor enters it: one letter, or more after a combo. Then they choose the letter and its place when it falls. So Igor needs luck to get a letter that he does not have yet, close to him.

Most levels of the speedrun end before the 10 seconds. Only about fifteen long levels can give a letter, and each of the first six letters costs frames. The seventh one must gain more than that. This is why a run can complete the word once, and not at every level.

Where the search is not asked for a letter, it refuses the routes that complete the word. Otherwise the last letter would end a level of medium length, and the longest level would take all its time.

## What the search minimises

A level ends when Igor crosses the bottom of the screen, one frame after the last enemy at the earliest. For the speedrun, the search looks for the earliest exit.

The quickest way out of a level is not always the best for the run. Igor keeps his column from one level to the next, and a level can be longer from one column than from another. So the chain can also change the last 40 frames of a route, to make Igor leave elsewhere. The fast game tries these ends in a few milliseconds, the real game confirms some of them, and the next level is searched from each. The chain keeps the shortest total.

An order has another goal: the enemies must die in the order in which they appear, and Igor must then take the crystal. Each order has its own strategy: see how the orders [15.11.1](order-15.11.1.md), [82.1](order-82.1.md), [82.2](order-82.2.md), [82.3](order-82.3.md), [54.6](order-54.6.md) and [54.12.1G.8](order-54.12.1G.8.md) are done.

## How a shortcut keeps the rest of the run

A level left one frame sooner usually leaves other dice, and the rest of the run is lost. A new search of all the next levels takes hours.

A shortcut is a quicker way through a level that leaves the same dice. Igor also leaves close enough to the same place for the recorded keys of the next levels to work. They bring him back to the recorded run one or two levels later, and nothing changes after that.

Chance alone seldom gives the same dice. But each roll leads from one state of the dice to the next one, in an order that never changes. So the search counts how many rolls are missing. It changes the keys at random, a few frames at a time. It first looks for a quicker way out, then comes closer to the right number of rolls and to the right place. Most of its changes are near the end of the level, where the enemies are dead: a jump or a bomb there only adds some rolls.

The fast game does all of this alone. It knows what a level gives to the next one, so it plays the next levels with their recorded keys to see whether they still work. The real game plays the whole run once, at the end. It sometimes refuses a shortcut, because the fast game is not perfect away from the recorded keys. The last shortcut before the place where the run breaks is then given up, and the real game plays again. When nothing tells that place, each half of the shortcuts is tried on its own.

An order, or the last level of a run, has nothing after it: any quicker way is then a good one.

## How the search for shortcuts chooses its levels

Most levels of a good run have no quicker way out near the recorded keys. A few levels give nearly all the shortcuts, and they give several in a row. So the search does not treat them alike:

- **A first look:** each level gets one search before any level gets a second one.
- **Close exits:** some levels have a quicker exit that misses the good dice by a few rolls only. The closer it comes, the more searches the level gets.
- **Shortcuts:** a level that has just given one is searched again at once, from the shorter keys.
- **All the others:** they still get a search from time to time, because some shortcuts come without any sign.

The search works in rounds of 64 searches, and learns after each of them. No level gets more than a quarter of a round. The same seed always gives the same shortcuts, whatever the number of cores.

## The settings of the libTAS movies

libTAS advances the clock when the game draws a frame. Ruffle sometimes waits for the clock before it draws, and both would wait forever. The movies turn on the tracking of `clock_gettime() monotonic`: the clock then advances after 2000 calls.

Some frames of the order 82.1 last 500 ms. Each frame of its movie then says how long it lasts. Ruffle plays a frame of the game each time that 25 ms have passed, so it plays several of them after a long one, and five at most. The clock of the game stands still between these frames.

Two frames of the order 82.3 last days. libTAS usually repeats the picture of a long frame for as long as it lasts, which would fill the disk. For this run, it records one picture per frame. We then hold the picture of the wait for 5 seconds, and draw a counter on it.

The box in the settings of libTAS writes 100 instead of 2000. That is too few. On a busy computer, Ruffle can ask for the time more than 100 times in one frame while it waits. The clock then advances by 1 ms at random frames, and the same movie does not always play the same.

The movies wait 600 frames in the menu, because the game downloads its files on other threads, at a speed that libTAS does not control. The same goes for the click on Play: the server must answer before the next frame, or the whole run is one frame late. When we film, a script makes libTAS wait for it.
