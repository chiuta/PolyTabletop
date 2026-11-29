// Test: obiectul T din docs/index.html și din paginile de joc are aceleași chei, nevide, în primele 8 limbi (inline);
// celelalte 19 limbi (docs/i18n/<cod>.js, încărcate la cerere) acoperă toate cheile folosite și au aceleași substituții {x}.
// Rulare: node tools/site/test_i18n.js   (testat cu Node 22; nu necesită pachete)
const fs = require("fs"), path = require("path");
const docs = path.join(__dirname, "..", "..", "docs");
const LANGS = ["en", "ro", "fr", "it", "es", "pt", "de", "hu"];
const NEW = ["sq", "hy", "bg", "hr", "cs", "el", "yi", "ru", "mk", "pl", "rmy", "sr", "sk", "tt", "tr", "uk", "rue", "eo", "la"];
const vm = require("vm");
const LAZY = {};
for (const c of NEW) {
  const sb = {}; sb.window = sb; vm.createContext(sb);
  vm.runInContext(fs.readFileSync(path.join(docs, "i18n", c + ".js"), "utf8"), sb);
  LAZY[c] = sb.PT_I18N[c];
}
let bad = 0;
function load(file) {
  const t = fs.readFileSync(file, "utf8");
  if (t.includes("const TT=")) {
    const a = t.indexOf("const TT=") + 9, b = t.indexOf(";\nconst T=", a);
    const TT = JSON.parse(t.slice(a, b)), T = {};
    LANGS.forEach((l, i) => { T[l] = {}; for (const k in TT) T[l][k] = TT[k][i]; });
    return { t, T };
  }
  const i = t.indexOf("const T=") + 8;
  let j = t.indexOf(";\nconst D=", i);
  if (j < 0) j = t.indexOf("\n};\n", i) + 2;
  const m = [null, t.slice(i, j)];
  const TX = (t.match(/const TX=(\{.*\});\n/) || [])[1];
  const T = new Function("return " + m[1])();
  if (TX) { const x = JSON.parse(TX); for (const l of Object.keys(T)) Object.assign(T[l], x[l]); }
  // home page: only English is inline; the other 7 "old" languages are lazy files docs/i18n/<code>.js (site = TX, land = T), merged exactly like go() does
  for (const l of LANGS) {
    if (T[l]) continue;
    if (!/^const T=\{en:/m.test(t)) { console.log(file, "limba lipsă", l); bad++; continue; }
    const sb = {}; sb.window = sb; vm.createContext(sb);
    vm.runInContext(fs.readFileSync(path.join(docs, "i18n", l + ".js"), "utf8"), sb);
    const d = sb.PT_I18N[l];
    T[l] = Object.assign({}, T.en, d.site, d.land);
    for (const k of Object.keys(T.en)) if (!(k in d.site) && !(k in d.land)) { console.log(path.basename(file), "lipsă în fișierul lazy", l, k); bad++; }
  }
  return { t, T };
}
function check(file) {
  const { t, T } = load(file);
  const keys = new Set([...t.matchAll(/data-(?:i18n|i18n-aria|i18n-ph|i|ia|ialt)="(\w+)"/g)].map(m => m[1]));
  const ref = Object.keys(T.en);
  for (const l of LANGS) {
    if (!T[l]) { console.log(file, "limba lipsă", l); bad++; continue; }
    for (const k of keys) if (!T[l][k]) { console.log(path.basename(file), "cheie lipsă", l, k); bad++; }
    for (const k of ref) if (!(k in T[l]) || T[l][k] === "") { console.log(path.basename(file), "gol/lipsă", l, k); bad++; }
    // substituții {x}: aceleași în toate limbile
    for (const k of ref) {
      const a = (T.en[k].match(/\{\w+\}/g) || []).sort().join(), b = ((T[l][k] || "").match(/\{\w+\}/g) || []).sort().join();
      if (a !== b) { console.log(path.basename(file), "substituții diferite", l, k, a, b); bad++; }
    }
  }
  // cele 19 limbi la cerere: aceleași chei folosite + aceleași substituții ca în engleză
  const isIndex = !t.includes("const TT=");
  for (const c of NEW) {
    const d = LAZY[c], dict = isIndex ? Object.assign({}, d.site, d.land) : d.site;
    for (const k of keys) if (!dict[k]) { console.log(path.basename(file), "cheie lipsă (lazy)", c, k); bad++; }
    for (const k of ref) {
      if (!(k in dict)) { if (!isIndex || !(k in T.en)) continue; console.log(path.basename(file), "lipsă (lazy)", c, k); bad++; continue; }
      const a = (T.en[k].match(/\{\w+\}/g) || []).sort().join(), b = (dict[k].match(/\{\w+\}/g) || []).sort().join();
      if (a !== b) { console.log(path.basename(file), "substituții diferite (lazy)", c, k, a, b); bad++; }
    }
  }
  return ref.length;
}
const files = [path.join(docs, "index.html"), path.join(docs, "jocuri", "index.html"), ...fs.readdirSync(path.join(docs, "jocuri", "cat")).map(f => path.join(docs, "jocuri", "cat", f)), ...fs.readdirSync(path.join(docs, "jocuri")).filter(f => f.endsWith(".html")).map(f => path.join(docs, "jocuri", f))];
const n = {};
for (const f of files) n[path.relative(docs, f)] = check(f);
console.log("fișiere verificate:", files.length, "| chei în index.html:", n["index.html"] + "/" + n[path.join("jocuri","index.html")], "| node", process.version, "| probleme:", bad);
process.exit(bad ? 1 : 0);
