/** What the player reads and answers at each step of the game. A new step only needs a new card here. */
import catalogue from "../domain/catalogue.js";
import { afterADeath, afterAFight, afterALetter } from "../domain/coach.js";
import { isBlind } from "../domain/journey.js";
import { boardOf } from "./board.js";
import { seriesOf, waysToTellTheBombs } from "./bombs.js";
import { MEDIUM, SMALL, act, hint, main, make, quiet, stepper, title, titleWithANumber, warning } from "./elements.js";
import { nameOf, objectNumbered, objectPicker, prize, secondsBefore } from "./objects.js";
import { bubbleOf, pictureOf } from "./pictures.js";
import { countOfBombs, fightInWords, letterOnTheBubble, orderToDie, orderToKill, orderToLeave, whenToKill } from "./words.js";

const LAST_LEVEL = 6;
const LEVEL_OF_THE_RAY = 6;
const LEVEL_OF_THE_TRAP = 3;
const TRAP = "Ne reste pas là où tu arrives, en haut au milieu : l'objet de 12 secondes apparaît dessus et tu le prendrais.";
/** The stars of the effect object are over when it falls. */
const LETTER_TO_WAIT_FOR = 2;

/** Each card receives the step, the situation and the guide that the answers go to. */
export const CARDS = {
  effect: (_, { level }, guide) => [
    title("Quel objet apparaît à 8 secondes ?"),
    hint("Bouge, ne pose aucune bombe et ne prends pas l'objet. Dès que tu le vois, mets en pause et touche son image."),
    ...(level === LEVEL_OF_THE_TRAP ? [warning(TRAP)] : []),
    ...objectPicker("effects", "effect", guide),
  ],

  letter: ({ number }, situation, guide) => {
    const { level, expected, isSure, phase, lastDeath } = situation;
    const isTheFirstSinceADeath = lastDeath.seconds > 0 && number === lastDeath.falls + 1;
    const moment = lastDeath.seconds > 0 ? (isTheFirstSinceADeath ? "La première qui apparaît après ton retour." : "Celle qui tombe ensuite.") : `Celle de ${number * 10} secondes.`;
    const tell = (noted, cell) => guide.answer(noted, ...afterALetter(number, cell, situation));
    return [
      title(number > 1 && situation.falls.length === number - 1 ? "Où se pose la lettre suivante ?" : "Où se pose la lettre ?"),
      hint(`${moment} ${isBlind(situation) && guide.asksForPlaces ? "Clique sur la bonne case, ou juste à côté." : "Clique à peu près au bon endroit, ça suffit."} Bouge en attendant, sans poser de bombe ni prendre d'objet.`),
      ...(isTheFirstSinceADeath ? [warning("Une lettre est déjà là quand Igor revient ? Ignore-la. Elle disparaît, et la bonne apparaît 2 secondes après.")] : []),
      ...(phase === "arrived" && isSure && expected && situation.promise === "open" ? [whatMustAppear(expected, guide)] : []),
      boardOf(level, guide.levels[level], (cell) => tell(lastDeath.seconds > 0 ? "lettre" : `lettre de ${number * 10} s`, cell)),
      quiet("Je ne l'ai pas vue", () => tell("lettre pas vue", null)),
      quiet("L'ennemi est déjà mort", () => guide.answer("ennemi mort avant la lettre", { type: "clearedEarly" })),
    ];
  },

  letterName: (_step, _situation, guide) => {
    const letters = make("div", { className: "letters" });
    letters.append(...catalogue.letters.map(({ name }) => letterButton(name, guide)));
    return [
      title("Quelle est la lettre de 10 secondes ?"),
      letters,
      quiet("Je ne sais pas", () => guide.answer("lettre inconnue", { type: "sighting", sighting: { letter: null } })),
    ];
  },

  points: (_, { level }, guide) => [
    title("Quel objet apparaît à 12 secondes ?"),
    hint("C'est l'objet à points, l'autre objet du niveau. Ne pose toujours aucune bombe."),
    ...(level === LEVEL_OF_THE_TRAP ? [warning(TRAP)] : []),
    ...objectPicker("points", "points", guide),
  ],

  kill: ({ enemies, isHurried, isAfterTheStars, isExact }, situation, guide) => {
    const isBackFromADeath = situation.lastDeath.seconds > 0;
    const bombs = stepper(isBackFromADeath ? "Toutes tes bombes depuis ta mort" : "Toutes tes bombes dans ce niveau", "bomb");
    const landings = stepper("Fois où l'ennemi gelé s'est reposé sur une plateforme", "frozen-cherry");
    const letters = stepper(isAfterTheStars ? "Autres lettres, après celle de 20 secondes" : "Lettres tombées pendant le combat", bubbleOf("C", SMALL));
    const fight = (deaths) => ({ bombs: bombs.count, landings: isExact ? landings.count : null, letters: letters.count, deaths });
    const secondLetter = isAfterTheStars ? afterALetter(LETTER_TO_WAIT_FOR, null, situation) : [];
    const done = main("C'est fait", () => guide.answer(fightInWords(fight(enemies)), ...secondLetter, ...afterAFight(fight(enemies))));
    bombs.whenChanged = () => { done.disabled = bombs.count === 0; };
    bombs.whenChanged();
    const tooLate = () => guide.answer("trop tard pour finir avant 8 secondes", ...afterAFight({ ...fight(0), landings: 0 }), { type: "late" });
    return [
      title(whenToKill({ isHurried, isAfterTheStars }, orderToKill(enemies))),
      hint(`${isHurried ? "Finis avant 8 secondes si tu peux, puis mets en pause." : "Quand c'est fini, mets en pause et reste dans le niveau."} Compte chaque bombe depuis ${isBackFromADeath ? "ta mort" : "ton entrée"}, celles qui touchent l'ennemi aussi.`),
      bombs.node,
      ...(isExact ? [landings.node, hint("Parti droit dans le vide : 0. S'il se pose, même un instant avant de glisser, compte 1 à chaque fois.")] : []),
      ...(isHurried ? [] : [letters.node]),
      done,
      ...(isAfterTheStars ? [quiet("Tout est mort avant la lettre de 20 secondes", () => guide.answer("mort avant la lettre de 20 s", { type: "clearedEarly" }))] : []),
      ...(isHurried ? [quiet("Il est plus de 8 secondes et je n'ai pas fini", tooLate)] : []),
    ];
  },

  die: ({ bombs, enemies }, _situation, guide) => [
    bombs > 0 ? titleWithANumber(orderToDie(bombs), bombs) : title(orderToDie(bombs)),
    hint(`${bombs > 0 ? "À quelques bombes près, ça va : la lettre d'après me recale. " : ""}Quand Igor meurt, la boule de feu te laisse une minute de plus dans le niveau. ${enemies === 1 ? "Garde l'ennemi en vie, et pose tes bombes loin de lui." : "Garde les ennemis en vie, et pose tes bombes loin d'eux."}`),
    ...seriesOf(bombs, "attends la boule de feu"),
    ...waysToTellTheBombs(bombs, "C'est fait, la boule de feu m'a tué", (count) => guide.answer(`${countOfBombs(count)} à peu près, une vie en moins`, ...afterADeath({ bombs: count })), "J'en ai fait exploser bien plus ou bien moins"),
    quiet(enemies === 1 ? "J'ai tué l'ennemi" : "J'ai tué les ennemis", () => guide.answer("ennemis morts trop tôt", { type: "aboutBombs", count: bombs }, ...afterAFight({ bombs: 0, letters: 0, deaths: enemies }))),
    quiet("Je ne veux plus perdre de vie", () => guide.keepTheOtherLives()),
  ],

  leave: ({ bombs, route }, { level }, guide) => {
    const leave = (count) => guide.answer(`${countOfBombs(count)}, niveau ${level + 1}`, ...Array(count).fill({ type: "bomb" }), { type: "departure" });
    return [
      bombs > 0 ? titleWithANumber(orderToLeave(bombs), bombs) : title(orderToLeave(bombs)),
      hint(bombs > 0 ? "Pas une de plus, pas une de moins. Bouge entre les bombes." : "Sans poser de bombe."),
      ...seriesOf(bombs, "sors du niveau"),
      ...(bombs > 0 && level === LEVEL_OF_THE_RAY ? [warning("Ne traverse pas le rayon bleu, en bas à gauche : les bombes bleues ne comptent pas.")] : []),
      ...(route && !route.isCalm ? [warning("La boule de feu arrivera avant la fin. Esquive-la : si Igor meurt, le compte est faux.")] : []),
      ...waysToTellTheBombs(bombs, `C'est fait, je suis au niveau ${level + 1}`, leave),
    ];
  },

  promise: ({ object }, _situation, guide) => [
    title("Regarde : ton objet arrive"),
    prize(object),
    hint(`Il doit apparaître ici, à ${secondsBefore(object)} secondes.`),
    main("C'est lui !", () => guide.win(object, `${nameOf(object)} est là`)),
    quiet("Non, c'est un autre objet", () => guide.answer("un autre objet est apparu", { type: "denied" })),
  ],

  won: (_, { level }, guide) => [
    title("Et voilà, coeff 5 ou plus !"),
    prize(objectNumbered(guide.lastAnswer.prize), { isFree: true }),
    ...(level <= LAST_LEVEL
      ? [main("Viser le suivant", () => guide.answer("on continue", { type: "onward" })), quiet("Nouvelle partie", () => guide.startAgain())]
      : [main("Nouvelle partie", () => guide.startAgain())]),
  ],

  wait: () => [title("Je cherche encore"), hint("Reste en pause quelques secondes.")],

  over: (_step, _situation, guide) => [
    title("On ne peut plus viser à partir d'ici"),
    hint("Les pommes du niveau 7 font avancer le hasard sans arrêt."),
    main("Nouvelle partie", () => guide.startAgain()),
  ],
};

/** A glance at the object is enough to know that the count is right. */
function whatMustAppear({ effect }, guide) {
  const check = make("div", { className: "check" });
  const object = objectNumbered(effect);
  check.append("À 8 secondes, tu dois voir", pictureOf(object, SMALL), nameOf(object), quiet("Ce n'est pas lui", () => guide.answer("un autre objet est apparu", { type: "denied" })));
  return check;
}

function letterButton(name, guide) {
  const letter = letterOnTheBubble(name);
  const button = act("", () => guide.answer(`lettre ${letter}`, { type: "sighting", sighting: { letter: name } }));
  button.setAttribute("aria-label", letter);
  button.append(bubbleOf(name, MEDIUM));
  return button;
}
