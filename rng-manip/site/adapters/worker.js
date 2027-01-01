import { scan } from "../domain/scan.js";

addEventListener("message", ({ data: { request, range } }) => postMessage(scan(request, range)));
