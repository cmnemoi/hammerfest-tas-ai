# Choose the next rare object

This guide shows how to make an object of coefficient 5 appear before level 7, in a game that you play yourself. You need no mod: the tool only asks what you see.

The tool gives one order or asks one question at a time. Do what the card says, then click its large button. Use "Il s'est passé autre chose" only when something else happened.

## Prepare the game

1. In the options of the game, turn off the details and the shaking.
2. Check that the game runs at 40 frames per second. The key F shows it.
3. Open the tool with `mise run rng-manip`, on <http://localhost:8000>.
4. Choose what you look for. In games that we simulated, with the small mistakes of a player, about one game out of two gave an object of coefficient 5 or 6.
5. Give your profile: the tool does not start without it. On your profile page of Eternalfest, press Ctrl + A, then Ctrl + C. Come back to the tool and press Ctrl + V. You can also choose the page that you saved with Ctrl + S.

On <http://localhost:8000>, the link of the profile is enough. Elsewhere it is not: a browser does not let a page read another site.

The profile tells which quests are done. They decide which objects the same dice give. "Voir ou corriger" shows the quests, if you want to change one.

To answer, pause the game with the key P. The pause never rolls the dice.

## Show what you see at levels 2 and 3

1. Keep moving, throw no bomb, and do not take the objects. In level 3, leave the place where Igor arrives: the second object appears there.
2. Touch the picture of each object, the name of the letter, and the place where each letter lands, to the nearest tile. All the letters of a level have the same name, so one name is enough.
3. Wait for the letter of 20 seconds, then kill the enemy. Count all your bombs since you entered the level, with those that hit the enemy.
   If the card asks for it, count each time the frozen enemy rests on a platform, even for an instant before it slides. An enemy that flies straight into the void counts for 0.
4. Go to level 3 and do the same. The tool then searches among the 2,147,483,647 states of the dice while you play.
5. When the card asks where a letter lands, click near it. A few tiles away is good enough.

The exact places are hard to read. To tell only the names at level 2, untick "Montrer aussi où tombent les premières lettres" before the game. The tool then finds the dice a little later.

## Follow the orders

1. Explode the number of bombs that the tool gives, then leave. This number is exact, and never more than 20. After each group of ten, pause the game and tick it, so that you never count farther than ten.
2. If you exploded another number, say it with the link under the button. The tool finds another route.
3. When the card says "Regarde : ton objet arrive", the object must appear in this level.

The tool prefers a long series of bombs here to an object in a later level. When the card warns about the fireball, dodge it until the end of the series. That lasts 25 seconds at most.

In level 6, do not go through the blue ray at the bottom left. Igor then throws blue bombs, and they never roll the dice.

## Lose a life to stay longer

The fireball ends a series of bombs after about a minute. When Igor dies, it goes away for another minute, and you stay in the same level. So the card sometimes asks you to let it kill you. It does so only when an object is within reach that way.

1. Keep the enemy alive, and explode about as many bombs as the card says, far from the enemy. The groups of ten help you. A few bombs more or less do not matter, because the next letter corrects the count. Without an enemy, no letter falls.
2. Let the fireball kill Igor. Click "C'est fait, la boule de feu m'a tué".
3. If a letter is already there when Igor comes back, ignore it. It disappears, and a new one appears 2 seconds later. Show where this one lands, and the next one if the card asks for it. The tool then knows the dice again.
4. Kill the enemy, and explode the last bombs.

Before the game, "Vies que tu veux bien perdre" sets how many lives the tool can ask for. By default, it is all the lives that your quests give you, 6 at most: no game goes far enough to miss them. With 0, it never asks. The tool never asks for more than 4 deaths in the same level, because each one is a minute of waiting. In the games that we simulated, six lives gave at least five times as many objects as none.

## If something goes wrong

- "Retour" takes back your last answer. Use it after a wrong click.
- If you lost count, choose "J'ai perdu le compte". The tool finds the dice again in the next levels.
- Kill the enemies one at a time. Two enemies with one bomb put two different letters in the next level, which the tool cannot read. It starts again in the level after.
