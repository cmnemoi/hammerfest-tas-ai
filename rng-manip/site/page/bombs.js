/** How the player tells their bombs. */
import { main, make, quiet, stepper } from "./elements.js";
import { leftInWords } from "./words.js";

/** Nobody counts farther than that without mistakes. */
const BOMBS_OF_A_SERIES = 10;

/** One click when the player did what the card says, and a counter when they did not. */
export function waysToTellTheBombs(bombs, label, tell, differs = "J'en ai fait exploser un autre nombre") {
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
export function seriesOf(bombs, whatIsNext) {
  if (bombs <= BOMBS_OF_A_SERIES) return [];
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
  return [node];
}
