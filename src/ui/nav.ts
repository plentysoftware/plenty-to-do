import { useSyncExternalStore } from 'react';

// Where the app is: one of the bottom tabs, with pages opened on top of it.

export type Tab = 'today' | 'lists' | 'shopping' | 'settings';
export type SettingsPage = 'look' | 'notifications' | 'ha' | 'ha-link' | 'ha-lists' | 'devices' | 'data' | 'accessibility' | 'privacy' | 'help' | 'about' | 'you' | 'advanced' | 'lists';
export type Page = { p: 'list'; id: string } | { p: 'settings'; s: SettingsPage } | { p: 'archive' };

interface Nav {
  tab: Tab;
  stack: Page[];
}
let nav: Nav = { tab: 'lists', stack: [] };
const subs = new Set<() => void>();
const set = (n: Nav) => {
  nav = n;
  subs.forEach((f) => f());
};
export const useNav = () =>
  useSyncExternalStore(
    (f) => {
      subs.add(f);
      return () => subs.delete(f);
    },
    () => nav,
  );
export const goTab = (tab: Tab) => set({ tab, stack: [] });
export const push = (p: Page) => set({ ...nav, stack: [...nav.stack, p] });
export const pop = () => set({ ...nav, stack: nav.stack.slice(0, -1) });
/** Opens a list from anywhere (its note, a reminder, Today), over the tab you're on. */
export const openList = (id: string) => set({ tab: nav.tab, stack: [...nav.stack.filter((x) => x.p !== 'list'), { p: 'list', id }] });

/** Opens a list over a given tab (a new shopping list made from Lists opens in Shopping). */
export const openListIn = (tab: Tab, id: string) => set({ tab, stack: [{ p: 'list', id }] });
export const openArchive = () => push({ p: 'archive' });

/** The search button on Lists: Today, with the cursor in its search box. */
let searchNext = false;
export const searchEverything = () => {
  searchNext = true;
  goTab('today');
};
export const takeSearch = () => {
  const s = searchNext;
  searchNext = false;
  return s;
};
export const openSettings = (s: SettingsPage) => push({ p: 'settings', s });
/** Replaces the top page (Link → Pick lists). */
export const replaceTop = (p: Page) => set({ ...nav, stack: [...nav.stack.slice(0, -1), p] });
