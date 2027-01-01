import { Dice, advance, faceShown } from "./dice.js";

/** Each silent level has one place for the effect object and one for the points object, but the game rolls for it. */
const PLACES_FOR_AN_OBJECT = 1;
const DIRECTIONS = 2;
const PLAYERS = 1;

/** Rolls the dice like the first frame of a level, and tells what will appear there. */
export function enterLevel(dice, level, stock) {
  const letter = stock.letters.drawnAt(dice.roll(stock.letters.total)).id;
  dice.roll(PLACES_FOR_AN_OBJECT);
  const effect = stock.effects.drawnAt(dice.roll(stock.effects.total)).id;
  dice.roll(PLACES_FOR_AN_OBJECT);
  const points = stock.points.drawnAt(dice.roll(stock.points.total)).id;
  for (let enemy = 0; enemy < level.enemies; enemy++) {
    dice.roll(DIRECTIONS);
    dice.roll(PLAYERS);
  }
  return { letter, effect, points };
}

/** A clue that is null is unknown. */
export function agrees(seen, drawn) {
  return ["letter", "effect", "points"].every((clue) => seen[clue] === null || seen[clue] === drawn[clue]);
}

/** Tells which states give this letter and this effect object. Much quicker than to enter the level. */
export function glanceAt({ letter, effect }, { letters, effects }) {
  const placesOfTheLetter = placesOf(letter, letters);
  const placesOfTheEffect = placesOf(effect, effects);
  return (state) => {
    const afterTheLetter = advance(state);
    return (
      isWithin(placesOfTheLetter, faceShown(afterTheLetter, letters.total)) &&
      isWithin(placesOfTheEffect, faceShown(advance(advance(afterTheLetter)), effects.total))
    );
  };
}

/** Gives the state after an entry, or null when the entry does not give what was seen. */
export function entryThatFits({ sighting, level }, stock) {
  const glance = glanceAt(sighting, stock);
  return (state) => {
    if (!glance(state)) return null;
    const dice = new Dice(state);
    return agrees(sighting, enterLevel(dice, level, stock)) ? dice.state : null;
  };
}

function placesOf(id, draw) {
  return id === null ? { start: 0, end: draw.total } : draw.placesOf(id);
}

function isWithin({ start, end }, place) {
  return start <= place && place < end;
}
