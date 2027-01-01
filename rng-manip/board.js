import { COLUMNS, Level } from "./level.js";
import { levelAt } from "./scenery.js";

const CLICKABLE_ROWS = 3;
/** Of the photograph. No letter lands lower. */
const ROWS_SHOWN = 23;

/** The photograph of the level, where each place that can receive a letter is a button. */
export function boardOf(number, level, choose) {
  const board = document.createElement("div");
  board.className = "level";
  board.style.backgroundImage = `url("${levelAt(number)}")`;
  board.style.gridTemplate = `repeat(${ROWS_SHOWN}, 1fr) / repeat(${COLUMNS}, 1fr)`;
  board.style.aspectRatio = `${COLUMNS} / ${ROWS_SHOWN}`;
  for (const cell of level.places) board.append(placeAt(cell, level, choose));
  return board;
}

function placeAt(cell, level, choose) {
  const column = Level.columnOf(cell);
  const row = Level.rowOf(cell);
  const place = document.createElement("button");
  place.type = "button";
  place.id = `place-${cell}`;
  place.className = "place";
  place.setAttribute("aria-label", `Colonne ${column + 1}, rangée ${row + 1}`);
  place.addEventListener("click", () => choose(cell));
  place.style.gridColumn = column + 1;
  place.style.gridRow = `${row - heightOf(cell, level) + 2} / ${row + 2}`;
  return place;
}

/** Each place is taller than its tile, so that it is easy to click, but it stops at the platform above. */
function heightOf(cell, level) {
  const column = Level.columnOf(cell);
  const row = Level.rowOf(cell);
  let height = 1;
  while (height < CLICKABLE_ROWS && row - height >= 0 && !level.isGround(column, row - height)) height++;
  return height;
}
