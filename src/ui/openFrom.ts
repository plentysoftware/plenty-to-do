import { syncNow } from '../lib/ha';
import { getData, onChange } from '../lib/store';
import { goTab, openListIn, openSettings, type SettingsPage } from './nav';

// Tapping a notification (a reminder, "2 new on Shopping list", "New list: Garage") opens that
// list in the tab it lives in. A list that's only just turned up in Home Assistant isn't on the
// phone yet: Lists shows while it syncs, and the list opens as soon as it comes in.

let waiting: { id: string; off: () => void; timer: ReturnType<typeof setTimeout> } | undefined;

function show(id: string): boolean {
  const l = getData().lists.find((x) => x.id === id && !x.deleted);
  if (!l) return false;
  openListIn(l.kind === 'shopping' ? 'shopping' : 'lists', l.id);
  return true;
}

export function openListFromNotification(id: string) {
  if (waiting) {
    waiting.off();
    clearTimeout(waiting.timer);
    waiting = undefined;
  }
  if (show(id)) return;
  goTab('lists');
  const off = onChange(() => {
    if (show(id)) stop();
  });
  const stop = () => {
    off();
    if (waiting) clearTimeout(waiting.timer);
    waiting = undefined;
  };
  // Give up quietly after a minute (Home Assistant out of reach): you're on Lists anyway.
  waiting = { id, off, timer: setTimeout(stop, 60_000) };
  void syncNow(true);
}

/** "list:<id>" or "page:<settings page>", from the notification the app was opened from. */
export function openFrom(where?: string) {
  if (!where) return;
  if (where.startsWith('list:')) openListFromNotification(where.slice(5));
  else if (where.startsWith('page:')) {
    goTab('settings');
    openSettings(where.slice(5) as SettingsPage);
  }
}
