import { boardOf } from "./board.js";
import catalogue from "./catalogue.js";
import { Chances } from "./chances.js";
import { afterADeath, afterAFight, afterALetter, isSearching, nextStep } from "./coach.js";
import { Journey, isBlind } from "./journey.js";
import { Level } from "./level.js";
import { bubbleOf, pictureOf } from "./pictures.js";
import { searchEverywhere } from "./pool.js";
import { addressOfTheProfile, itemsIn, playerIn } from "./profile.js";
import { livesAtTheStart, questsMissingWith } from "./quests.js";
import { keyOf } from "./scan.js";
import { drawingOf, loadEveryPose, poseIgor } from "./scenery.js";
import { Stock } from "./stock.js";
import { CATALOGUE, SURPRISES, countOfBombs, fightInWords, leftInWords, letterOnTheBubble, livesInWords, missingInWords, orderToDie, orderToKill, orderToLeave, whenToKill } from "./words.js";

const FIRST_LEVEL = 2;
const LAST_LEVEL = 6;
const LEVEL_OF_THE_RAY = 6;
const LEVEL_OF_THE_TRAP = 3;
const TRAP = "Ne reste pas là où tu arrives, en haut au milieu : l'objet de 12 secondes apparaît dessus et tu le prendrais.";
const MOST_WORKERS = 8;
/** The stars of the effect object are over when it falls. */
const LETTER_TO_WAIT_FOR = 2;
const SAVED_GAME = "coeff-5-coach";
/** A game saved by an older page tells its events in another way. */
const VERSION = 6;
const LARGE = 104;
const MEDIUM = 56;
const SMALL = 32;
const RARITIES = [5, 6];
const KINDS = { effects: ["effects"], everything: ["effects", "points"] };
const GOALS = [
  ["everything", "N'importe quel objet", "environ 1 partie sur 2"],
  ["effects", "Un objet à effet", "environ 1 partie sur 4"],
];
/** Some of the objects of coefficient 5 or 6 that the player can find. */
const EXAMPLES = { everything: [1076, 17, 1002, 112], effects: [112, 34, 97, 106] };
const SPARKLES = 5;
/** Nobody counts farther than that without mistakes. */
const BOMBS_OF_A_SERIES = 10;
/** The player reads the keys at a glance. */
const NAME_OF_A_KEY = /(?<=touche )([A-Z])\b/;
/** Before, a surprise spoils the search: the player can only start again. */
const STEPS_WITH_SURPRISES = ["kill", "leave"];

const levels = Object.fromEntries(Object.entries(catalogue.levels).map(([number, level]) => [number, new Level(level)]));
const everyObject = new Map([...catalogue.effects, ...catalogue.points].map((object) => [object.id, object]));
const element = (id) => document.getElementById(id);

/** `missingQuests` is null until the player tells them, and `livesToLose` until they want to keep some lives. */
const DEFAULT_CHOICES = { kinds: "everything", missingQuests: null, livesToLose: null, asksForPlaces: true };

/** What the player told. Each answer is a group of events, so that one click on « Retour » takes it back. */
let game;
let search = null;

function newGame(kept = {}) {
  return { version: VERSION, hasStarted: false, answers: [], ...DEFAULT_CHOICES, ...kept };
}

function stock() {
  return Stock.without(missingQuests());
}

/** The page only shows them once the player told them: nobody can start before. */
function missingQuests() {
  return game.missingQuests ?? [];
}

/** By default, all the lives that the quests give: no game goes far enough to miss them. */
function livesToLose() {
  return game.livesToLose ?? livesAtTheStart(missingQuests());
}

/* The search runs while the player goes on */

/** What the searches found, by the key of their request. */
const findings = new Map();
let told = null;

/** Goes on from the last journey, unless the player took an answer back. */
function journeyNow() {
  const events = game.answers.flatMap(({ events }) => events);
  const isTheSameStart = told !== null && told.events.length <= events.length && told.events.every((event, index) => event === events[index]);
  const start = isTheSameStart ? told : Journey.at(FIRST_LEVEL, { levels, stock: stock(), missingQuests: missingQuests(), findings, asksForPlaces: game.asksForPlaces });
  told = events.slice(start.events.length).reduce((journey, event) => journey.with(event), start);
  return told;
}

function searchIfThereAreNewClues() {
  const { situation } = journeyNow();
  if (!isSearching(situation)) {
    search = null;
    return;
  }
  const key = keyOf(situation.request);
  if (search?.key !== key) searchForTheDice(key, situation.request);
}

async function searchForTheDice(key, request) {
  const mine = { key, progress: 0 };
  search = mine;
  const found = await searchEverywhere(request, {
    startWorker,
    workers: Math.min(MOST_WORKERS, navigator.hardwareConcurrency || 2),
    tellProgress: (progress) => {
      mine.progress = progress;
      if (search === mine) element("search-progress")?.setAttribute("value", progress);
    },
  });
  findings.set(key, Chances.among(found));
  if (search !== mine) return;
  search = null;
  told = null;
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
  return { levels, stock: stock(), wanted: { kinds: KINDS[game.kinds], rarities: RARITIES }, missingQuests: missingQuests(), livesToLose: game.keepsTheirLives ? 0 : livesToLose(), asksForPlaces: game.asksForPlaces };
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
  else game = newGame(choices());
  show();
}

function startAgain() {
  search = null;
  told = null;
  game = newGame(choices());
  show();
}

/** What the player chose before the game stays for the next one. */
function choices() {
  const { kinds, missingQuests, livesToLose, asksForPlaces } = game;
  return { kinds, missingQuests, livesToLose, asksForPlaces };
}

function start() {
  told = null;
  game = { ...game, hasStarted: true, answers: [] };
  show();
}

/* One step at a time */

let shownKind = null;

function show() {
  if (game.hasStarted) searchIfThereAreNewClues();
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

function tellASurprise({ label, type }) {
  game.answers = [...game.answers, { noted: label, events: [{ type }] }];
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
    questsOfThePlayer(),
    choiceOfTheObject(),
    ...(game.missingQuests === null ? [] : [choiceOfTheLives()]),
    choiceOfThePlaces(),
    ...wayToStart(),
  ],

  effect: (_, { level }) => [
    title("Quel objet apparaît à 8 secondes ?"),
    hint("Bouge, ne pose aucune bombe et ne prends pas l'objet. Dès que tu le vois, mets en pause et touche son image."),
    ...(level === LEVEL_OF_THE_TRAP ? [warning(TRAP)] : []),
    ...objectPicker("effects", "effect"),
  ],

  letter: ({ number }, situation) => {
    const { level, expected, isSure, phase, lastDeath } = situation;
    const isTheFirstSinceADeath = lastDeath.seconds > 0 && number === lastDeath.falls + 1;
    const moment = lastDeath.seconds > 0 ? (isTheFirstSinceADeath ? "La première qui apparaît après ton retour." : "Celle qui tombe ensuite.") : `Celle de ${number * 10} secondes.`;
    const tell = (noted, cell) => answer(noted, ...afterALetter(number, cell, situation));
    return [
      title(number > 1 && situation.falls.length === number - 1 ? "Où se pose la lettre suivante ?" : "Où se pose la lettre ?"),
      hint(`${moment} ${isBlind(situation) && game.asksForPlaces ? "Clique sur la bonne case, ou juste à côté." : "Clique à peu près au bon endroit, ça suffit."} Bouge en attendant, sans poser de bombe ni prendre d'objet.`),
      ...(isTheFirstSinceADeath ? [warning("Une lettre est déjà là quand Igor revient ? Ignore-la. Elle disparaît, et la bonne apparaît 2 secondes après.")] : []),
      ...(phase === "arrived" && isSure && expected && situation.promise === "open" ? [whatMustAppear(expected)] : []),
      boardOf(level, levels[level], (cell) => tell(lastDeath.seconds > 0 ? "lettre" : `lettre de ${number * 10} s`, cell)),
      quiet("Je ne l'ai pas vue", () => tell("lettre pas vue", null)),
      quiet("L'ennemi est déjà mort", () => answer("ennemi mort avant la lettre", { type: "clearedEarly" })),
    ];
  },

  letterName: () => {
    const letters = make("div", { className: "letters" });
    letters.append(...catalogue.letters.map(({ name }) => letterButton(name)));
    return [
      title("Quelle est la lettre de 10 secondes ?"),
      letters,
      quiet("Je ne sais pas", () => answer("lettre inconnue", { type: "sighting", sighting: { letter: null } })),
    ];
  },

  points: (_, { level }) => [
    title("Quel objet apparaît à 12 secondes ?"),
    hint("C'est l'objet à points, l'autre objet du niveau. Ne pose toujours aucune bombe."),
    ...(level === LEVEL_OF_THE_TRAP ? [warning(TRAP)] : []),
    ...objectPicker("points", "points"),
  ],

  kill: ({ enemies, isHurried, isAfterTheStars, isExact }, situation) => {
    const isBackFromADeath = situation.lastDeath.seconds > 0;
    const bombs = stepper(isBackFromADeath ? "Toutes tes bombes depuis ta mort" : "Toutes tes bombes dans ce niveau", "bomb");
    const landings = stepper("Fois où l'ennemi gelé s'est reposé sur une plateforme", "frozen-cherry");
    const letters = stepper(isAfterTheStars ? "Autres lettres, après celle de 20 secondes" : "Lettres tombées pendant le combat", bubbleOf("C", SMALL));
    const fight = (deaths) => ({ bombs: bombs.count, landings: isExact ? landings.count : null, letters: letters.count, deaths });
    const secondLetter = isAfterTheStars ? afterALetter(LETTER_TO_WAIT_FOR, null, situation) : [];
    const done = main("C'est fait", () => answer(fightInWords(fight(enemies)), ...secondLetter, ...afterAFight(fight(enemies))));
    bombs.whenChanged = () => { done.disabled = bombs.count === 0; };
    bombs.whenChanged();
    const tooLate = () => answer("trop tard pour finir avant 8 secondes", ...afterAFight({ ...fight(0), landings: 0 }), { type: "late" });
    return [
      title(whenToKill({ isHurried, isAfterTheStars }, orderToKill(enemies))),
      hint(`${isHurried ? "Finis avant 8 secondes si tu peux, puis mets en pause." : "Quand c'est fini, mets en pause et reste dans le niveau."} Compte chaque bombe depuis ${isBackFromADeath ? "ta mort" : "ton entrée"}, celles qui touchent l'ennemi aussi.`),
      bombs.node,
      ...(isExact ? [landings.node, hint("Parti droit dans le vide : 0. S'il se pose, même un instant avant de glisser, compte 1 à chaque fois.")] : []),
      ...(isHurried ? [] : [letters.node]),
      done,
      ...(isAfterTheStars ? [quiet("Tout est mort avant la lettre de 20 secondes", () => answer("mort avant la lettre de 20 s", { type: "clearedEarly" }))] : []),
      ...(isHurried ? [quiet("Il est plus de 8 secondes et je n'ai pas fini", tooLate)] : []),
    ];
  },

  die: ({ bombs, enemies }) => [
    bombs > 0 ? titleWithANumber(orderToDie(bombs), bombs) : title(orderToDie(bombs)),
    hint(`${bombs > 0 ? "À quelques bombes près, ça va : la lettre d'après me recale. " : ""}Quand Igor meurt, la boule de feu te laisse une minute de plus dans le niveau. ${enemies === 1 ? "Garde l'ennemi en vie, et pose tes bombes loin de lui." : "Garde les ennemis en vie, et pose tes bombes loin d'eux."}`),
    ...(bombs > BOMBS_OF_A_SERIES ? [seriesOf(bombs, "attends la boule de feu")] : []),
    ...waysToTellTheBombs(bombs, "C'est fait, la boule de feu m'a tué", (count) => answer(`${countOfBombs(count)} à peu près, une vie en moins`, ...afterADeath({ bombs: count })), "J'en ai fait exploser bien plus ou bien moins"),
    quiet(enemies === 1 ? "J'ai tué l'ennemi" : "J'ai tué les ennemis", () => answer("ennemis morts trop tôt", { type: "aboutBombs", count: bombs }, ...afterAFight({ bombs: 0, letters: 0, deaths: enemies }))),
    quiet("Je ne veux plus perdre de vie", () => { game.keepsTheirLives = true; show(); }),
  ],

  leave: ({ bombs, route }, { level }) => {
    const leave = (count) => answer(`${countOfBombs(count)}, niveau ${level + 1}`, ...Array(count).fill({ type: "bomb" }), { type: "departure" });
    return [
      bombs > 0 ? titleWithANumber(orderToLeave(bombs), bombs) : title(orderToLeave(bombs)),
      hint(bombs > 0 ? "Pas une de plus, pas une de moins. Bouge entre les bombes." : "Sans poser de bombe."),
      ...(bombs > BOMBS_OF_A_SERIES ? [seriesOf(bombs, "sors du niveau")] : []),
      ...(bombs > 0 && level === LEVEL_OF_THE_RAY ? [warning("Ne traverse pas le rayon bleu, en bas à gauche : les bombes bleues ne comptent pas.")] : []),
      ...(route && !route.isCalm ? [warning("La boule de feu arrivera avant la fin. Esquive-la : si Igor meurt, le compte est faux.")] : []),
      ...waysToTellTheBombs(bombs, `C'est fait, je suis au niveau ${level + 1}`, leave),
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

  over: () => [
    title("On ne peut plus viser à partir d'ici"),
    hint("Les pommes du niveau 7 font avancer le hasard sans arrêt."),
    main("Nouvelle partie", startAgain),
  ],
};

function progressOf({ kind, route }, { level, isSure, phase }) {
  if (kind === "start") return [];
  const parts = [make("strong", { textContent: `Niveau ${level}` })];
  if (search) {
    parts.push("Je calcule, continue", make("progress", { id: "search-progress", max: 1, value: search.progress }));
  } else if (["promise", "won", "over"].includes(kind)) {
    return parts;
  } else if (phase === "lost") {
    parts.push("Je me recale au prochain niveau");
  } else if (!isSure) {
    parts.push("Je me repère grâce à tes réponses");
  } else if (route) {
    const aim = make("span", { className: "aim" });
    aim.append(make("span", { className: "label", textContent: "Objectif :" }), pictureOf(route.object, SMALL), `${nameOf(route.object)}, niveau ${route.stages.at(-1).level + 1}`);
    parts.push(aim);
  } else if (["letter", "kill", "die", "leave"].includes(kind)) {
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

function choiceOfTheLives() {
  const most = livesAtTheStart(missingQuests());
  const lives = stepper("Vies que tu veux bien perdre", drawingOf("igor-falls", { height: SMALL }), livesToLose(), most);
  lives.whenChanged = () => { game.livesToLose = lives.count; save(); };
  const choice = make("div", { className: "lives" });
  choice.append(lives.node, hint(`D'après tes quêtes, tu commences avec ${livesInWords(most)}. Mourir te donne une minute de bombes en plus dans le même niveau. Je te le demande seulement quand un objet est à portée. Sans vie à perdre, tu as au moins trois fois moins de chances.`));
  return choice;
}

function choiceOfThePlaces() {
  const input = make("input", { type: "checkbox", id: "asks-for-places", checked: game.asksForPlaces });
  input.addEventListener("change", () => { game.asksForPlaces = input.checked; save(); });
  const text = make("span", { textContent: "Montrer aussi où tombent les premières lettres" });
  text.append(make("small", { textContent: "un peu plus de chances, mais il faut viser à une case près. Décoche pour dire seulement le nom des lettres." }));
  return labelled(input, text);
}

/* The quests, which decide what can appear */

/** Why the last profile could not be read. */
let troubleWithTheProfile = null;

function wayToStart() {
  const enter = main(`J'entre au niveau ${FIRST_LEVEL}`, start);
  enter.disabled = game.missingQuests === null;
  return enter.disabled ? [enter, hint("Donne d'abord ton profil, plus haut : sans tes quêtes, mes calculs seraient faux.")] : [enter];
}

function questsOfThePlayer() {
  const quests = make("fieldset", { className: "quests" });
  quests.append(make("legend", { textContent: "Tes quêtes" }), ...(game.missingQuests === null ? waysToTellTheQuests() : missingOnes()));
  return quests;
}

function waysToTellTheQuests() {
  const field = make("label", { className: "search-field", textContent: "Colle ici ta page de profil, ou son lien" });
  const input = make("input", { type: "text", id: "profile", autocomplete: "off", inputMode: "url" });
  input.addEventListener("change", () => readTheProfile(input.value));
  field.append(input);
  const saved = make("label", { className: "file", textContent: "Ou choisis la page enregistrée (Ctrl + S)" });
  const file = make("input", { type: "file", id: "saved-profile", accept: ".html,.htm,.json,.txt" });
  file.addEventListener("change", async () => readTheProfile(await file.files[0].text()));
  saved.append(file);
  const explanation = hint("Elles décident des objets qui peuvent apparaître. Sur ton profil Eternalfest, fais Ctrl + A puis Ctrl + C, et reviens coller la page ici : je trouve tes quêtes.");
  return [troubleWithTheProfile ?? explanation, field, saved];
}

function missingOnes() {
  const count = game.missingQuests.length;
  const details = make("details", { id: "quests" });
  const missingFirst = catalogue.quests.toSorted((one, other) => game.missingQuests.includes(other.id) - game.missingQuests.includes(one.id));
  details.append(make("summary", { textContent: "Voir ou corriger" }), make("p", { textContent: "Coche celles que tu as finies." }), ...missingFirst.map(questBox));
  return [hint(missingInWords(count)), details, quiet("Lire un autre profil", () => remember(null))];
}

function questBox({ id, title: name }) {
  const input = make("input", { type: "checkbox", id: `quest-${id}`, checked: !game.missingQuests.includes(id) });
  input.addEventListener("change", () => {
    const others = game.missingQuests.filter((missing) => missing !== id);
    game.missingQuests = input.checked ? others : [...others, id];
    game.livesToLose = null;
    document.querySelector(".lives").replaceWith(choiceOfTheLives());
    save();
  });
  return labelled(input, name);
}

function remember(missing, trouble = null) {
  game.missingQuests = missing;
  game.livesToLose = null;
  troubleWithTheProfile = trouble;
  show();
}

/** From a page, from what the API answers, or from a link when a server can follow it for us. */
async function readTheProfile(text) {
  if (text.trim() === "") return;
  const player = playerIn(text);
  const items = itemsIn(text) ?? (player ? await itemsOf(player) : null);
  remember(items ? questsMissingWith(items) : null, items ? null : troubleWith(player));
}

/** Only serve.py knows this address: elsewhere, a browser cannot read Eternalfest from another site. */
async function itemsOf(player) {
  try {
    const answered = await fetch(`profile/${player}`);
    return answered.ok ? itemsIn(await answered.text()) : null;
  } catch {
    return null;
  }
}

function troubleWith(player) {
  if (!player) return warning("Je n'y trouve pas tes objets. Il me faut toute ta page de profil d'Eternalfest : Ctrl + A puis Ctrl + C.");
  const trouble = warning("D'ici, je n'ai pas le droit de suivre le lien. ");
  const link = make("a", { href: addressOfTheProfile(player), target: "_blank", rel: "noopener", textContent: "Ouvre ton profil" });
  trouble.append(link, ", fais Ctrl + A puis Ctrl + C, et colle la page ici.");
  return trouble;
}

function readWhatIsPasted(event) {
  if (game.hasStarted || game.missingQuests !== null) return;
  event.preventDefault();
  const pasted = ["text/html", "text/plain"].map((type) => event.clipboardData.getData(type));
  readTheProfile(pasted.find((text) => itemsIn(text)) ?? pasted[1]);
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

/** One click when the player did what the card says, and a counter when they did not. */
function waysToTellTheBombs(bombs, label, tell, differs = "J'en ai fait exploser un autre nombre") {
  const another = make("div", { className: "stack", hidden: true });
  const exploded = stepper("Bombes explosées en tout", "bomb", bombs);
  another.append(exploded.node, main(label, () => tell(exploded.count)));
  const done = main(label, () => tell(bombs));
  const change = quiet(bombs > 0 ? differs : "J'ai quand même fait exploser des bombes", () => {
    another.hidden = false;
    change.hidden = done.hidden = true;
  });
  return [done, change, another];
}

/** The player ticks each series once it has exploded, so as not to count a long one in their head. */
function seriesOf(bombs, whatIsNext) {
  const node = make("div", { className: "series", role: "group", ariaLabel: "Séries de bombes" });
  const left = make("p", { className: "hint", role: "status" });
  const whole = Array(Math.floor(bombs / BOMBS_OF_A_SERIES)).fill(BOMBS_OF_A_SERIES);
  const rest = bombs % BOMBS_OF_A_SERIES;
  const boxes = [...whole, ...(rest > 0 ? [rest] : [])].map((count, index) => {
    const input = make("input", { type: "checkbox", id: `series-${index}` });
    const label = make("label");
    label.append(input, String(count));
    return { input, label, count };
  });
  const tellWhatIsLeft = () => {
    left.textContent = leftInWords(boxes.filter(({ input }) => !input.checked).reduce((sum, { count }) => sum + count, 0), whatIsNext);
  };
  for (const { input } of boxes) input.addEventListener("change", tellWhatIsLeft);
  tellWhatIsLeft();
  const keys = make("div", { className: "keys" });
  keys.append(...boxes.map(({ label }) => label));
  node.append(keys, left);
  return node;
}

/** With the drawing of what it counts. */
function stepper(label, drawing, count = 0, most = Infinity) {
  const node = make("div", { className: "stepper", role: "group", ariaLabel: label });
  const output = make("output", { textContent: count });
  const keys = make("div", { className: "keys" });
  const counter = { node, count, whenChanged: () => {} };
  const add = (change) => {
    counter.count = Math.min(most, Math.max(0, counter.count + change));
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
  addEventListener("paste", readWhatIsPasted);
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

/** They stay true when the page changes. */
function questsOf({ missingQuests = null }) {
  return { missingQuests };
}

function begin(kept) {
  const saved = savedGame();
  game = newGame([kept, saved].find((known) => known?.version === VERSION) ?? questsOf(saved));
  show();
}

drawWhatNeverChanges();
loadEveryPose();
const hot = window.claude?.hot;
hot?.snapshot?.(() => game);
if (hot?.ready) hot.ready(begin);
else begin(hot?.data);
