// Tiny DOM helpers (no innerHTML with data: every dynamic string goes through textContent / setAttribute).
export const $ = (s, r = document) => r.querySelector(s);
export const $$ = (s, r = document) => [...r.querySelectorAll(s)];
export const LS = {
  get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* private mode / blocked */ } },
};
const PROPS = new Set(['hidden', 'value', 'checked', 'disabled', 'inert', 'selected']);
export function el(tag, props, ...kids) {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k === 'class') n.className = v;
    else if (k === 'text') n.textContent = v;
    else if (k === 'dataset') Object.assign(n.dataset, v);
    else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
    else if (PROPS.has(k)) n[k] = v;
    else n.setAttribute(k, v === true ? '' : v);
  }
  for (const c of kids.flat()) if (c != null && c !== false) n.append(c);
  return n;
}
export const reduced = () => !!(window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches);
let toastTimer = 0;
export function toast(msg, action, ms = 3600) {
  const host = document.getElementById('gp-toast'); if (!host) return;
  host.textContent = '';
  const box = el('div', { class: 'toast-box' }, el('span', { text: msg }));
  if (action) box.append(el('button', { type: 'button', class: 'tbtn', text: action.label, onclick: () => { host.textContent = ''; action.fn(); } }));
  host.append(box);
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { host.textContent = ''; }, action ? ms + 2400 : ms);
}
export function announce(s) {
  const l = document.getElementById('gp-live'); if (!l) return;
  l.textContent = '';
  setTimeout(() => { l.textContent = s; }, 30);
}
