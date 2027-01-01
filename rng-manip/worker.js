import { scan } from "./scan.js";

addEventListener("message", ({ data: { request, range } }) => postMessage(scan(request, range)));
