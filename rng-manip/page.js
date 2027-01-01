import { boardOf } from "./board.js";
import catalogue from "./catalogue.js";
import { afterAFight, cluesAmong, isWorthASearch, nextStep } from "./coach.js";
import { Journey } from "./journey.js";
import { Level } from "./level.js";
import { bubbleOf, pictureOf } from "./pictures.js";
import { searchEverywhere } from "./pool.js";
import { requestFor } from "./scan.js";
import { drawingOf, loadEveryPose, poseIgor } from "./scenery.js";
import { Stock } from "./stock.js";
import { CATALOGUE, SURPRISES, countOfBombs, fightInWords, letterOnTheBubble, orderToKill, orderToLeave } from "./words.js";

const FIRST_LEVEL = 2;
const LAST_LEVEL = 6;
const LEVEL_OF_THE_RAY = 6;
const MOST_WORKERS = 8;
const SAVED_GAME = "coeff-5-coach";
const LARGE = 104;
const MEDIUM = 56;
const SMALL = 32;
const RARITIES = [5, 6];
const KINDS = { effects: ["effects"], everything: ["effects", "points"] };
const GOALS = [
  ["everything", "N'importe quel objet", "environ 3 parties sur 4"],
  ["effects", "Un objet à effet", "environ 1 partie sur 2"],
];
/** Some of the objects of coefficient 5 or 6 that the player can find. */
const EXAMPLES = { everything: [1076, 17, 1002, 112], effects: [112, 34, 97, 106] };
const SPARKLES = 5;
/** The player reads the keys at a glance. */
const NAME_OF_A_KEY = /(?<=touche )([A-Z])\b/;
/** Before, a surprise spoils the search: the player can only start again. */
const STEPS_WITH_SURPRISES = ["kill", "leave"];

const levels = Object.fromEntries(Object.entries(catalogue.levels).map(([number, level]) => [number, new Level(level)]));
const everyObject = new Map([...catalogue.effects, ...catalogue.points].map((object) => [object.id, object]));
const element = (id) => document.getElementById(id);

/** What the player told. Each answer is a group of events, so that one click on « Retour » takes it back. */
let game;
let search = null;

function newGame(kept = {}) {
  return { hasStarted: false, firstLevel: FIRST_LEVEL, answers: [], kinds: "everything", missingFamilies: [], ...kept };
}

function stock() {
  return Stock.ofEveryQuest(catalogue).without(game.missingFamilies);
}

/* The search runs while the player goes on */

function journeyNow() {
  const events = game.answers.flatMap(({ events }) => events);
  const journey = new Journey(game.firstLevel, events, { levels, stock: stock() });
  if (!search?.states?.length) return journey;
  return journey.answered(new Journey(game.firstLevel, cluesAmong(events), { levels, stock: stock() }), search.states);
}

function searchIfTheCluesChanged() {
  const clues = new Journey(game.firstLevel, cluesAmong(game.answers.flatMap(({ events }) => events)), { levels, stock: stock() });
  const key = JSON.stringify([game.firstLevel, clues.events, game.missingFamilies]);
  if (search?.key === key) return;
  search = null;
  const isComplete = nextStep(clues.situation, rules()).kind === "kill";
  if (isComplete && isWorthASearch(clues.situation, stock())) searchForTheDice(key, clues.situation);
}

async function searchForTheDice(key, situation) {
  const mine = { key, progress: 0, states: null };
  search = mine;
  const lookFor = (request) =>
    searchEverywhere(request, {
      startWorker,
      workers: Math.min(MOST_WORKERS, navigator.hardwareConcurrency || 2),
      tellProgress: (progress) => {
        mine.progress = progress;
        if (search === mine) element("search-progress")?.setAttribute("value", progress);
      },
    });
  const request = requestFor(situation, game.missingFamilies);
  let states = await lookFor(request);
  if (states.length === 0 && request.by === "letters") states = await lookFor({ ...request, mayBeBored: true });
  if (search !== mine) return;
  mine.states = states;
  showWithoutLosingWhatIsTyped();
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

function rules() {
  return {
    levels,
    stock: stock(),
    wanted: { kinds: KINDS[game.kinds], rarities: RARITIES },
    isSearching: search !== null && search.states === null,
    hasFailed: search?.states?.length === 0,
  };
}

/* What the player answers */

function answer(noted, ...events) {
  game.answers = [...game.answers, { noted, events }];
  show();
}

function win(object) {
  game.answers = [...game.answers, { noted: `${nameOf(object)} est là`, events: [{ type: "won" }], prize: object.id }];
  show();
}

function goBack() {
  if (game.answers.length > 0) game.answers = game.answers.slice(0, -1);
  else game = newGame({ kinds: game.kinds, missingFamilies: game.missingFamilies });
  show();
}

function startAgain() {
  search = null;
  game = newGame({ kinds: game.kinds, missingFamilies: game.missingFamilies });
  show();
}

function startFrom(level) {
  search = null;
  game = { ...game, hasStarted: true, firstLevel: level, answers: [] };
  show();
}

/* One step at a time */

let shownKind = null;

function show() {
  if (game.hasStarted) searchIfTheCluesChanged();
  const { situation } = journeyNow();
  const step = game.hasStarted ? nextStep(situation, rules()) : { kind: "start" };
  const content = CARDS[step.kind](step, situation);
  element("card").replaceChildren(...content);
  poseIgor(element("igor"), step.kind);
  showAroundTheCard(step, situation);
  element("surprises").hidden = !STEPS_WITH_SURPRISES.includes(step.kind);
  element("surprises").open = false;
  shownKind = step.kind;
  const title = element("card").querySelector("h2");
  title.tabIndex = -1;
  title.focus({ preventScroll: true });
  scrollTo({ top: 0 });
}

function showAroundTheCard(step, situation) {
  element("progress-line").replaceChildren(...progressOf(step, situation));
  element("below-card").hidden = !game.hasStarted;
  element("new-game").hidden = !game.hasStarted || ["won", "over"].includes(step.kind);
  const noted = game.answers.at(-1)?.noted;
  element("noted").textContent = noted ? `Noté : ${noted}` : "";
  save();
}

/** The end of the search, or a surprise, must not empty what the player is typing. */
function showWithoutLosingWhatIsTyped() {
  const { situation } = journeyNow();
  const step = nextStep(situation, rules());
  if (shownKind === step.kind && isBeingTyped()) showAroundTheCard(step, situation);
  else show();
}

function isBeingTyped() {
  return [...element("card").querySelectorAll("input, .stepper")].some((field) => field.offsetParent !== null);
}

function tellASurprise({ label, event }) {
  game.answers = [...game.answers, { noted: label, events: [event] }];
  element("surprises").open = false;
  showWithoutLosingWhatIsTyped();
}

const CARDS = {
  start: () => [
    title("Je te dis quoi faire, une étape à la fois"),
    list(
      "Dans les options du jeu, coupe les détails et les tremblements.",
      "Vérifie avec la touche F que le jeu tourne à 40 images par seconde.",
      "Pour me répondre, mets le jeu en pause avec la touche P. Rien ne presse.",
    ),
    choiceOfTheObject(),
    questions("Je n'ai pas fini toutes les quêtes", "Décoche celles qui te manquent : leurs objets ne peuvent pas apparaître.", ...questBoxes()),
    main(`J'entre au niveau ${FIRST_LEVEL}`, () => startFrom(FIRST_LEVEL)),
  ],

  effect: () => [
    title("Quel objet apparaît à 8 secondes ?"),
    hint("Bouge, ne pose aucune bombe et ne prends pas l'objet. Dès que tu le vois, mets en pause et touche son image."),
    ...objectPicker("effects", "effect"),
  ],

  letter: ({ number }, { level, expected, hesitates, phase }) => [
    title(number === 1 ? "Où se pose la lettre ?" : "Où se pose la lettre suivante ?"),
    hint(`Elle tombe à ${number * 10} secondes. Clique à l'endroit où elle se pose. ${number === 1 ? "Ne prends pas l'objet, ne pose aucune bombe." : "Toujours aucune bombe."}`),
    ...(number === 1 && phase === "arrived" && expected && !hesitates ? [whatMustAppear(expected)] : []),
    boardOf(level, levels[level], (cell) => answer(`lettre de ${number * 10} s`, { type: "fall", cell })),
    quiet("Je ne l'ai pas vue", () => answer("lettre pas vue", { type: "fall", cell: null })),
  ],

  letterName: () => {
    const letters = make("div", { className: "letters" });
    letters.append(...catalogue.letters.map(({ name }) => letterButton(name)));
    return [
      title("C'était quelle lettre ?"),
      letters,
      quiet("Je ne sais pas", () => answer("lettre inconnue", { type: "sighting", sighting: { letter: null } })),
    ];
  },

  points: () => [
    title("Quel objet apparaît à 12 secondes ?"),
    hint("C'est l'objet à points, l'autre objet du niveau. Ne pose toujours aucune bombe."),
    ...objectPicker("points", "points"),
  ],

  kill: ({ enemies, isHurried }) => {
    const bombs = stepper("Bombes explosées", "bomb");
    const landings = stepper("Ennemi gelé retombé sur une plateforme", "frozen-cherry");
    const letters = stepper("Lettres tombées pendant le combat", bubbleOf("C", SMALL));
    const fight = (deaths) => ({ bombs: bombs.count, landings: landings.count, letters: letters.count, deaths });
    const done = main("C'est fait", () => answer(fightInWords(fight(enemies)), ...afterAFight(fight(enemies))));
    bombs.whenChanged = () => { done.disabled = bombs.count === 0; };
    bombs.whenChanged();
    const tooLate = () => answer("trop tard pour finir avant les étoiles", ...afterAFight(fight(0)), { type: "late" });
    return [
      title(isHurried ? `Vite : ${orderToKill(enemies).toLowerCase()}` : orderToKill(enemies)),
      hint(isHurried ? "Finis avant 8 secondes, puis mets en pause. Compte tes bombes." : "Compte tes bombes. Quand c'est fini, mets en pause et reste dans le niveau."),
      bombs.node,
      landings.node,
      ...(isHurried ? [] : [letters.node]),
      done,
      ...(isHurried ? [quiet("Il est plus de 8 secondes et je n'ai pas fini", tooLate)] : []),
    ];
  },

  leave: ({ bombs, route }, { level }) => {
    const leave = (count) => answer(`${countOfBombs(count)}, niveau ${level + 1}`, ...Array(count).fill({ type: "bomb" }), { type: "departure" });
    const another = make("div", { className: "stack", hidden: true });
    const exploded = stepper("Bombes explosées en tout", "bomb", bombs);
    another.append(exploded.node, main(`Je suis au niveau ${level + 1}`, () => leave(exploded.count)));
    const done = main(`C'est fait, je suis au niveau ${level + 1}`, () => leave(bombs));
    const change = quiet(bombs > 0 ? "J'en ai fait exploser un autre nombre" : "J'ai quand même fait exploser des bombes", () => {
      another.hidden = false;
      change.hidden = done.hidden = true;
    });
    return [
      bombs > 0 ? titleWithANumber(orderToLeave(bombs), bombs) : title(orderToLeave(bombs)),
      hint(bombs > 0 ? "Pas une de plus, pas une de moins. Bouge entre les bombes." : "Sans poser de bombe."),
      ...(bombs > 0 && level === LEVEL_OF_THE_RAY ? [warning("Ne traverse pas le rayon bleu, en bas à gauche : les bombes bleues ne comptent pas.")] : []),
      ...(route && !route.isCalm ? [warning("La boule de feu arrivera avant la fin. Esquive-la : si Igor meurt, le compte est faux.")] : []),
      done,
      change,
      another,
    ];
  },

  promise: ({ object }) => [
    title("Regarde : ton objet arrive"),
    prize(object),
    hint(`Il doit apparaître ici, à ${catalogue.effects.includes(everyObject.get(object.id)) ? 8 : 12} secondes.`),
    main("C'est lui !", () => win(object)),
    quiet("Non, c'est un autre objet", () => answer("un autre objet est apparu", { type: "denied" })),
  ],

  won: (_, { level }) => [
    title("Et voilà, coeff 5 ou plus !"),
    prize(everyObject.get(game.answers.at(-1).prize), { isFree: true }),
    ...(level <= LAST_LEVEL
      ? [main("Viser le suivant", () => answer("on continue", { type: "onward" })), quiet("Nouvelle partie", startAgain)]
      : [main("Nouvelle partie", startAgain)]),
  ],

  wait: () => [title("Je cherche encore"), hint("Reste en pause quelques secondes.")],

  lost: (_, { level }) => [
    title("Je ne sais plus où on en est"),
    hint("Tes réponses ne vont pas ensemble. Une lettre est peut-être mal placée, ou une bombe oubliée."),
    main("Corriger ma dernière réponse", goBack),
    ...(level < LAST_LEVEL
      ? [act(`Repartir de zéro au niveau ${level + 1}`, () => startFrom(level + 1)), hint("Finis ce niveau, puis clique en entrant dans le suivant.")]
      : [act("Nouvelle partie", startAgain)]),
  ],

  over: () => [
    title("On ne peut plus viser à partir d'ici"),
    hint("Les pommes du niveau 7 font avancer le hasard sans arrêt."),
    main("Nouvelle partie", startAgain),
  ],
};

function progressOf({ kind, route }, { level, hesitates, phase }) {
  if (kind === "start") return [];
  const parts = [make("strong", { textContent: `Niveau ${level}` })];
  if (search && search.states === null) {
    parts.push("Je calcule, continue", make("progress", { id: "search-progress", max: 1, value: search.progress }));
  } else if (["promise", "won", "lost", "over"].includes(kind)) {
    return parts;
  } else if (phase === "searching" || hesitates) {
    parts.push("Je me repère grâce à tes réponses");
  } else if (route) {
    const aim = make("span", { className: "aim" });
    aim.append(make("span", { className: "label", textContent: "Objectif :" }), pictureOf(route.object, SMALL), `${nameOf(route.object)}, niveau ${route.stages.at(-1).level + 1}`);
    parts.push(aim);
  } else if (["letter", "kill", "leave"].includes(kind)) {
    parts.push("On cherche un objet à portée");
  }
  return parts;
}

/** A glance at the object is enough to know that the count is right. */
function whatMustAppear({ effect }) {
  const check = make("div", { className: "check" });
  const object = everyObject.get(effect);
  check.append("À 8 secondes, tu dois voir", pictureOf(object, SMALL), nameOf(object), quiet("Ce n'est pas lui", () => answer("un autre objet est apparu", { type: "denied" })));
  return check;
}

function objectPicker(kind, clue) {
  const tell = (object) => answer(object ? nameOf(object) : "objet pas vu", { type: "sighting", sighting: { [clue]: object?.id ?? null } });
  const objects = make("div", { className: "objects" });
  const drawn = stock()[kind].candidates.toSorted((one, other) => one.rarity - other.rarity);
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

function choiceOfTheObject() {
  const choice = make("fieldset");
  choice.append(make("legend", { textContent: "Je cherche un coeff 5 ou 6" }));
  for (const [kinds, label, chance] of GOALS) {
    const input = make("input", { type: "radio", name: "kinds", id: `kinds-${kinds}`, checked: game.kinds === kinds });
    input.addEventListener("change", () => { game.kinds = kinds; save(); });
    const text = make("span", { textContent: label });
    text.append(make("small", { textContent: chance }));
    const examples = make("span", { className: "examples" });
    examples.append(...EXAMPLES[kinds].map((id) => pictureOf({ id }, MEDIUM)));
    const goal = labelled(input, text);
    goal.classList.add("goal");
    goal.append(examples);
    choice.append(goal);
  }
  return choice;
}

function questBoxes() {
  const quests = new Map([...catalogue.effects, ...catalogue.points].map(({ family, quest }) => [family, quest]));
  return [...quests].map(([family, quest]) => {
    const input = make("input", { type: "checkbox", id: `quest-${family}`, checked: !game.missingFamilies.includes(family) });
    input.addEventListener("change", () => {
      const others = game.missingFamilies.filter((missing) => missing !== family);
      game.missingFamilies = input.checked ? others : [...others, family];
      save();
    });
    return labelled(input, quest);
  });
}

function questions(summary, explanation, ...boxes) {
  const details = make("details");
  details.append(make("summary", { textContent: summary }), make("p", { textContent: explanation }), ...boxes);
  return details;
}

function labelled(input, text) {
  const label = make("label", { className: "choice" });
  label.append(input, text);
  return label;
}

function letterButton(name) {
  const letter = letterOnTheBubble(name);
  const button = act("", () => answer(`lettre ${letter}`, { type: "sighting", sighting: { letter: name } }));
  button.setAttribute("aria-label", letter);
  button.append(bubbleOf(name, MEDIUM));
  return button;
}

/** With the drawing of what it counts. */
function stepper(label, drawing, count = 0) {
  const node = make("div", { className: "stepper", role: "group", ariaLabel: label });
  const output = make("output", { textContent: count });
  const keys = make("div", { className: "keys" });
  const counter = { node, count, whenChanged: () => {} };
  const add = (change) => {
    counter.count = Math.max(0, counter.count + change);
    output.textContent = counter.count;
    counter.whenChanged();
  };
  const less = act("", () => add(-1), "less");
  const more = act("", () => add(1), "more");
  less.setAttribute("aria-label", `Un de moins : ${label}`);
  more.setAttribute("aria-label", `Un de plus : ${label}`);
  keys.append(less, output, more);
  const counted = typeof drawing === "string" ? drawingOf(drawing, { height: SMALL }) : drawing;
  node.append(counted, make("span", { textContent: label }), keys);
  return counter;
}

/** The object waits in the ice, which breaks when the player finds it. */
function prize(object, { isFree = false } = {}) {
  const node = make("div", { className: isFree ? "prize free" : "prize" });
  const ice = make("div", { className: "ice" });
  ice.append(pictureOf(object, LARGE), make("span", { className: "shard" }), make("span", { className: "shard" }));
  if (isFree) ice.append(...Array.from({ length: SPARKLES }, () => Object.assign(drawingOf("sparkle"), { className: "sparkle" })));
  node.append(ice, make("p", { textContent: `${nameOf(object)}, coeff ${object.rarity}` }));
  return node;
}

function nameOf({ id }) {
  return everyObject.get(id).name.trim();
}

function withoutAccents(text) {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

function make(tag, properties = {}) {
  return Object.assign(document.createElement(tag), properties);
}

const title = (textContent) => make("h2", { textContent });
/** The player reads the number from afar, in the middle of a game. */
function titleWithANumber(text, number) {
  const [before, after] = text.split(` ${number} `);
  const node = title("");
  node.append(before, " ", numberOfBombs(number), " ", after);
  return node;
}

function numberOfBombs(number) {
  const node = make("span", { className: "number", textContent: number });
  node.append(drawingOf("bomb"));
  return node;
}

const hint = (textContent) => make("p", { className: "hint", textContent });
const warning = (textContent) => make("p", { className: "warning", textContent });
const main = (label, action) => act(label, action, "main");
const quiet = (label, action) => act(label, action, "quiet");

function list(...lines) {
  const node = make("ol");
  node.append(
    ...lines.map((line) => {
      const item = make("li");
      const [before, key, after] = line.split(NAME_OF_A_KEY);
      item.append(before, ...(key ? [make("kbd", { textContent: key }), after] : []));
      return item;
    }),
  );
  return node;
}

function act(label, action, className = "") {
  const button = make("button", { type: "button", textContent: label, className });
  button.addEventListener("click", action);
  return button;
}

/* What never changes, and what stays when the page is closed */

function drawWhatNeverChanges() {
  element("new-game").addEventListener("click", startAgain);
  element("back").addEventListener("click", goBack);
  element("surprise-buttons").append(...SURPRISES.map((surprise) => act(surprise.label, () => tellASurprise(surprise))));
  element("catalogue").append(
    ...CATALOGUE.map(({ what, rolls }) => {
      const row = make("tr");
      row.append(make("td", { textContent: what }), make("td", { textContent: rolls }));
      return row;
    }),
  );
}

function save() {
  try {
    localStorage.setItem(SAVED_GAME, JSON.stringify(game));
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

function begin(kept) {
  game = newGame(kept?.answers ? kept : savedGame());
  show();
}

drawWhatNeverChanges();
loadEveryPose();
const hot = window.claude?.hot;
hot?.snapshot?.(() => game);
if (hot?.ready) hot.ready(begin);
else begin(hot?.data);
