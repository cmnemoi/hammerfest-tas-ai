import { COLUMNS, Level } from "./level.js";

/** A player often clicks beside the letter, on the same platform. */
const CHANCES_BY_DISTANCE = [0.8, 0.08, 0.015];
/** Any other place is a mistake that a search does not forgive, but that must not lose the dice. */
const CHANCE_OF_A_MISTAKE = 0.0005;
/** Each tile farther makes a click that much less likely. */
const ROUGHNESS = 0.45;

/** How likely the player clicks on this cell, when the next letter falls from this state. Null when nobody saw it. */
export function chanceOfAClick(cell, level, state) {
  if (cell === null) return 1;
  const landing = level.landingFrom(state);
  return landing === null ? CHANCE_OF_A_MISTAKE : (CHANCES_BY_DISTANCE[distance(cell, landing)] ?? CHANCE_OF_A_MISTAKE);
}

export function isAMistake(chance) {
  return chance <= CHANCE_OF_A_MISTAKE;
}

/** The same when few states are left: the player can click anywhere near the letter. */
export function chanceOfARoughClick(cell, level, state) {
  if (cell === null) return 1;
  const landing = level.landingFrom(state);
  return landing === null ? CHANCE_OF_A_MISTAKE : Math.max(CHANCE_OF_A_MISTAKE, ROUGHNESS ** tilesBetween(cell, landing));
}

/** How likely a click on this cell is when nothing is known of the dice. */
export function usualChanceOfAClick(cell, level) {
  return cell === null ? 1 : level.places.reduce((sum, place) => sum + level.chanceOf(place) * (CHANCES_BY_DISTANCE[distance(cell, place)] ?? 0), 0);
}

function distance(cell, other) {
  const isOnTheSameRow = Math.floor(cell / COLUMNS) === Math.floor(other / COLUMNS);
  return isOnTheSameRow ? Math.abs(cell - other) : Infinity;
}

function tilesBetween(cell, other) {
  return Math.max(Math.abs(Level.columnOf(cell) - Level.columnOf(other)), Math.abs(Level.rowOf(cell) - Level.rowOf(other)));
}
