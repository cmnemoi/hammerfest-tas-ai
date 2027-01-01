import catalogue from "./catalogue.js";
import { Level } from "./level.js";
import { search, searchThroughTwoLevels, strangersExpected } from "./search.js";
import { Stock } from "./stock.js";

/** The first letter falls among the stars, and the second one tells where they led. */
const LETTERS_OF_A_SEARCH = 2;
/** The next level chooses between them. With more, one glance at its objects would not be enough. */
const MOST_STRANGERS = 2000;

/** Without any place, the first of two levels leaves many strangers, and the second one leaves them out. */
const MOST_STRANGERS_IN_THE_FIRST = 250_000;

/** What a worker needs to know to search for the dice, in a form that can be sent to it. Null without enough clues. */
export function requestFor({ level, falls, sighting }, stock, missingFamilies = []) {
  if (sighting.effect === null || falls.length < LETTERS_OF_A_SEARCH) return null;
  if (strangersExpected({ falls, sighting, stock, level: levelNumbered(level) }) > MOST_STRANGERS) return null;
  return { level, missingFamilies, sighting, falls };
}

/** The same with only the objects and the letters of two levels in a row. */
export function requestThroughTwoLevels({ level, sighting, before }, stock, missingFamilies = []) {
  if (before === null || sighting.effect === null || sighting.points === null) return null;
  if (strangersExpected({ ...before, stock }) > MOST_STRANGERS_IN_THE_FIRST) return null;
  return { level, missingFamilies, sighting, before };
}

export function keyOf(request) {
  return JSON.stringify(request);
}

/** Tries each state of the range, and gives the possible states of the dice after the last letter, with their weight. */
export function scan({ level, missingFamilies, sighting, falls, before = null }, range) {
  const stock = Stock.ofEveryQuest(catalogue).without(missingFamilies);
  if (before !== null) {
    const first = { sighting: before.sighting, level: levelNumbered(before.level) };
    return searchThroughTwoLevels({ first, passage: before.passage, second: { sighting, level: levelNumbered(level) }, stock }, range);
  }
  return search({ sighting, falls, level: levelNumbered(level), stock }, range);
}

function levelNumbered(number) {
  return new Level(catalogue.levels[number]);
}
