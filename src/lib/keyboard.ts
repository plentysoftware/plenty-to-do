import { isNative, Native } from './native';

// The keyboard opens by itself where you go to type (a new to-do's words, the search box). The
// page puts the cursor in the box; Android's WebView doesn't always raise the keyboard for a cursor
// the page placed, so the app asks Android to show it. A box you tapped yourself is left alone.
// From Restock.

const TEXT = /^(text|search|email|url|tel|password|number|)$/;

export function typesText(el: EventTarget | null): boolean {
  const e = el as HTMLElement | null;
  if (!e || typeof e.tagName !== 'string') return false;
  if (e.tagName === 'TEXTAREA') return true;
  return e.tagName === 'INPUT' && TEXT.test(((e as HTMLInputElement).getAttribute('type') ?? '').toLowerCase());
}

export function wireKeyboard() {
  if (!isNative()) return;
  let tapped: { target: EventTarget | null; at: number } = { target: null, at: 0 };
  addEventListener('pointerdown', (e) => (tapped = { target: e.target, at: Date.now() }), true);
  addEventListener(
    'focusin',
    (e) => {
      if (!typesText(e.target)) return;
      const t = tapped.target as Node | null;
      const byTap = !!t && Date.now() - tapped.at < 700 && (t === e.target || (e.target as Node).contains?.(t) || t.contains?.(e.target as Node));
      if (!byTap) setTimeout(() => void Native.showKeyboard().catch(() => undefined), 60);
    },
    true,
  );
  // Sheets sit above the keyboard: how much of the screen it covers, for the CSS.
  const vv = window.visualViewport;
  if (vv) {
    const set = () => document.documentElement.style.setProperty('--kb', `${Math.max(0, Math.round(innerHeight - vv.height - vv.offsetTop))}px`);
    vv.addEventListener('resize', set);
    set();
  }
}
