import { COLUMNS, Level, ROWS } from "./level.js";

const CLICKABLE_ROWS = 3;

/** The level, where each place that can receive a letter is a button. */
export function boardOf(level, choose) {
  const board = document.createElement("div");
  board.className = "level";
  for (let row = 0; row < ROWS; row++) {
    for (let column = 0; column < COLUMNS; column++) {
      if (level.isGround(column, row)) board.append(at(tile("tile"), column, row));
    }
  }
  for (const [column, row] of level.ray) board.append(at(tile("ray"), column, row));
  for (const cell of level.places) {
    const place = document.createElement("button");
    place.type = "button";
    place.id = `place-${cell}`;
    place.className = "place";
    place.setAttribute("aria-label", `Colonne ${Level.columnOf(cell) + 1}, rangée ${Level.rowOf(cell) + 1}`);
    place.addEventListener("click", () => choose(cell));
    board.append(at(place, Level.columnOf(cell), Level.rowOf(cell), heightOf(cell, level)));
  }
  return board;
}

function tile(className) {
  return Object.assign(document.createElement("div"), { className });
}

/** Each place is taller than its tile, so that it is easy to click, but it stops at the platform above. */
function heightOf(cell, level) {
  const column = Level.columnOf(cell);
  const row = Level.rowOf(cell);
  let height = 1;
  while (height < CLICKABLE_ROWS && row - height >= 0 && !level.isGround(column, row - height)) height++;
  return height;
}

function at(node, column, row, height = 1) {
  node.style.gridColumn = column + 1;
  node.style.gridRow = `${row - height + 2} / ${row + 2}`;
  return node;
}
