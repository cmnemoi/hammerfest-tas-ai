import { Dice, NUMBER_OF_STATES, advance, advanceBy, faceShown } from "./dice.js";
import { enterLevel } from "./entry.js";
import { ROLLS_OF_A_FALL } from "./level.js";
import { couldReceive, statesAfterTheStars, waysThroughTheStars } from "./stars.js";

/**
 * Looks for the dice with letters only, once the stars are over. The answers are the states after the last letter.
 * `falls` are the cells of letters that follow each other.
 */
export function searchByLetters({ falls, level, mayBeBored = false }, { from, to }) {
  const firstSeen = falls.findIndex((cell) => cell !== null);
  const [firstCell, ...nextCells] = falls.slice(firstSeen);
  const found = new Set();
  for (let state = from; state < to; state++) {
    if (!level.receives(firstCell, state)) continue;
    follow(advanceBy(state, ROLLS_OF_A_FALL), nextCells, level, mayBeBored, found);
  }
  return [...found];
}

/** Looks for the dice with what appears in the level: its letter, its objects, then where the letters land. */
export function searchByObjects({ sighting, falls, level, stock }, { from, to }) {
  const letter = placesOrEverything(stock.letters, sighting.letter);
  const effect = placesOrEverything(stock.effects, sighting.effect);
  const found = new Set();
  for (let state = from; state < to; state++) {
    const afterTheLetter = advance(state);
    if (!isWithin(letter, faceShown(afterTheLetter, stock.letters.total))) continue;
    if (!isWithin(effect, faceShown(advance(advance(afterTheLetter)), stock.effects.total))) continue;
    const dice = new Dice(state);
    const { points } = enterLevel(dice, level, stock);
    if (sighting.points !== null && points !== sighting.points) continue;
    for (const settled of statesAfterTheStars(dice.state, falls, level)) found.add(settled);
  }
  return [...found];
}

/** How many wrong states fit the clues, on average. Well under one, a state that fits is the right one. */
export function strangersExpected({ sighting = null, falls, level, stock = null }) {
  const chanceOfTheFalls = falls.reduce((chance, cell) => chance * (cell === null ? 1 : level.chanceOf(cell)), 1);
  if (sighting === null) return NUMBER_OF_STATES * chanceOfTheFalls;
  const chanceOfTheEntry =
    chanceIn(stock.letters, sighting.letter) *
    chanceIn(stock.effects, sighting.effect) *
    chanceIn(stock.points, sighting.points);
  return NUMBER_OF_STATES * chanceOfTheEntry * waysThroughTheStars * chanceOfTheFalls;
}

function follow(state, cells, level, mayBeBored, found) {
  if (cells.length === 0) {
    found.add(state);
    return;
  }
  const [cell, ...nextCells] = cells;
  for (const boredom of mayBeBored ? [0, 1] : [0]) {
    const before = advanceBy(state, boredom);
    if (!couldReceive(level, cell, before)) continue;
    follow(advanceBy(before, ROLLS_OF_A_FALL), nextCells, level, mayBeBored && boredom === 0, found);
  }
}

function placesOrEverything(draw, id) {
  return id === null ? { start: 0, end: draw.total } : draw.placesOf(id);
}

function isWithin({ start, end }, place) {
  return start <= place && place < end;
}

function chanceIn(draw, id) {
  const { start, end } = placesOrEverything(draw, id);
  return (end - start) / draw.total;
}
