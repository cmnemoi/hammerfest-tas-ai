/** What the page says about what the player did, and about what rolls the dice. */

export const SURPRISES = [
  { label: "Igor est resté immobile 8 secondes", type: "boredom" },
  { label: "Igor est tombé dans le vide", type: "igorFell" },
  { label: "Igor est mort avec la boule de feu à l'écran", type: "deathWithTheFireball" },
  { label: "J'ai tué deux ennemis d'un coup", type: "doubleKill" },
  { label: "J'ai perdu le compte", type: "lostCount" },
];

export const CATALOGUE = [
  { what: "Une bombe explose", rolls: "1" },
  { what: "Un ennemi gelé est soulevé par la bombe", rolls: "0" },
  { what: "Un ennemi gelé se repose sur une plateforme, même un instant", rolls: "1" },
  { what: "Un ennemi meurt en bas du niveau", rolls: "50" },
  { what: "Igor reste immobile 8 secondes", rolls: "1" },
  { what: "Igor tombe dans le vide", rolls: "1" },
  { what: "Igor meurt quand la boule de feu est là", rolls: "159, à peu près" },
  { what: "Entrée dans un niveau", rolls: "5, plus 2 par ennemi" },
  { what: "Une lettre tombe, toutes les 10 s", rolls: "3" },
  { what: "Étoiles de l'objet à effet, de 8 à 16 s", rolls: "environ 640" },
  { what: "Une bombe bleue, après le rayon bleu du niveau 6", rolls: "0" },
  { what: "Une bombe, avec les tremblements", rolls: "55" },
  { what: "Une bombe, avec les détails", rolls: "20 ou plus" },
];

/** The bubbles spell CRISTAL in the French game, and CRYSTAL in the catalogue. */
export function letterOnTheBubble(name) {
  return name === "Y" ? "I" : name;
}

export function countOfBombs(count) {
  return `${count} ${count === 1 ? "bombe" : "bombes"}`;
}

export function livesInWords(count) {
  return `${count} ${count === 1 ? "vie" : "vies"}`;
}

/** Beside the series of bombs that the player ticks. */
export function leftInWords(bombs, whatIsNext) {
  return bombs === 0 ? `C'est le compte : ${whatIsNext}.` : `Après chaque série, mets en pause et coche-la : tu n'as jamais à compter plus loin. Encore ${countOfBombs(bombs)}.`;
}

export function missingInWords(quests) {
  if (quests === 0) return "Tu as fini toutes celles qui comptent ici.";
  return quests === 1 ? "Il t'en manque une. J'en tiens compte." : `Il t'en manque ${quests}. J'en tiens compte.`;
}

export function orderToKill(enemies) {
  return enemies === 1 ? "Tue l'ennemi" : `Tue les ${enemies} ennemis, un par un`;
}

export function whenToKill({ isHurried, isAfterTheStars }, order) {
  const lowered = order.charAt(0).toLowerCase() + order.slice(1);
  if (isHurried) return `Vite : ${lowered}`;
  return isAfterTheStars ? `Attends la lettre de 20 secondes, puis ${lowered}` : order;
}

export function orderToDie(bombs) {
  return bombs === 0 ? "Laisse la boule de feu te tuer" : `Fais exploser environ ${countOfBombs(bombs)}, puis laisse la boule de feu te tuer`;
}

export function orderToLeave(bombs) {
  return bombs === 0 ? "Sors du niveau" : `Fais exploser ${countOfBombs(bombs)}, puis sors`;
}

/** What was understood from a fight. */
export function fightInWords({ bombs, landings, letters }) {
  const parts = [countOfBombs(bombs)];
  if (landings > 0) parts.push(`${landings} ${landings === 1 ? "contact" : "contacts"} avec une plateforme`);
  if (letters > 0) parts.push(`${letters} ${letters === 1 ? "lettre" : "lettres"}`);
  return parts.join(", ");
}
