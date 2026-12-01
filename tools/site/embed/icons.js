// Stroke icons (24x24, currentColor). Paths are static strings written for this prototype.
const P = {
  home: 'M3 11.5 12 4l9 7.5M5.5 10v9.5h13V10M10 19.5v-5h4v5',
  games: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  play: 'M8 5.5v13l11-6.5z',
  learn: 'M4 5.5c3-1.3 5.5-1.3 8 .5 2.5-1.800 5-1.800 8-.5v13c-3-1.300-5.500-1.300-8 .5-2.500-1.800-5-1.800-8-.5zM12 6v13',
  globe: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.600 2.500 3.800 5.500 3.800 9s-1.200 6.500-3.800 9c-2.600-2.500-3.800-5.500-3.800-9S9.400 5.500 12 3z',
  undo: 'M9 7 4.500 11.500 9 16M5 11.500h9a5 5 0 0 1 0 10h-3',
  hint: 'M9 18h6M10 21h4M12 3a6 6 0 0 0-3.500 10.900c.700.600 1 1.300 1 2.100h5c0-.800.300-1.500 1-2.100A6 6 0 0 0 12 3z',
  cube: 'M12 3 20 7.500v9L12 21l-8-4.500v-9zM4 7.500l8 4.500 8-4.500M12 12v9',
  square: 'M4 4h16v16H4zM4 12h16M12 4v16',
  top: 'M12 4v16M5 11l7-7 7 7',
  reset: 'M4 12a8 8 0 1 0 2.600-5.900M4 4v4.500h4.500',
  rules: 'M6 3h9l4 4v14H6zM14.500 3v4.500H19M9 12h7M9 16h7',
  gear: 'M12 15.500a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7zM19 12l2-1.500-2-3.500-2.300.800a7 7 0 0 0-1.700-1L14.500 4h-5l-.500 2.800a7 7 0 0 0-1.700 1L5 7 3 10.500 5 12l-.0.0L3 13.500 5 17l2.300-.800a7 7 0 0 0 1.700 1L9.500 20h5l.500-2.800a7 7 0 0 0 1.700-1L19 17l2-3.500z',
  sun: 'M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2v2.500M12 19.500V22M2 12h2.500M19.500 12H22M4.900 4.900l1.800 1.800M17.300 17.300l1.800 1.800M4.900 19.100l1.800-1.800M17.300 6.700l1.800-1.800',
  moon: 'M20 14.500A8.500 8.500 0 0 1 9.500 4 8.500 8.500 0 1 0 20 14.500z',
  close: 'M6 6l12 12M18 6 6 18',
  prev: 'M15 5l-7 7 7 7',
  next: 'M9 5l7 7-7 7',
  search: 'M10.500 17a6.500 6.500 0 1 0 0-13 6.500 6.500 0 0 0 0 13zM15.500 15.500 20 20',
  shuffle: 'M3 7h3.500c5 0 4 10 9 10H21M3 17h3.500c1.500 0 2.500-1 3.200-2.200M13.500 8.500C14.300 7.700 15 7 16 7h5M18 4l3 3-3 3M18 14l3 3-3 3',
  kbd: 'M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M18 10h.01M7 14h10',
  plus: 'M12 5v14M5 12h14',
  minus: 'M5 12h14',
  fs: 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5',
  hand: 'M8 12V6.500a1.500 1.500 0 0 1 3 0V11M11 11V4.500a1.500 1.500 0 0 1 3 0V11M14 11V6.500a1.500 1.500 0 0 1 3 0V14c0 4-2.500 6-6 6-3 0-4.500-1.500-6-4l-1.500-3a1.500 1.500 0 0 1 2.500-1.500L8 14',
  chev: 'M6 9l6 6 6-6',
};
export function icon(name, cls = '') {
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('aria-hidden', 'true'); s.setAttribute('focusable', 'false');
  s.setAttribute('class', 'ic ' + cls);
  const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  p.setAttribute('d', P[name] || P.square);
  if (name === 'play') p.setAttribute('fill', 'currentColor');
  s.append(p);
  return s;
}
