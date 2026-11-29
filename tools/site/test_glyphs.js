// Test adversar pentru textele traduse din site (docs/i18n/*.js, rules_*.json, tut_*.json, tools/site/data/i18n_x/*.tsv, tutoriale):
// fără cuvinte cu scripturi amestecate (omoglife latine într-un cuvânt chirilic/grecesc/armean/ebraic), fără caractere de control/bidi,
// idișul în ordine logică (forme finale nu apar la început de cuvânt). Rulare: node tools/site/test_glyphs.js
const fs = require("fs"), path = require("path"), vm = require("vm");
const root = path.join(__dirname, "..", "..");
const NATIVE = { tt: "Cyrl", uk: "Cyrl", bg: "Cyrl", mk: "Cyrl", sr: "Cyrl", rue: "Cyrl", ru: "Cyrl", el: "Grek", hy: "Armn", yi: "Hebr" };
const RE = { Cyrl: /\p{Script=Cyrillic}/u, Grek: /\p{Script=Greek}/u, Armn: /\p{Script=Armenian}/u, Hebr: /\p{Script=Hebrew}/u };
const LAT = /\p{Script=Latin}/u;
// excepții documentate: (limbă, cuvânt) — nume de piesă latin cu sufix gramatical nativ
const ALLOW = new Set(["tt:winkны", "tt:winkка", "tt:winkлары", "tt:wink"]);
let bad = 0, checked = 0;
function chk(file, lang, key, text) {
  checked++;
  if (/[\u0000-\u0008\u000b-\u001f\u007f�​﻿‪-‮⁦-⁩]/.test(text)) { console.log(file, lang, key, "caracter ilegal"); bad++; }
  const sc = NATIVE[lang];
  if (!sc) return;
  for (const w of text.match(/[\p{L}\p{M}]+/gu) || []) {
    let lat = false, nat = false;
    for (const ch of w) { if (LAT.test(ch)) lat = true; else if (RE[sc].test(ch)) nat = true; }
    // tătara: nume latin (piesă/abreviere: HP, doom, meld) + sufix gramatical chirilic = convenție acceptată (stem latin, apoi sufix chirilic)
    const loan = lang === "tt" && /^\p{Script=Latin}+\p{Script=Cyrillic}+$/u.test(w) && !/^Met/.test(w);
    if (lat && nat && !loan && !ALLOW.has(lang + ":" + w)) { console.log(file, lang, key, "script amestecat:", w); bad++; }
  }
  if (lang === "yi" && /(?<![֐-׿'’"])[ךםןףץ]/.test(text)) { console.log(file, lang, key, "formă finală la început de cuvânt (ordine vizuală?)"); bad++; }
}
const walk = (o, f, k = "") => { if (typeof o === "string") f(k, o); else if (o && typeof o === "object") for (const x in o) walk(o[x], f, x); };
const docs = path.join(root, "docs");
for (const f of fs.readdirSync(path.join(docs, "i18n"))) {
  const p = path.join(docs, "i18n", f);
  if (/^[a-z]+\.js$/.test(f)) {
    const sb = {}; sb.window = sb; vm.createContext(sb); vm.runInContext(fs.readFileSync(p, "utf8"), sb);
    for (const l in sb.PT_I18N) walk(sb.PT_I18N[l], (k, t) => chk(f, l, k, t));
  } else if (/^rules_([a-z]+)\.json$/.test(f)) {
    const l = f.match(/^rules_([a-z]+)/)[1];
    walk(JSON.parse(fs.readFileSync(p, "utf8")), (k, t) => chk(f, l, k, t));
  }
}
for (const f of fs.readdirSync(path.join(docs, "play")).filter((x) => /^tut_[a-z]+\.json$/.test(x))) {
  const l = f.match(/^tut_([a-z]+)/)[1];
  walk(JSON.parse(fs.readFileSync(path.join(docs, "play", f), "utf8")), (k, t) => chk(f, l, k, t));
}
const tsvDirs = [["tools/site/data/i18n_x", /^([a-z]+)\.tsv$/], ["tools/data/tutorial", /^tr_([a-z]+)\.tsv$/]];
for (const [d, re] of tsvDirs) {
  for (const f of fs.readdirSync(path.join(root, d))) {
    const m = f.match(re); if (!m) continue;
    const lines = fs.readFileSync(path.join(root, d, f), "utf8").split("\n");
    lines.forEach((ln, i) => { if (!ln || ln.startsWith("#")) return; const p = ln.split("\t"); chk(f, m[1], p.slice(0, -1).join("/") + ":" + (i + 1), p[p.length - 1]); });
  }
}
console.log("glyphs: verificate " + checked + " texte, probleme: " + bad);
process.exit(bad ? 1 : 0);
