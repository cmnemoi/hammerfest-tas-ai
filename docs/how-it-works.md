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

The real game has the last word. A route is kept if the real game leaves the level at the frame that the search announced.

## Ruffle and the Flash Player of Adobe

The game was made for the Flash Player of Adobe, and Ruffle only imitates it. We cannot search with the player of Adobe, because it cannot come back to an earlier moment. But it can check a finished run.

A small library, `simulator/flash/driver.c`, enters the player. It gives the keys and the time of each frame. We then compare the dice with those of Ruffle after each frame. Nearly everything that moves rolls the dice, so two games that end with the same dice are the same game.

The films are checked with the same player. Ruffle plays them in libTAS, and we compare 12 of their pictures with Flash Player. Ruffle does not draw the glow of a light, so one picture can be darker than it should. A run that went wrong does more: it shows something where the game shows nothing, or stays different.

Six of the eight runs are the same in both players. The two others use frames that are not 25 ms long:

- After a long frame, Ruffle catches up and plays up to five frames at once. Flash Player plays one. The order 82.1 needs these five frames.
- The clock of the game goes back to 0 after 49.7 days in Ruffle. In Flash Player, it becomes negative after 24.9 days. The order 82.3 needs this jump, so its wait would be shorter there.

The seed is not the same either. Ruffle takes it from the date, in microseconds. Flash Player takes the milliseconds since its launch. The library gives the seed of the run to Flash Player, which would need 42 days to reach the one of the speedrun. So a run that is the same in both players shows that Ruffle plays the game well. It does not show that a player could get these dice at home.

## Why the dice matter

Enemies move at random, and the game draws each number from the same dice. One more bomb rolls the dice more times, and the enemies then act differently. The state of the dice is part of the entrance of a level, so a quicker route in level 12 changes the luck of level 13, and level 13 has to be searched again.

The seed comes from the clock, at the first roll. This is why a libTAS movie needs its own clock. Ruffle takes 100 ms to load the game, so the clock starts 100 ms before the seed.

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

## How Igor fights Tuberculoz

The boss of level 101 has ten lives for Igor. It loses one each time a frozen orange slides into it, then nothing can hurt it for 120 frames. So a perfect fight hurts it again every 120 frames.

The oranges come out of the bombs of the boss. It throws two of them when the dice say so, where the dice say so, and only if fewer than three oranges are left. The quickest wound comes from a bomb that Igor leaves next to one of these: the orange is frozen and pushed as soon as it is born. A wound also stops the attack that the boss was preparing.

The search climbs the fight one wound after the other. It keeps the 200 best ways to give each wound, and starts again from them to give the next one. Each pass does all of this again, and goes back more often to the ways that led to a quick next wound. At the same frame, a way that leaves oranges for later is better.

Igor changes the dice each time he drops a bomb. So no luck is needed at the entrance, and every run of level 101 can use this search.

## What the search minimises

A level ends when Igor crosses the bottom of the screen, one frame after the last enemy at the earliest. For the speedrun, the search looks for the earliest exit.

The quickest way out of a level is not always the best for the run. Igor keeps his column from one level to the next, and a level can be longer from one column than from another. So the chain can also change the last 40 frames of a route, to make Igor leave elsewhere. The fast game tries these ends in a few milliseconds, the real game confirms some of them, and the next level is searched from each. The chain keeps the shortest total.

An order has another goal: the enemies must die in the order in which they appear, and Igor must then take the crystal. Each order has its own strategy: see how the orders [15.11.1](order-15.11.1.md), [82.1](order-82.1.md), [82.2](order-82.2.md), [82.3](order-82.3.md), [54.6](order-54.6.md) and [54.12.1G.8](order-54.12.1G.8.md) are done.

## The settings of the libTAS movies

libTAS advances the clock when the game draws a frame. Ruffle sometimes waits for the clock before it draws, and both would wait forever. The movies turn on the tracking of `clock_gettime() monotonic`: the clock then advances after 2000 calls.

Some frames of the order 82.1 last 500 ms. Each frame of its movie then says how long it lasts. Ruffle plays a frame of the game each time that 25 ms have passed, so it plays several of them after a long one, and five at most. The clock of the game stands still between these frames.

Two frames of the order 82.3 last days. libTAS usually repeats the picture of a long frame for as long as it lasts, which would fill the disk. For this run, it records one picture per frame. We then hold the picture of the wait for 5 seconds, and draw a counter on it.

The box in the settings of libTAS writes 100 instead of 2000. That is too few. On a busy computer, Ruffle can ask for the time more than 100 times in one frame while it waits. The clock then advances by 1 ms at random frames, and the same movie does not always play the same.

The movies wait 600 frames in the menu, because the game downloads its files on other threads, at a speed that libTAS does not control. The same goes for the click on Play: the server must answer before the next frame, or the whole run is one frame late. When we film, a script makes libTAS wait for it.
