# What rolls the dice

The game has one generator of random numbers. Each event below makes it roll. We measured all of them in the real game played by Ruffle, at 40 frames per second, in levels 2 to 8.

We checked levels 2 to 5 in Flash Player 32 too. It has the same dice. The entries, the letters, the stars and the deaths roll them as many times.

## Without details and without shaking

| Event | Rolls |
|---|---|
| Entry in a level | 5, and 2 per enemy |
| A letter falls, every 10 seconds | 3 |
| The effect object, from the 8th to the 16th second | 1 or 5 per frame, about 640 in all |
| The points object | 0 |
| A white bomb explodes | 1 |
| A blue bomb explodes, after the blue ray of level 6 | 0 |
| A bomb lifts an enemy that it freezes | 0 |
| A frozen enemy lands on a platform, even the one it stood on | 1 |
| A frozen enemy kills another one | 1 |
| An enemy dies at the bottom of the level | 50, even without shaking |
| Igor stands still for 8 seconds | 1 |
| Igor falls out of a level that is not clear | 1 |
| The fireball arrives | 0 |
| Igor dies while the fireball is there | 159, or 4 more or less per frame when the computer is slow |
| Igor walks or jumps | 0 |
| A cherry or an orange | 0 |
| An apple | at least 1 per frame |

Once a level is clear, no letter falls any more. Only bombs roll the dice then.

With two bombs at once, 30 of them explode in 25 seconds. The quest "Les constellations" gives the second bomb. Without it, a bomb takes about 1.6 seconds, from its fuse of 1.4 seconds. The tool counts on 1 and 1.7 seconds, because a person is a little slower than a robot.

## What a frozen enemy rolls

A bomb lifts the enemy that it freezes by 8 pixels, for 9 frames. What happens next makes the difference. We counted the rolls frame by frame in level 2:

- The enemy comes back on its platform, slides, then falls out of the level: 1 for the bomb, 1 for the platform and 50 for the death, so 52.
- The enemy flies over the edge before it comes back: 1 and 50, so 51. A bomb close to it can throw it 7 tiles away in these 9 frames.

## What a death changes

We let the fireball kill Igor in levels 2 to 6 of the real game, eight times. Each death rolled the dice 159 times in 40 frames. The fireball then starts its minute again. The letters keep their rhythm of 10 seconds, as long as an enemy is alive. Each one stays 8 seconds, so there is none on the screen for 2 seconds before the next one. No object comes back.

## How fast the fireball is

The fireball comes after 60 seconds with 3 lives, and after 52 with 6. It starts at 2.5 pixels per frame, and gains 0.125 every 4 seconds. Igor walks at 4.3, so it is as fast as he is after 58 seconds. It turns faster and faster too.

At 30 frames per second, an enemy that dies rolls 110 times instead of 50.

## With the other options

| Event | Rolls |
|---|---|
| A bomb explodes, with shaking | 55 |
| A bomb explodes, with details | 20, and more if Igor or an enemy falls |

## What an entry draws

The rolls of an entry come in this order:

1. The letter, among 50: C, R and A have 10 chances, Y has 6, S and T have 5, L has 4
2. The place of the effect object
3. The effect object
4. The place of the points object
5. The points object
6. For each enemy, its direction, then its target

An object of coefficient 1 has 2000 chances in the draw, 2 has 1000, 3 has 300, 4 has 100, 5 has 10 and 6 has 1. The quests of the player decide which objects are in the draw. Most quests add some. Others take some away: the signs of the zodiac leave the draw once "Les constellations" is done.

For an account with each quest done, one entry in 861 gives an effect of coefficient 5, and one in 15,068 gives an effect of coefficient 6.

## How many different letters a level has

A level has as many different letters as the most enemies that one bomb killed in the level before, according to [Hamm4all](https://hamm4all.net/rules/letters). When each bomb kills one enemy, all the letters of the next level are the same.

## Where a letter lands

The first roll is a row among 25, the second a column among 20. The letter then goes down to the first platform, and comes back from the top if there is none.

## The levels where we can count

Only these levels have no other enemy than cherries and oranges: 2, 3, 4, 5, 6, 10, 14, 16, 64 and 75. Levels 14 and 75 also have teleporters, which we did not measure.
