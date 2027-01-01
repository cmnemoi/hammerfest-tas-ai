import catalogue from "./catalogue.js";
import { Journey } from "./journey.js";
import { COLUMNS, Level, ROWS } from "./level.js";
import { searchEverywhere } from "./pool.js";
import { planRoutes } from "./routes.js";
import { requestFor, strangersLeftBy } from "./scan.js";
import { Stock } from "./stock.js";
import { COUNTED, COUNTED_ALONE, OTHER_BOMBS, bombsInWords, countInWords, durationInWords, stageInWords } from "./words.js";

const FIRST_LEVEL = 2;
const LAST_LEVEL = 6;
const SECONDS_BETWEEN_LETTERS = 10;
const SECOND_OF_THE_EFFECT = 8;
const SECOND_OF_THE_POINTS = 12;
const CLICKABLE_ROWS = 3;
/** Fewer wrong answers than that, and the search is worth its few seconds. */
const STRANGERS_WORTH_A_SEARCH = 8;
/** More, and the next letters would take too long to choose between them. */
const STRANGERS_THAT_LETTERS_CAN_SORT = 2000;
const STRANGERS_OF_A_SURE_ANSWER = 0.05;
const MOST_WORKERS = 8;
const SAVED_GAME = "coeff-5-game";

/** A real game at level 2, recorded for the tests. */
const EXAMPLE = {
  sighting: { letter: "T", effect: 7, points: 1140 },
  falls: [230, 221, 167, 238, 284],
};

const levels = Object.fromEntries(Object.entries(catalogue.levels).map(([number, level]) => [number, new Level(level)]));
const everyObject = new Map([...catalogue.effects, ...catalogue.points].map((object) => [object.id, object]));
const element = (id) => document.getElementById(id);

let journey;
let missingFamilies = [];
let search = null;
let strangersOfTheAnswer = 0;
/** Whether the player finishes in this level. Null until someone chooses. */
let staysHere = null;

function start(saved) {
  missingFamilies = saved.missingFamilies ?? [];
  journey = new Journey(FIRST_LEVEL, saved.events ?? [], gameOfThePlayer());
  drawChoices();
  listenToTheButtons();
  show();
}

function gameOfThePlayer() {
  return { levels, stock: Stock.ofEveryQuest(catalogue).without(missingFamilies) };
}

function tell(event) {
  journey = journey.with(event);
  if (event.type === "departure") staysHere = null;
  searchWhenItIsWorthIt();
  show();
}

function startAgain(events = []) {
  search = null;
  staysHere = null;
  journey = new Journey(FIRST_LEVEL, events, gameOfThePlayer());
  searchWhenItIsWorthIt();
  show();
}

function searchWhenItIsWorthIt() {
  const { phase } = journey.situation;
  if (phase !== "searching" || search?.isRunning) return;
  if (strangersLeft() < STRANGERS_WORTH_A_SEARCH) searchForTheDice();
}

function strangersLeft() {
  return strangersLeftBy(journey.situation, gameOfThePlayer().stock);
}

async function searchForTheDice() {
  const searched = journey;
  const mine = { isRunning: true, progress: 0, failed: false };
  search = mine;
  const request = requestFor(searched.situation, missingFamilies);
  const workers = Math.min(MOST_WORKERS, navigator.hardwareConcurrency || 2);
  const lookFor = (wanted) =>
    searchEverywhere(wanted, {
      startWorker,
      workers,
      tellProgress: (progress) => {
        mine.progress = progress;
        if (search === mine) showTheProgress();
      },
    });
  let states = await lookFor(request);
  if (states.length === 0 && request.by === "letters") states = await lookFor({ ...request, mayBeBored: true });
  if (search !== mine) return;
  mine.isRunning = false;
  mine.failed = states.length === 0;
  const isStillAboutTheSameClues = searched.events.every((event, index) => journey.events[index] === event);
  if (isStillAboutTheSameClues && states.length > 0) {
    strangersOfTheAnswer = strangersLeftBy(searched.situation, gameOfThePlayer().stock);
    journey = journey.answered(searched, states);
  } else if (!isStillAboutTheSameClues) {
    searchWhenItIsWorthIt();
  }
  show();
}

function startWorker() {
  const worker = new Worker(new URL("worker.js", import.meta.url), { type: "module" });
  return {
    ask: (order) =>
      new Promise((resolve, reject) => {
        worker.onmessage = ({ data: states }) => resolve(states);
        worker.onerror = reject;
        worker.postMessage(order);
      }),
    stop: () => worker.terminate(),
  };
}

/* What the player does */

function listenToTheButtons() {
  element("missed").addEventListener("click", () => tell({ type: "fall", cell: null }));
  element("undo").addEventListener("click", undo);
  element("nudge-left").addEventListener("click", () => moveTheLastLetter(-1));
  element("nudge-right").addEventListener("click", () => moveTheLastLetter(1));
  element("start-again").addEventListener("click", () => startAgain());
  element("example").addEventListener("click", showTheExample);
  for (const id of ["effect", "points"]) element(id).addEventListener("change", tellTheSighting);
  for (const id of ["want-effects", "want-points", "only-legends"]) element(id).addEventListener("change", show);
}

function undo() {
  search = null;
  journey = journey.undone();
  searchWhenItIsWorthIt();
  show();
}

/** A letter is easy to miss by one tile, and the next one is already falling. */
function moveTheLastLetter(columns) {
  const last = journey.events.at(-1);
  if (last?.type !== "fall" || last.cell === null) return;
  const level = levels[journey.situation.level];
  const column = Level.columnOf(last.cell) + columns;
  const closest = level.places
    .filter((cell) => Level.columnOf(cell) === column)
    .sort((one, other) => distanceInRows(one, last.cell) - distanceInRows(other, last.cell))[0];
  if (closest === undefined) return;
  search = null;
  journey = journey.undone();
  tell({ type: "fall", cell: closest });
}

function distanceInRows(one, other) {
  return Math.abs(Level.rowOf(one) - Level.rowOf(other));
}

function tellTheSighting() {
  const chosen = (id) => (element(id).value === "" ? null : Number(element(id).value));
  tell({ type: "sighting", sighting: { ...journey.situation.sighting, effect: chosen("effect"), points: chosen("points") } });
}

function chooseTheLetter(letter) {
  const { sighting } = journey.situation;
  tell({ type: "sighting", sighting: { ...sighting, letter: sighting.letter === letter ? null : letter } });
}

function showTheExample() {
  startAgain([{ type: "sighting", sighting: EXAMPLE.sighting }, ...EXAMPLE.falls.map((cell) => ({ type: "fall", cell }))]);
}

/* What the page shows */

function show() {
  const { situation } = journey;
  element("level-name").textContent = `Niveau ${situation.level}`;
  drawTheLevel(situation);
  drawTheFalls(situation);
  element("advice").replaceChildren(...adviceFor(situation));
  const canCount = situation.level <= LAST_LEVEL && situation.state !== null;
  element("counters").hidden = !canCount;
  element("sighting").hidden = !["searching", "arrived"].includes(situation.phase);
  showTheSighting(situation);
  element("undo").disabled = journey.events.length === 0;
  const isLastALetter = journey.events.at(-1)?.type === "fall" && journey.events.at(-1).cell !== null;
  element("nudge-left").disabled = element("nudge-right").disabled = !isLastALetter;
  save();
}

function drawTheLevel({ level, falls, phase, enemies }) {
  const shown = levels[level];
  const tiles = [];
  for (let row = 0; row < ROWS; row++) {
    for (let column = 0; column < COLUMNS; column++) {
      if (shown.isGround(column, row)) tiles.push(at(make("div", { className: "tile" }), column, row));
    }
  }
  const ray = shown.ray.map(([column, row]) => at(make("div", { className: "ray" }), column, row));
  const isClosed = phase === "lost" || (phase !== "searching" && enemies === 0);
  const places = shown.places.map((cell) => {
    const column = Level.columnOf(cell);
    const row = Level.rowOf(cell);
    const number = falls.lastIndexOf(cell);
    const place = make("button", { type: "button", id: `place-${cell}`, className: "place", disabled: isClosed });
    place.setAttribute("aria-label", `Lettre en colonne ${column + 1}, rangée ${row + 1}`);
    if (number >= 0) {
      place.append(make("b", { textContent: number + 1 }));
      place.classList.toggle("last", number === falls.length - 1);
    }
    place.addEventListener("click", () => tell({ type: "fall", cell }));
    return at(place, column, row, CLICKABLE_ROWS);
  });
  const focused = document.activeElement?.id;
  element("level").replaceChildren(...tiles, ...ray, ...places);
  if (focused?.startsWith("place-")) element(focused)?.focus();
}

/** Each place is taller than its tile, so that it is easy to click, but it stops at the platform above. */
function at(node, column, row, height = 1) {
  const top = Math.max(0, row - height + 1);
  node.style.gridColumn = column + 1;
  node.style.gridRow = `${top + 1} / ${row + 2}`;
  return node;
}

function drawTheFalls({ falls, firstFallOfTheSearch, phase, enemies }) {
  const second = (index) => `${(firstFallOfTheSearch + index) * SECONDS_BETWEEN_LETTERS} s`;
  const seen = falls.map((cell, index) =>
    make("li", { className: cell === null ? "" : "seen", textContent: `${second(index)} ${cell === null ? "pas vue" : "✓"}` }),
  );
  const nothingFalls = phase === "lost" || (phase !== "searching" && enemies === 0);
  const next = make("li", { className: "next", textContent: `${second(falls.length)} à venir` });
  element("falls").replaceChildren(...seen, ...(nothingFalls ? [] : [next]));
  element("missed").disabled = nothingFalls;
  element("clock-hint").textContent = nothingFalls
    ? "Plus de lettres dans ce niveau"
    : `Clique où se pose la lettre de ${second(falls.length)}`;
}

function adviceFor(situation) {
  switch (situation.phase) {
    case "searching":
      return adviceForTheSearch(situation);
    case "lost":
      return adviceWhenLost();
    case "arrived":
      return adviceOnArrival(situation);
    default:
      return adviceOnTheWay(situation);
  }
}

function adviceForTheSearch({ falls }) {
  if (search?.isRunning) {
    return [
      say("h2", "Je cherche les dés"),
      say("p", "J'essaie les 2 147 483 647 états possibles. Tu peux continuer à noter les lettres.", "soft"),
      make("progress", { id: "progress", max: 1, value: search.progress }),
    ];
  }
  if (search?.failed) {
    return [
      say("h2", "Aucun état ne colle"),
      say("p", "Une lettre est mal placée, un objet est faux, ou quelque chose a lancé un dé. Annule pour corriger, ou recommence avec les prochaines lettres."),
      act("Repartir des prochaines lettres", restart, "main"),
    ];
  }
  const strangers = strangersLeft();
  const isCounted = Number.isFinite(strangers) && falls.length > 1;
  return [
    say("h2", "Retrouver les dés"),
    say("p", "Note chaque lettre qui tombe, toutes les 10 secondes. Bouge sans arrêt et ne pose pas de bombe."),
    say("p", isCounted ? `Environ ${countInWords(strangers)} états collent encore.` : "Il faut environ 7 lettres, ou 5 avec les deux objets du niveau.", "soft"),
    ...(strangers < STRANGERS_THAT_LETTERS_CAN_SORT ? [act("Chercher sans attendre", searchNow)] : []),
  ];
}

function searchNow() {
  searchForTheDice();
  show();
}

function restart() {
  search = null;
  tell({ type: "restart" });
}

function adviceWhenLost() {
  return [
    say("p", "Les dés sont perdus", "verdict lost"),
    say("p", "Cette lettre ne colle avec aucun compte. Si tu l'as mal placée, annule. Sinon, ne pose plus de bombe et recommence avec les prochaines lettres."),
    act("Repartir des prochaines lettres", restart, "main"),
  ];
}

function adviceOnArrival(situation) {
  const { expected, state, isBlurred } = situation;
  if (state === null) {
    return [
      say("p", "Rien ne correspond", "verdict lost"),
      say("p", "Ce que tu as choisi n'apparaît près d'aucun de mes comptes. Corrige tes choix, ou recommence la recherche."),
      act("Repartir des prochaines lettres", restart, "main"),
    ];
  }
  if (isBlurred) {
    return [
      say("p", "Compte flou", "verdict"),
      say("p", "Le niveau s'est vidé pendant les étoiles. Passe au suivant, puis choisis la lettre et les objets que tu y vois : je me recale."),
      departure(situation),
    ];
  }
  const wanted = wantedAmong(expected);
  const correct = "Si tu vois autre chose, choisis-le en bas : je me recale.";
  const promise = wanted
    ? [
        say("p", `${wanted.name.trim()}, coeff ${wanted.rarity}`, "verdict sure"),
        say("p", `Il doit apparaître ici, à ${catalogue.effects.includes(wanted) ? SECOND_OF_THE_EFFECT : SECOND_OF_THE_POINTS} secondes. ${correct}`),
      ]
    : [
        say("p", "Tu dois voir ici", "verdict"),
        say("p", `Lettre ${expected.letter}, ${nameOf(expected.effect)}, puis ${nameOf(expected.points)}. ${correct}`),
      ];
  return [...promise, ...routesIn(situation)];
}

function adviceOnTheWay(situation) {
  const isOne = situation.candidates.length === 1;
  const isSure = isOne && (strangersOfTheAnswer < STRANGERS_OF_A_SURE_ANSWER || hasBeenConfirmed());
  return [isSure ? say("p", "Dés retrouvés", "verdict sure") : say("p", doubtAbout(situation), "verdict"), ...routesIn(situation)];
}

function doubtAbout({ candidates, enemies }) {
  const stillFalls = enemies > 0;
  if (candidates.length === 1) return `Un seul état colle.${stillFalls ? " La prochaine lettre le confirmera." : ""}`;
  const count = `${candidates.length} états collent encore.`;
  return stillFalls ? `${count} Attends la prochaine lettre avant de tuer le dernier ennemi.` : count;
}

/** A letter that fits after the search is one more proof. */
function hasBeenConfirmed() {
  const answer = journey.events.findLastIndex(({ type }) => type === "found");
  return journey.events.slice(answer + 1).some(({ type, cell }) => type === "fall" && cell !== null);
}

function routesIn(situation) {
  if (situation.level > LAST_LEVEL) {
    return [say("p", "Ici les pommes lancent les dés à chaque image : on ne peut plus viser. Recommence une partie pour choisir un autre objet.")];
  }
  const routes = planRoutes({ ...situation, hasJustArrived: situation.starsAreToCome }, { ...gameOfThePlayer(), wanted: wishes() });
  if (routes.length === 0) {
    return [say("p", "Aucun objet de ce genre à portée avant le niveau 7. Élargis ta recherche, ou recommence une partie."), departure(situation)];
  }
  const here = routes.find(({ stages }) => stages.length === 1);
  const further = routes.find(({ stages }) => stages.length > 1);
  const isFollowed = staysHere === null ? routes[0] === here : staysHere;
  const route = (isFollowed ? here : further) ?? routes[0];
  return [
    goalOf(route, situation),
    ...(route.isCalm ? [] : [say("p", warningAboutTheFireball(situation), "warning")]),
    stepsOf(route, situation),
    departure(situation),
    waysOf({ here, further }, route),
  ];
}

function warningAboutTheFireball({ enemies }) {
  return enemies > 0
    ? "La boule de feu sera là avant la fin. Esquive-la, ou meurs une fois avant de tuer le dernier ennemi : elle repart pour une minute, et les lettres suivantes me recalent."
    : "La boule de feu sera là avant la fin. Esquive-la : si Igor meurt maintenant, plus aucune lettre ne peut me recaler.";
}

function departure({ level }) {
  return act(`J'entre au niveau ${level + 1}`, () => tell({ type: "departure" }));
}

/** The next number of bombs to explode, and what comes at the end of the route. */
function goalOf({ object, stages }, { enemies }) {
  const goal = make("div", { className: "goal" });
  const { level, bombs } = stages[0];
  const text = say("p", "");
  const when = enemies === 0 ? "à faire exploser ici" : `à faire exploser quand le niveau ${level} sera vide`;
  text.append(
    `${bombsInWords(bombs)} ${when}. Au bout : `,
    make("span", { className: "object", textContent: object.name.trim() }),
    `, coeff ${object.rarity}, au niveau ${stages.at(-1).level + 1}.`,
  );
  goal.append(make("strong", { textContent: bombs }), text);
  return goal;
}

function stepsOf({ stages }, { enemies, level }) {
  const steps = make("ol", { className: "steps" });
  for (const stage of stages) {
    const isHere = stage.level === level;
    const shown = levels[stage.level];
    const words = stageInWords(stage, isHere ? enemies : shown.enemies, { hasARay: shown.ray.length > 0 });
    steps.append(say("li", words, isHere ? "current" : ""));
  }
  return steps;
}

function waysOf({ here, further }, followed) {
  const ways = make("div", { className: "ways" });
  if (!here || !further) return ways;
  for (const [route, label, stays] of [
    [here, "Finir dans ce niveau", true],
    [further, `Continuer jusqu'au niveau ${further.stages.at(-1).level}`, false],
  ]) {
    const way = act("", () => { staysHere = stays; show(); }, "way");
    way.setAttribute("aria-pressed", String(route === followed));
    way.append(make("span", { textContent: `${label} : ${route.object.name.trim()}, coeff ${route.object.rarity}` }), make("span", { textContent: durationInWords(route.seconds) }));
    ways.append(way);
  }
  return ways;
}

function wishes() {
  const kinds = [...(element("want-effects").checked ? ["effects"] : []), ...(element("want-points").checked ? ["points"] : [])];
  return { kinds, rarities: element("only-legends").checked ? [6] : [5, 6] };
}

function wantedAmong(drawn) {
  const { kinds, rarities } = wishes();
  const candidates = [kinds.includes("effects") && everyObject.get(drawn?.effect), kinds.includes("points") && everyObject.get(drawn?.points)];
  return candidates.find((object) => object && rarities.includes(object.rarity));
}

function showTheProgress() {
  const bar = element("progress");
  if (bar) bar.value = search.progress;
}

function showTheSighting({ sighting, phase }) {
  element("sighting-title").textContent = phase === "arrived" ? "Tu vois autre chose ?" : "Ce que tu vois dans le niveau";
  element("effect").value = sighting.effect ?? "";
  element("points").value = sighting.points ?? "";
  for (const button of element("letter-choice").children) {
    button.setAttribute("aria-pressed", String(button.textContent === sighting.letter));
  }
}

/* What never changes */

function drawChoices() {
  const unique = ["C", "R", "Y", "S", "T", "A", "L"];
  element("letter-choice").replaceChildren(...unique.map((letter) => act(letter, () => chooseTheLetter(letter))));
  element("effect").replaceChildren(...optionsFor(catalogue.effects));
  element("points").replaceChildren(...optionsFor(catalogue.points));
  element("counter-buttons").replaceChildren(
    ...Object.entries(COUNTED).map(([type, { label }]) => act(label, () => tell({ type }), type === "bomb" ? "main" : "")),
  );
  element("catalogue").replaceChildren(...[...Object.values(COUNTED), ...COUNTED_ALONE, ...OTHER_BOMBS].map(rowOfTheCatalogue));
  element("quests").replaceChildren(...questBoxes());
}

function optionsFor(objects) {
  const byName = objects.toSorted((one, other) => one.name.localeCompare(other.name, "fr"));
  return [new Option("Je ne sais pas", ""), ...byName.map(({ id, name, rarity }) => new Option(`${name.trim()} (coeff ${rarity})`, id))];
}

function rowOfTheCatalogue({ catalogue: what, rolls }) {
  const row = make("tr");
  row.append(say("td", what), say("td", rolls));
  return row;
}

function questBoxes() {
  const quests = new Map([...catalogue.effects, ...catalogue.points].map(({ family, quest }) => [family, quest]));
  return [...quests].map(([family, quest]) => {
    const box = make("input", { type: "checkbox", id: `quest-${family}`, checked: !missingFamilies.includes(family) });
    box.addEventListener("change", () => {
      missingFamilies = box.checked ? missingFamilies.filter((missing) => missing !== family) : [...missingFamilies, family];
      journey = new Journey(FIRST_LEVEL, journey.events, gameOfThePlayer());
      show();
    });
    const label = make("label");
    label.append(box, quest);
    return label;
  });
}

function nameOf(id) {
  return everyObject.get(id).name.trim();
}

function capitalized(text) {
  return text[0].toUpperCase() + text.slice(1);
}

function make(tag, properties = {}) {
  return Object.assign(document.createElement(tag), properties);
}

function say(tag, text, className = "") {
  return make(tag, { textContent: text, className });
}

function act(label, action, className = "") {
  const button = make("button", { type: "button", textContent: label, className });
  button.addEventListener("click", action);
  return button;
}

/* What stays when the page is closed */

function whatToKeep() {
  return { events: journey.events, missingFamilies };
}

function save() {
  try {
    localStorage.setItem(SAVED_GAME, JSON.stringify(whatToKeep()));
  } catch {
    // The page works without memory.
  }
}

function savedGame() {
  try {
    return JSON.parse(localStorage.getItem(SAVED_GAME)) ?? {};
  } catch {
    return {};
  }
}

const hot = window.claude?.hot;
const begin = (kept) => start(kept?.events ? kept : savedGame());
hot?.snapshot?.(whatToKeep);
if (hot?.ready) hot.ready(begin);
else begin(hot?.data);
