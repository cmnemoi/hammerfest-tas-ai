import catalogue from "./catalogue.js";
import { Level } from "./level.js";
import { searchByLetters, searchByObjects, strangersExpected } from "./search.js";
import { Stock } from "./stock.js";

/** The first letter falls among the stars. */
const FIRST_CLEAN_FALL = 2;

/** What a worker needs to know to search for the dice, in a form that can be sent to it. Null without any letter. */
export function requestFor({ level, falls, sighting, firstFallOfTheSearch }, missingFamilies = []) {
  const knowsTheEntry = firstFallOfTheSearch === 1 && sighting.effect !== null && sighting.points !== null;
  if (knowsTheEntry && falls.length >= FIRST_CLEAN_FALL) {
    return { by: "objects", level, missingFamilies, sighting, falls, mayBeBored: false };
  }
  const firstFall = Math.max(FIRST_CLEAN_FALL, firstFallOfTheSearch);
  const cleanFalls = falls.slice(firstFall - firstFallOfTheSearch);
  if (cleanFalls.every((cell) => cell === null)) return null;
  return { by: "letters", level, missingFamilies, falls: cleanFalls, mayBeBored: false };
}

/** Tries each state of the range, and gives the states of the dice after the last letter. */
export function scan(request, range) {
  const clues = { ...request, level: new Level(catalogue.levels[request.level]), stock: stockOf(request) };
  return request.by === "objects" ? searchByObjects(clues, range) : searchByLetters(clues, range);
}

/** How many wrong answers a search would give. */
export function strangersLeftBy(situation, stock) {
  const request = requestFor(situation);
  if (request === null) return Infinity;
  const level = new Level(catalogue.levels[request.level]);
  return strangersExpected({ falls: request.falls, level, stock, sighting: request.sighting ?? null });
}

function stockOf({ missingFamilies }) {
  return Stock.ofEveryQuest(catalogue).without(missingFamilies);
}
