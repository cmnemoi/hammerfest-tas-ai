/** Shows one step at a time, and hears what happens around the card. */
import { itemsIn } from "../application/profile.js";
import { CARDS } from "./cards.js";
import { SMALL, act, make } from "./elements.js";
import { nameOf } from "./objects.js";
import { pictureOf } from "./pictures.js";
import { loadEveryPose, poseIgor } from "./scenery.js";
import { startCard } from "./start_card.js";
import { CATALOGUE, SURPRISES } from "./words.js";

/** Before, a surprise spoils the search: the player can only start again. */
const STEPS_WITH_SURPRISES = ["kill", "leave"];
const STEPS_AT_THE_END = ["won", "over"];

const element = (id) => document.getElementById(id);

export class Screen {
  #guide;
  #cards;
  #shownKind = null;

  constructor({ guide, reader }) {
    this.#guide = guide;
    this.#cards = { ...CARDS, start: () => startCard(guide, reader) };
    this.#drawWhatNeverChanges(reader);
    guide.listen({
      stepChanged: () => this.show(),
      learned: () => this.#showWithoutLosingWhatIsTyped(),
      searchMoved: (progress) => element("search-progress")?.setAttribute("value", progress),
    });
  }

  show() {
    const { step, situation } = this.#guide;
    element("card").replaceChildren(...this.#cards[step.kind](step, situation, this.#guide));
    poseIgor(element("igor"), step.kind);
    this.#showAroundTheCard(step, situation);
    element("surprises").hidden = !STEPS_WITH_SURPRISES.includes(step.kind);
    element("surprises").open = false;
    this.#shownKind = step.kind;
    const heading = element("card").querySelector("h2");
    heading.tabIndex = -1;
    heading.focus({ preventScroll: true });
    scrollTo({ top: 0 });
  }

  /** The end of the search, or a surprise, must not empty what the player is typing. */
  #showWithoutLosingWhatIsTyped() {
    const { step, situation } = this.#guide;
    if (this.#shownKind === step.kind && isBeingTyped()) this.#showAroundTheCard(step, situation);
    else this.show();
  }

  #showAroundTheCard(step, situation) {
    const { hasStarted, lastAnswer, progress } = this.#guide;
    element("progress-line").replaceChildren(...progressOf(step, situation, progress));
    element("below-card").hidden = !hasStarted;
    element("new-game").hidden = !hasStarted || STEPS_AT_THE_END.includes(step.kind);
    element("noted").textContent = lastAnswer ? `Noté : ${lastAnswer.noted}` : "";
  }

  #drawWhatNeverChanges(reader) {
    loadEveryPose();
    element("new-game").addEventListener("click", () => this.#guide.startAgain());
    element("back").addEventListener("click", () => this.#guide.goBack());
    addEventListener("paste", (event) => this.#readWhatIsPasted(event, reader));
    element("surprise-buttons").append(...SURPRISES.map((surprise) => act(surprise.label, () => this.#tellASurprise(surprise))));
    element("catalogue").append(
      ...CATALOGUE.map(({ what, rolls }) => {
        const row = make("tr");
        row.append(make("td", { textContent: what }), make("td", { textContent: rolls }));
        return row;
      }),
    );
  }

  #tellASurprise({ label, type }) {
    element("surprises").open = false;
    this.#guide.tellASurprise(label, { type });
  }

  #readWhatIsPasted(event, reader) {
    if (this.#guide.hasStarted || this.#guide.knowsTheQuests) return;
    event.preventDefault();
    const pasted = ["text/html", "text/plain"].map((type) => event.clipboardData.getData(type));
    reader.read(pasted.find((text) => itemsIn(text)) ?? pasted[1]);
  }
}

function isBeingTyped() {
  return [...element("card").querySelectorAll("input, .stepper")].some((field) => field.offsetParent !== null);
}

function progressOf({ kind, route }, { level, isSure, phase }, progress) {
  if (kind === "start") return [];
  const parts = [make("strong", { textContent: `Niveau ${level}` })];
  if (progress !== null) {
    parts.push("Je calcule, continue", make("progress", { id: "search-progress", max: 1, value: progress }));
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
