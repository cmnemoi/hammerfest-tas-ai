/** The pieces that every card is made of. */
import { drawingOf } from "./scenery.js";

export const LARGE = 104;
export const MEDIUM = 56;
export const SMALL = 32;
/** The player reads the keys at a glance. */
const NAME_OF_A_KEY = /(?<=touche )([A-Z])\b/;

export function labelled(input, text) {
  const label = make("label", { className: "choice" });
  label.append(input, text);
  return label;
}

/** With the drawing of what it counts. */
export function stepper(label, drawing, count = 0, most = Infinity) {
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

export function make(tag, properties = {}) {
  return Object.assign(document.createElement(tag), properties);
}

export const title = (textContent) => make("h2", { textContent });

/** The player reads the number from afar, in the middle of a game. */
export function titleWithANumber(text, number) {
  const [before, after] = text.split(` ${number} `);
  const node = title("");
  node.append(before, " ", numberOfBombs(number), " ", after);
  return node;
}

export function numberOfBombs(number) {
  const node = make("span", { className: "number", textContent: number });
  node.append(drawingOf("bomb"));
  return node;
}

export const hint = (textContent) => make("p", { className: "hint", textContent });
export const warning = (textContent) => make("p", { className: "warning", textContent });
export const main = (label, action) => act(label, action, "main");
export const quiet = (label, action) => act(label, action, "quiet");

export function list(...lines) {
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

export function act(label, action, className = "") {
  const button = make("button", { type: "button", textContent: label, className });
  button.addEventListener("click", action);
  return button;
}
