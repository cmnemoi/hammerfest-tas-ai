# Choose the next rare object

This guide shows how to make an object of coefficient 5 appear before level 7, in a game that you play yourself. You need no mod: the tool only asks what you see.

The tool gives one order or asks one question at a time. Do what the card says, then click its large button. Use "Il s'est passé autre chose" only when something else happened.

## Prepare the game

1. In the options of the game, turn off the details and the shaking.
2. Check that the game runs at 40 frames per second. The key F shows it.
3. Open the tool with `mise run rng-manip`, on <http://localhost:8000>.
4. Choose what you look for. In games that we simulated, with the small mistakes of a player, about one game out of five gave an object of coefficient 5 or 6.
5. If some quests are not done, remove them under "Je n'ai pas fini toutes les quêtes". Their objects are not in your draw.

To answer, pause the game with the key P. The pause never rolls the dice.

## Show what you see at levels 2 and 3

1. Keep moving, throw no bomb, and do not take the objects. In level 3, leave the place where Igor arrives: the second object appears there.
2. Touch the picture of each object, and the name of the letter. All the letters of a level are the same, so one is enough.
3. Wait for the letter of 20 seconds, then kill the enemy. Count all your bombs since you entered the level, with those that hit the enemy.
4. Go to level 3 and do the same. The tool then searches among the 2,147,483,647 states of the dice while you play.
5. When the card asks where a letter lands, click near it. A few tiles away is good enough.

To find the dice a little sooner, tick "Montrer aussi où tombent les premières lettres" before the game. You then show the place of the letters of level 2 too, to the nearest tile.

## Follow the orders

1. Explode the number of bombs that the tool gives, then leave. This number is exact.
2. If you exploded another number, say it with the link under the button. The tool finds another route.
3. When the card says "Regarde : ton objet arrive", the object must appear in this level.

In level 6, do not go through the blue ray at the bottom left. Igor then throws blue bombs, and they never roll the dice.

## If something goes wrong

- "Retour" takes back your last answer. Use it after a wrong click.
- If you lost count, choose "J'ai perdu le compte". The tool finds the dice again in the next levels.
- Kill the enemies one at a time. Two enemies with one bomb put two different letters in the next level, which the tool cannot read. It starts again in the level after.
