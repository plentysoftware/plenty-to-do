import { Native } from './native';
import type { Settings } from './types';

// Colours: the top bar and menu colour, and the sticky note (accent) colour, both changeable in
// Settings → Look and colours. Everything else follows from those two and light or dark mode.
// The app icon follows too: Android can't recolour an installed icon, so the app carries a set of
// icons (note colour × bar colour) and switches to the closest one.

export const ACCENTS = [
  { id: 'yellow', name: 'Sticky yellow', hex: '#F5C842' },
  { id: 'orange', name: 'Orange', hex: '#F2994A' },
  { id: 'coral', name: 'Coral', hex: '#F27C6E' },
  { id: 'pink', name: 'Pink', hex: '#F2A0C4' },
  { id: 'green', name: 'Green', hex: '#7BCB8E' },
  { id: 'teal', name: 'Teal', hex: '#4FC3C7' },
  { id: 'blue', name: 'Blue', hex: '#6AA9F2' },
  { id: 'lavender', name: 'Lavender', hex: '#C9B8FF' },
] as const;

export const BARS = [
  { id: 'charcoal', name: 'Charcoal', hex: '#2A2823' },
  { id: 'navy', name: 'Navy', hex: '#1F2A44' },
  { id: 'plum', name: 'Plum', hex: '#2F2550' },
  { id: 'forest', name: 'Forest', hex: '#1F3B2D' },
] as const;

export function rgb(hex: string): [number, number, number] {
  const h = hex.replace('#', '');
  const full = h.length === 3 ? h.split('').map((c) => c + c).join('') : h.padEnd(6, '0').slice(0, 6);
  const n = parseInt(full, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}
export const isHex = (s: string) => /^#[0-9a-f]{6}$/i.test(s.trim());

const lin = (c: number) => {
  const s = c / 255;
  return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
};
export function luminance(hex: string): number {
  const [r, g, b] = rgb(hex);
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}
export function contrast(a: string, b: string): number {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}
/** Dark or white words, whichever reads better on this colour. */
export const onColour = (hex: string) => (contrast(hex, '#1C1B18') >= contrast(hex, '#FFFFFF') ? '#1C1B18' : '#FFFFFF');

export function mix(a: string, b: string, t: number): string {
  const [r1, g1, b1] = rgb(a);
  const [r2, g2, b2] = rgb(b);
  const h = (n: number) => Math.round(n).toString(16).padStart(2, '0');
  return `#${h(r1 + (r2 - r1) * t)}${h(g1 + (g2 - g1) * t)}${h(b1 + (b2 - b1) * t)}`;
}

/**
 * A colour moved towards dark or light until it reads at `min` contrast on `bg` (WCAG 2.2:
 * 4.5 for words, 3 for borders, ticks and switches). Colours that already pass are left alone.
 */
export function readable(fg: string, bg: string, min = 4.5): string {
  if (contrast(fg, bg) >= min) return fg;
  const toward = luminance(bg) > 0.4 ? '#000000' : '#FFFFFF';
  for (let t = 0.05; t <= 1; t += 0.05) {
    const c = mix(fg, toward, t);
    if (contrast(c, bg) >= min) return c;
  }
  return toward;
}

function nearest<T extends { hex: string }>(hex: string, set: readonly T[]): T {
  const [r, g, b] = rgb(hex);
  let best = set[0];
  let dist = Infinity;
  for (const s of set) {
    const [r2, g2, b2] = rgb(s.hex);
    const dd = (r - r2) ** 2 * 0.3 + (g - g2) ** 2 * 0.59 + (b - b2) ** 2 * 0.11;
    if (dd < dist) {
      dist = dd;
      best = s;
    }
  }
  return best;
}

/** The launcher icon for these colours: "yellow_charcoal". */
export const iconFor = (s: Pick<Settings, 'accentColour' | 'barColour'>) => `${nearest(s.accentColour, ACCENTS).id}_${nearest(s.barColour, BARS).id}`;

export function isDark(s: Settings): boolean {
  if (s.darkMode === 'dark') return true;
  if (s.darkMode === 'light') return false;
  return typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches;
}

/** Puts the colours on the page. */
export function applyTheme(s: Settings) {
  const dark = isDark(s);
  const root = document.documentElement;
  const accent = isHex(s.accentColour) ? s.accentColour : ACCENTS[0].hex;
  // A bar too close to true black gets lifted a little, so it never disappears into the page.
  let bar = isHex(s.barColour) ? s.barColour : BARS[0].hex;
  if (dark && s.trueBlack && luminance(bar) < 0.012) bar = mix(bar, '#FFFFFF', 0.1);
  const planner = s.look === 'planner';
  const ground = dark ? (s.trueBlack ? '#000000' : '#121212') : planner ? '#F6F4FA' : '#FFFFFF';
  const card = dark ? (s.trueBlack ? '#141414' : '#1E1E1E') : '#FFFFFF';
  const ink = dark ? '#F3F1EC' : '#1C1B18';
  const muted = dark ? '#B5B0A6' : '#5E5A52';
  const line = dark ? '#2C2C2C' : planner ? '#E7E2F1' : '#E9E6DF';
  const hc = s.highContrast;
  const inkHc = dark ? '#FFFFFF' : '#000000';
  // A strong version of the note colour for ticks, links and switches: always 4.5:1 on the page
  // and the cards, so it works for words as well as for the ticks (WCAG 1.4.3, 1.4.11).
  const strong = readable(readable(accent, ground), card);
  const chip = dark ? mix(accent, '#000000', 0.72) : mix(accent, '#FFFFFF', 0.72);
  const vars: Record<string, string> = {
    '--bar': bar,
    '--on-bar': onColour(bar),
    '--bar-sub': readable(accent, bar, 3),
    '--bar-btn': onColour(bar) === '#FFFFFF' ? 'rgba(255,255,255,0.16)' : 'rgba(0,0,0,0.08)',
    '--accent': accent,
    '--on-accent': onColour(accent),
    '--strong': strong,
    '--on-strong': onColour(strong),
    '--ground': ground,
    '--card': card,
    '--ink': hc ? inkHc : ink,
    '--muted': hc ? (dark ? '#E6E2DA' : '#2E2B26') : readable(muted, ground),
    // Borders that show where a box or button is: 3:1 in high contrast (WCAG 1.4.11).
    '--line': hc ? (dark ? '#8A867E' : '#76726A') : line,
    '--field-line': readable(dark ? '#6B6860' : '#8E8A82', card, 3),
    '--chip': chip,
    '--on-chip': readable(dark ? mix(accent, '#FFFFFF', 0.5) : mix(accent, '#1C1B18', 0.7), chip),
    '--due': readable(dark ? '#FF8A70' : '#B4361E', card),
    '--note-ink': '#23211C',
    '--note-dim': dark ? '0.82' : '1',
    '--tab-bg': dark ? card : '#FFFFFF',
  };
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v);
  root.dataset.look = s.look;
  root.dataset.dark = dark ? '1' : '0';
  root.dataset.motion = s.reduceMotion ? 'reduce' : 'full';
  root.style.fontSize = { normal: '16px', large: '18px', larger: '20px', largest: '23px' }[s.textSize] ?? '16px';
  root.dataset.bold = s.boldText ? '1' : '0';
  root.dataset.contrast = s.highContrast ? 'high' : 'normal';
  root.dataset.spacing = s.easierReading ? 'easy' : 'normal';
  root.dataset.links = s.underlineLinks ? 'underline' : 'plain';
  root.dataset.targets = s.biggerButtons ? 'big' : 'normal';
  root.style.colorScheme = dark ? 'dark' : 'light';
  document.querySelector('meta[name="theme-color"]')?.setAttribute('content', bar);
}

let lastIcon = '';
/**
 * Switches the launcher icon when the colours change. Android closes an app whose icon is
 * switched while it's on screen, so the new icon is only queued here: the phone switches it when
 * you leave the app (MainActivity.onUserLeaveHint, or Back from the Lists screen).
 */
export function applyIcon(s: Settings): boolean {
  const id = s.iconFollows ? iconFor(s) : 'yellow_charcoal';
  if (id === lastIcon) return false;
  const first = !lastIcon;
  lastIcon = id;
  void Native.setIcon({ id }).catch(() => undefined);
  return !first;
}
