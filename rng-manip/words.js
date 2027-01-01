/** What the page says about the stages of a route. */

const WAYS_TO_PLAY = {
  now: "tue les ennemis maintenant",
  fast: "tue tout avant 8 s",
  stars: "laisse passer les étoiles jusqu'à la lettre de 20 s, tue tout",
};

const SECONDS_IN_A_MINUTE = 60;

export function stageInWords({ level, pace, bombs }, enemies, { hasARay = false } = {}) {
  const isClear = pace === "now" && enemies === 0;
  const play = isClear ? "" : `${WAYS_TO_PLAY[pace]}, puis `;
  const leave = bombs === 0 ? "sors sans attendre" : `fais exploser ${bombs} ${bombsInWords(bombs)} et sors`;
  const warning = hasARay && bombs > 0 ? " Ne traverse pas le rayon bleu." : "";
  return `Niveau ${level} : ${play}${leave}.${warning}`;
}

export function bombsInWords(bombs) {
  return bombs === 1 ? "bombe" : "bombes";
}

export function durationInWords(seconds) {
  const rounded = Math.round(seconds);
  const minutes = Math.floor(rounded / SECONDS_IN_A_MINUTE);
  const rest = rounded % SECONDS_IN_A_MINUTE;
  return minutes === 0 ? `${rest} s` : `${minutes} min ${String(rest).padStart(2, "0")}`;
}

export function countInWords(count) {
  return Math.round(count).toLocaleString("fr-FR");
}

export const COUNTED = {
  bomb: { label: "Bombe explosée", catalogue: "Une bombe explose", rolls: "1" },
  landing: { label: "Ennemi gelé retombé", catalogue: "Un ennemi gelé retombe sur une plateforme", rolls: "1" },
  death: { label: "Ennemi mort", catalogue: "Un ennemi meurt en bas du niveau", rolls: "50" },
  boredom: { label: "Igor s'est ennuyé", catalogue: "Igor reste immobile 8 secondes", rolls: "1" },
  fall: { label: "Igor est tombé", catalogue: "Igor tombe dans le vide", rolls: "1" },
  deathWithTheFireball: {
    label: "Mort avec la boule de feu",
    catalogue: "Igor meurt quand la boule de feu est là",
    rolls: "155 à 167",
  },
};

/** What the player never counts: the tool does it alone. */
export const COUNTED_ALONE = [
  { catalogue: "Entrée dans un niveau", rolls: "5, plus 2 par ennemi" },
  { catalogue: "Une lettre tombe, toutes les 10 s", rolls: "3" },
  { catalogue: "Étoiles de l'objet à effet, de 8 à 16 s", rolls: "1 ou 5 par image, environ 640 en tout" },
];

/** What a bomb rolls when the options of the game, or its colour, are not those of the tool. */
export const OTHER_BOMBS = [
  { catalogue: "Une bombe, avec les tremblements", rolls: "55" },
  { catalogue: "Une bombe, avec les détails", rolls: "20 ou plus" },
  { catalogue: "Une bombe bleue, après le rayon bleu du niveau 6", rolls: "0" },
];
