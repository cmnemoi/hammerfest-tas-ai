import { Chances } from "./chances.js";
import { chanceOfAClick, isAMistake, usualChanceOfAClick } from "./clicks.js";
import { NUMBER_OF_STATES, advance, advanceBy } from "./dice.js";
import { entryThatFits } from "./entry.js";
import { ROLLS_OF_A_FALL } from "./level.js";
import { rollsUntilTheEndOfTheStars, statesAfterTheStars } from "./stars.js";

/**
 * Looks for the dice with what appears in the level: its letter, its objects, then where the letters land.
 * The answers are the states after the last letter, each with its weight.
 */
export function search({ sighting, falls, level, stock }, range) {
  const found = [];
  for (const afterTheEntry of entriesThatFit({ sighting, level }, stock, range)) found.push(...afterTheLetters(afterTheEntry, falls, level));
  return found;
}

function* entriesThatFit(clues, stock, { from, to }) {
  const enter = entryThatFits(clues, stock);
  for (let state = from; state < to; state++) {
    const afterTheEntry = enter(state);
    if (afterTheEntry !== null) yield afterTheEntry;
  }
}

/**
 * Looks for the dice with the objects and the letters of two levels in a row, without any place. `passage` tells what
 * rolled the dice in the first one. The answers are the states after the entry of the second one.
 */
export function searchThroughTwoLevels({ first, passage, second, stock }, range) {
  const rollsOfTheFight = passage.rolls.toSorted(([one], [other]) => one - other);
  const enterTheSecond = entryThatFits(second, stock);
  const found = [];
  for (const afterTheEntry of entriesThatFit(first, stock, range)) {
    const rolls = passage.hasStars ? rollsUntilTheEndOfTheStars(afterTheEntry) : Chances.certain(0);
    found.push(...arrivalsAfter(afterTheEntry, rolls, rollsOfTheFight, enterTheSecond));
  }
  return found;
}

function arrivalsAfter(start, rolls, rollsOfTheFight, enter) {
  const counts = [...rolls].map(([count]) => count);
  const first = Math.min(...counts) + rollsOfTheFight[0][0];
  const last = Math.max(...counts) + rollsOfTheFight.at(-1)[0];
  const arrivals = [];
  let state = advanceBy(start, first);
  for (let count = first; count <= last; count++, state = advance(state)) {
    const afterTheEntry = enter(state);
    if (afterTheEntry === null) continue;
    const chance = rollsOfTheFight.reduce((sum, [fight, chanceOfTheFight]) => sum + chanceOfTheFight * rolls.chanceOf(count - fight), 0);
    if (chance > 0) arrivals.push([afterTheEntry, chance]);
  }
  return arrivals;
}

/** How many wrong states look as good as the right one, on average. */
export function strangersExpected({ sighting, falls = [], level, stock }) {
  const chanceOfTheEntry =
    chanceIn(stock.letters, sighting.letter) *
    chanceIn(stock.effects, sighting.effect) *
    chanceIn(stock.points, sighting.points);
  return falls.reduce((strangers, cell) => strangers * usualChanceOfAClick(cell, level), NUMBER_OF_STATES * chanceOfTheEntry);
}

function afterTheLetters(afterTheEntry, [firstCell, ...nextCells], level) {
  const afterTheStars = statesAfterTheStars(afterTheEntry, firstCell, level, { isStrict: true });
  return nextCells.reduce(
    (weighted, cell) =>
      weighted
        .map(([state, weight]) => ({ state, weight, chance: chanceOfAClick(cell, level, state) }))
        .filter(({ chance }) => !isAMistake(chance))
        .map(({ state, weight, chance }) => [advanceBy(state, ROLLS_OF_A_FALL), weight * chance]),
    afterTheStars,
  );
}

function chanceIn(draw, id) {
  if (id === null) return 1;
  const { start, end } = draw.placesOf(id);
  return (end - start) / draw.total;
}
