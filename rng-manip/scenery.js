/** What surrounds the card: the drawings of the game. */

export const POSES = {
  start: "igor-is-ready",
  effect: "igor-stands",
  letter: "igor-stands",
  letterName: "igor-stands",
  points: "igor-stands",
  kill: "igor-throws",
  leave: "igor-walks",
  promise: "igor-laughs",
  won: "igor-wins",
  wait: "igor-stands",
  lost: "igor-hides",
  over: "igor-falls",
};

/** The drawings are larger than in the game, for the screens with many pixels. */
const PIXELS_OF_A_DRAWING = 1.3;

export function drawingAt(name) {
  return `pictures/${name}.webp`;
}

export function levelAt(number) {
  return `pictures/level-${number}.webp`;
}

/** A drawing that only decorates: what it shows is always written too. */
export function drawingOf(name, { height } = {}) {
  const drawing = document.createElement("img");
  drawing.alt = "";
  drawing.src = drawingAt(name);
  if (height) drawing.height = height;
  return drawing;
}

/** Igor stands on the snow, and jumps when his pose changes. */
export function poseIgor(igor, step) {
  const address = drawingAt(POSES[step]);
  if (igor.getAttribute("src") === address) return;
  igor.addEventListener("load", () => igor.style.setProperty("width", `${igor.naturalWidth / PIXELS_OF_A_DRAWING}px`), { once: true });
  igor.setAttribute("src", address);
  igor.getAnimations().forEach((jump) => jump.cancel());
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  igor.animate([{ translate: "0 0" }, { translate: "0 -12px" }, { translate: "0 0" }], { duration: 240, easing: "ease-out" });
}

export function loadEveryPose() {
  for (const pose of new Set(Object.values(POSES))) new Image().src = drawingAt(pose);
}
