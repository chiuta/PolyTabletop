// Entry point for every page of the "Palette" prototype (docs/redesign/B/): <body data-page="home|game" data-g="<id>">.
import { initLangs, pickLang, setLang } from './i18n.js';
import { loadData } from './data.js';
import { initTheme, buildBar, globalKeys, registerSW } from './shell.js';
import { initFeed } from './feed.js';
import { initGame } from './game.js';

async function boot() {
  initTheme();
  registerSW();
  const d = await loadData();
  initLangs(d.langs, d.native);
  await setLang(pickLang(), false);
  if (document.body.dataset.page === 'game') await initGame(document.body.dataset.g);
  else { buildBar('home'); globalKeys(); await initFeed(); }
  document.body.dataset.ready = '1';
}
boot().catch((e) => { console.error(e); document.body.dataset.ready = 'error'; });
