// Copies the real app UI (../app/ui) into public/app unchanged and loads the
// demo backend (demo/demo.js) before it, so the site shows the actual app.
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";

const src = new URL("../../app/ui/", import.meta.url);
const out = new URL("../public/app/", import.meta.url);
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
cpSync(src, out, { recursive: true });
cpSync(new URL("../demo/demo.js", import.meta.url), new URL("demo.js", out));
const page = new URL("index.html", out);
const html = readFileSync(page, "utf8");
if (!html.includes('<script src="app.js"></script>')) throw new Error("app/ui/index.html changed: update copy-app.mjs");
writeFileSync(page, html.replace('<script src="app.js"></script>', '<script src="demo.js"></script>\n  <script src="app.js"></script>'));
console.log("copied app/ui into public/app with the demo backend");
