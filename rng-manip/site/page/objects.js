/** The objects of the game, as the page shows them. */
import catalogue from "../domain/catalogue.js";
import { LARGE, MEDIUM, act, make, quiet } from "./elements.js";
import { pictureOf } from "./pictures.js";
import { drawingOf } from "./scenery.js";

const SPARKLES = 5;
const SECONDS_BEFORE_THE_EFFECT = 8;
const SECONDS_BEFORE_THE_POINTS = 12;

const everyObject = new Map([...catalogue.effects, ...catalogue.points].map((object) => [object.id, object]));

export function objectNumbered(id) {
  return everyObject.get(id);
}

export function nameOf({ id }) {
  return objectNumbered(id).name.trim();
}

export function secondsBefore({ id }) {
  return catalogue.effects.includes(objectNumbered(id)) ? SECONDS_BEFORE_THE_EFFECT : SECONDS_BEFORE_THE_POINTS;
}

export function objectPicker(kind, clue, guide) {
  const tell = (object) => guide.answer(object ? nameOf(object) : "objet pas vu", { type: "sighting", sighting: { [clue]: object?.id ?? null } });
  const objects = make("div", { className: "objects" });
  const drawn = guide.stock[kind].candidates.toSorted((one, other) => one.rarity - other.rarity);
  const buttons = drawn.map((object) => {
    const button = act("", () => tell(object));
    button.title = nameOf(object);
    button.setAttribute("aria-label", nameOf(object));
    button.append(pictureOf(object, MEDIUM));
    return { button, name: withoutAccents(nameOf(object)) };
  });
  objects.append(...buttons.map(({ button }) => button));
  const field = make("label", { className: "search-field", textContent: "Ou cherche son nom" });
  const input = make("input", { type: "search", id: `name-of-${clue}`, autocomplete: "off" });
  input.addEventListener("input", () => {
    for (const { button, name } of buttons) button.hidden = !name.includes(withoutAccents(input.value));
  });
  field.append(input);
  return [objects, field, quiet("Je ne l'ai pas vu", () => tell(null))];
}

/** The object waits in the ice, which breaks when the player finds it. */
export function prize(object, { isFree = false } = {}) {
  const node = make("div", { className: isFree ? "prize free" : "prize" });
  const ice = make("div", { className: "ice" });
  ice.append(pictureOf(object, LARGE), make("span", { className: "shard" }), make("span", { className: "shard" }));
  if (isFree) ice.append(...Array.from({ length: SPARKLES }, () => Object.assign(drawingOf("sparkle"), { className: "sparkle" })));
  node.append(ice, make("p", { textContent: `${nameOf(object)}, coeff ${object.rarity}` }));
  return node;
}

function withoutAccents(text) {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}
