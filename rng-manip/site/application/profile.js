/** What Eternalfest shows of a player, whichever way they give it. */

const PLAYER = /users\/([0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})/i;
/** Eternalfest writes « 11k » for 11,595. */
const THOUSAND = 1000;
const ITEMS_OF_THE_API = /"items":(\{[^{}]*\})/;
const ITEM_ON_THE_PAGE = /<img\b[^>]*\balt="(\d+)"[^>]*>(?:\s|<[^>]*>)*(\d+)(k?)/g;

/** The one that a link leads to. Null without a link. */
export function playerIn(text) {
  return text.match(PLAYER)?.[1].toLowerCase() ?? null;
}

export function addressOfTheProfile(player) {
  return `https://eternalfest.net/users/${player}`;
}

/** How many times the player picked up each item, from their page or from the API. Null when the text is something else. */
export function itemsIn(text) {
  const told = text.match(ITEMS_OF_THE_API);
  if (told) return JSON.parse(told[1]);
  const shown = [...text.matchAll(ITEM_ON_THE_PAGE)].map(([, item, count, suffix]) => [item, Number(count) * (suffix ? THOUSAND : 1)]);
  return shown.length > 0 ? Object.fromEntries(shown) : null;
}
