import catalogue from "../domain/catalogue.js";

/** The same number as in write_pictures.py. */
const CELLS_IN_A_ROW = 16;

const placesOfObjects = new Map([...catalogue.effects, ...catalogue.points].map(({ id }, index) => [id, index]));
const placesOfLetters = new Map(catalogue.letters.map(({ name }, index) => [name, index]));

/** The picture of an object in the game, as wide as `size` pixels. */
export function pictureOf({ id }, size) {
  return cell("picture", placesOfObjects.get(id), size);
}

export function bubbleOf(letter, size) {
  return cell("picture bubble", placesOfLetters.get(letter), size);
}

function cell(className, place, size) {
  const picture = document.createElement("span");
  picture.className = className;
  picture.style.setProperty("--size", `${size}px`);
  picture.style.setProperty("--column", place % CELLS_IN_A_ROW);
  picture.style.setProperty("--row", Math.floor(place / CELLS_IN_A_ROW));
  return picture;
}
