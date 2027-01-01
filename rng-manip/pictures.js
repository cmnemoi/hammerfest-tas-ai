import catalogue from "./catalogue.js";

/** The same number as in write_pictures.py. */
const CELLS_IN_A_ROW = 16;

const places = new Map([...catalogue.effects, ...catalogue.points].map(({ id }, index) => [id, index]));

/** The picture of an object in the game, as wide as `size` pixels. */
export function pictureOf({ id }, size) {
  const place = places.get(id);
  const picture = document.createElement("span");
  picture.className = "picture";
  picture.style.setProperty("--size", `${size}px`);
  picture.style.setProperty("--column", place % CELLS_IN_A_ROW);
  picture.style.setProperty("--row", Math.floor(place / CELLS_IN_A_ROW));
  return picture;
}
