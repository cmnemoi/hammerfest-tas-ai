import catalogue from "./catalogue.js";

/** Not a family of objects: with it, Igor throws two bombs at once. */
const SECOND_BOMB = 100;
/** The same for each of these: one more life at the start of a game. */
const EXTRA_LIVES = [102, 103, 104, 105, 108];

/** The families of objects that a player can draw. A quest gives some of them, and can take others away. */
export function familiesWithout(missingQuests) {
  const done = catalogue.quests.filter(({ id }) => !missingQuests.includes(id));
  const families = new Set([...catalogue.first_families, ...done.flatMap(({ gives }) => gives)]);
  for (const family of done.flatMap(({ takes }) => takes)) families.delete(family);
  return families;
}

export function hasASecondBomb(missingQuests) {
  return familiesWithout(missingQuests).has(SECOND_BOMB);
}

/** Igor can lose all of them: he dies for good the time after. */
export function livesAtTheStart(missingQuests) {
  const families = familiesWithout(missingQuests);
  return 1 + EXTRA_LIVES.filter((family) => families.has(family)).length;
}

/** From the number of times that the player picked up each item. */
export function questsMissingWith(items) {
  const isMissing = ([item, quantity]) => (items[item] ?? 0) < quantity;
  return catalogue.quests.filter(({ needs }) => Object.entries(needs).some(isMissing)).map(({ id }) => id);
}
