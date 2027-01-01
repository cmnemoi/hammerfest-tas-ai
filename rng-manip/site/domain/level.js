import { advance, faceShown } from "./dice.js";

export const COLUMNS = 20;
export const ROWS = 25;

/** The row, the column, then the letter among the only one of the level. */
export const ROLLS_OF_A_FALL = 3;

const PLACES_OF_THE_DRAW = COLUMNS * ROWS;
const NOWHERE = -1;

/** A level, and where its letters land. A cell is the number of a tile, row after row from the top left corner. */
/** Each level that Igor enters, by its number. */
export function levelsOf({ levels }) {
  return Object.fromEntries(Object.entries(levels).map(([number, level]) => [number, new Level(level)]));
}

export class Level {
  #landings = new Int16Array(PLACES_OF_THE_DRAW);

  constructor({ rows, enemies, ray = [] }) {
    this.rows = rows;
    this.enemies = enemies;
    this.ray = ray;
    for (let column = 0; column < COLUMNS; column++) {
      for (let row = 0; row < ROWS; row++) this.#landings[Level.cellAt(column, row)] = this.#firstGroundBelow(column, row);
    }
    this.places = [...new Set(this.#landings)].filter((cell) => cell !== NOWHERE).sort((one, other) => one - other);
  }

  static cellAt(column, row) {
    return row * COLUMNS + column;
  }

  static columnOf(cell) {
    return cell % COLUMNS;
  }

  static rowOf(cell) {
    return Math.floor(cell / COLUMNS);
  }

  landingOf(column, row) {
    const landing = this.#landings[Level.cellAt(column, row)];
    return landing === NOWHERE ? null : landing;
  }

  /** Where the letter that falls when the dice have this state lands. Null when it has no ground. */
  landingFrom(state) {
    const afterTheRow = advance(state);
    const column = faceShown(advance(afterTheRow), COLUMNS);
    return this.landingOf(column, faceShown(afterTheRow, ROWS));
  }

  chanceOf(cell) {
    return this.#landings.filter((landing) => landing === cell).length / PLACES_OF_THE_DRAW;
  }

  isGround(column, row) {
    return this.rows[row][column] === "#";
  }

  #firstGroundBelow(column, startingRow) {
    for (let fallen = 0; fallen < ROWS; fallen++) {
      const row = (startingRow + fallen) % ROWS;
      if (this.#canCarry(column, row)) return Level.cellAt(column, row - 1);
    }
    return NOWHERE;
  }

  /** In a wall, only the highest tile can carry a letter. */
  #canCarry(column, row) {
    return row > 0 && this.isGround(column, row) && !this.isGround(column, row - 1);
  }
}
