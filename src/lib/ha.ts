import { useSyncExternalStore } from 'react';
import { Native } from './native';
import { applyRound, dueToHa, FEATURE, HaError, syncRound, type HaEntity, type HaItem, type ItemFields, type Transport } from './haSync';
import { getData, onChange, setHa, uid, update } from './store';
import type { HaStatus } from './types';

// Home Assistant, from the app's side: the calls (through PlentyNative, which keeps the token and
// tries the home address, then the away one), when rounds run, and the status the screens show.
//
// Rounds run while the app is open: when it opens or comes back, every minute, and a few seconds
// after a change to one of Home Assistant's lists. While it's closed, Android's background job
// (HaCheckWorker.java) looks every 15 minutes for new items someone else added and says so in a
// notification; the round when the app next opens brings them in.

async function call(method: 'GET' | 'POST', path: string, body?: unknown, test?: { home: string; away: string; token?: string }): Promise<unknown> {
  let a;
  try {
    a = await Native.haRequest({ method, path, body: body === undefined ? undefined : JSON.stringify(body), ...test });
  } catch (e) {
    throw new HaError(e instanceof Error && e.message ? e.message : "Couldn't reach Home Assistant. Check the address and that this phone is on the right Wi-Fi.");
  }
  if (a.status === 401 || a.status === 403) throw new HaError('Home Assistant turned the token down. Make a new long-lived access token and paste it in again.', true);
  if (a.status === 404 && path.includes('/todo/')) throw new HaError("This Home Assistant doesn't have to-do lists. Update Home Assistant to 2024.1 or newer.");
  if (a.status >= 400) {
    let msg = '';
    try {
      msg = (JSON.parse(a.body) as { message?: string }).message ?? '';
    } catch {
      msg = a.body.slice(0, 160);
    }
    throw new HaError(`Home Assistant said no (${a.status})${msg ? `: ${msg}` : ''}.`);
  }
  lastVia = a.via;
  try {
    return a.body ? JSON.parse(a.body) : undefined;
  } catch {
    throw new HaError("Home Assistant's answer didn't make sense. Check the address is Home Assistant's.");
  }
}
let lastVia: 'home' | 'away' | undefined;

function itemsOf(raw: unknown, entityId: string): HaItem[] {
  const r = raw as { service_response?: Record<string, { items?: unknown[] }> } | undefined;
  const list = r?.service_response?.[entityId]?.items;
  if (!Array.isArray(list)) throw new HaError("Home Assistant didn't send the list's items.");
  return list
    .map((x) => x as Partial<HaItem>)
    .filter((x) => typeof x.uid === 'string' && typeof x.summary === 'string')
    .map((x) => ({
      uid: x.uid!,
      summary: x.summary!,
      status: x.status === 'completed' ? 'completed' : 'needs_action',
      due: typeof x.due === 'string' ? x.due : undefined,
      description: typeof x.description === 'string' ? x.description : undefined,
    }));
}

function fieldsBody(f: ItemFields, features: number): Record<string, unknown> {
  const b: Record<string, unknown> = {};
  if (f.status) b.status = f.status;
  if (f.due !== undefined) {
    if (f.due === null) b.due_date = null;
    else Object.assign(b, dueToHa(f.due, features));
  }
  if (f.description !== undefined) b.description = f.description;
  return b;
}

export function transport(test?: { home: string; away: string; token?: string }): Transport {
  return {
    async entities(): Promise<HaEntity[]> {
      const states = (await call('GET', '/api/states', undefined, test)) as { entity_id?: string; attributes?: { friendly_name?: string; supported_features?: number } }[];
      if (!Array.isArray(states)) throw new HaError("Home Assistant didn't send its lists.");
      return states
        .filter((s) => typeof s.entity_id === 'string' && s.entity_id.startsWith('todo.'))
        .map((s) => ({
          entityId: s.entity_id!,
          name: (s.attributes?.friendly_name ?? s.entity_id!.slice(5).replace(/_/g, ' ')).trim(),
          features: Number(s.attributes?.supported_features) || 0,
        }))
        .sort((a, b) => a.name.localeCompare(b.name));
    },
    async items(entityId) {
      return itemsOf(await call('POST', '/api/services/todo/get_items?return_response', { entity_id: entityId }, test), entityId);
    },
    async add(entityId, f, features) {
      const b = fieldsBody({ ...f, status: undefined }, features);
      await call('POST', '/api/services/todo/add_item', { entity_id: entityId, item: f.summary, ...b }, test);
    },
    async update(entityId, uid, f, features) {
      const b = fieldsBody(f, features);
      if (f.summary !== undefined) b.rename = f.summary;
      await call('POST', '/api/services/todo/update_item', { entity_id: entityId, item: uid, ...b }, test);
    },
    async remove(entityId, uids) {
      await call('POST', '/api/services/todo/remove_item', { entity_id: entityId, item: uids }, test);
    },
  };
}

/** Link screen's Test: answers Home Assistant's version and its lists, or throws in words. */
export async function testConnection(home: string, away: string, token?: string): Promise<{ version: string; entities: HaEntity[] }> {
  const cfg = (await call('GET', '/api/config', undefined, { home, away, token })) as { version?: string };
  const entities = await transport({ home, away, token }).entities();
  return { version: cfg?.version ?? '', entities };
}

/**
 * An address as typed, tidied: "homeassistant.local:8123" → "http://homeassistant.local:8123",
 * "abc.ui.nabu.casa" → "https://abc.ui.nabu.casa", anything after the address left off.
 * Undefined if it isn't a web address.
 */
export function tidyAddress(typed: string): string | undefined {
  let t = typed.trim();
  if (!t) return undefined;
  if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(t)) {
    const host = t.split(/[/:?#]/)[0].toLowerCase();
    const home = /\.(local|lan|home|internal|home\.arpa)$/.test(host) || /^\d{1,3}(\.\d{1,3}){3}$/.test(host) || !host.includes('.');
    t = (home ? 'http://' : 'https://') + t;
  }
  try {
    const u = new URL(t);
    if ((u.protocol !== 'http:' && u.protocol !== 'https:') || !u.hostname || u.username || u.password) return undefined;
    return u.origin;
  } catch {
    return undefined;
  }
}

// ---------- status ----------

let status: HaStatus = {};
const statusListeners = new Set<() => void>();
const setStatus = (s: HaStatus) => {
  status = s;
  statusListeners.forEach((fn) => fn());
};
export const useHaStatus = () =>
  useSyncExternalStore(
    (fn) => {
      statusListeners.add(fn);
      return () => statusListeners.delete(fn);
    },
    () => status,
  );
export const getHaStatus = () => status;

let entitiesCache: HaEntity[] = [];
export const knownEntities = () => entitiesCache;

// ---------- rounds ----------

let running: Promise<void> | undefined;
let again = false;
let timer: ReturnType<typeof setTimeout> | undefined;
let foreground = true;

/** One round now (or right after the one going). Answers once it's done. */
export function syncNow(manual = false): Promise<void> {
  const d = getData();
  if (!d.ha.enabled) return Promise.resolve();
  if (status.auth && !manual) return Promise.resolve();
  if (running) {
    again = true;
    return running;
  }
  running = (async () => {
    try {
      const r = await syncRound(transport(), getData());
      entitiesCache = r.entities;
      update((latest) => applyRound(latest, r), 'sync', r.lists.map((l) => `ha:${l.entityId}`));
      setStatus({ okAt: Date.now(), via: lastVia, version: status.version });
      void tellBackground();
    } catch (e) {
      setStatus({ ...status, error: e instanceof Error ? e.message : String(e), auth: e instanceof HaError && e.auth });
    } finally {
      running = undefined;
      if (again) {
        again = false;
        void syncNow();
      }
    }
  })();
  return running;
}

/**
 * What the background check needs: the lists, each item as this phone has it now (so it only
 * tells you about changes made since), and every list Home Assistant has (so a new one stands out).
 * `at` changes with each sync: the check then measures from here rather than from what it last saw.
 */
export function backgroundConfig(d = getData(), entities = entitiesCache.map((e) => e.entityId), at = Date.now()) {
  const lists = d.lists
    .filter((l) => l.source === 'ha' && !l.deleted && l.entityId)
    .map((l) => {
      const f = l.haFeatures ?? 0;
      const dueOk = !!(f & (FEATURE.DUE_DATE | FEATURE.DUE_DATETIME));
      const notesOk = !!(f & FEATURE.DESCRIPTION);
      const items: Record<string, string> = {};
      for (const t of d.todos) {
        // Something changed here but not sent yet isn't someone else's change.
        if (t.listId !== l.id || t.deleted || !t.haUid || t.dirty) continue;
        items[t.haUid] = bgPrint(t.done ? 'completed' : 'needs_action', t.title, dueOk ? t.due : undefined, notesOk ? t.notes : undefined);
      }
      return { entityId: l.entityId!, id: l.id, name: l.name, kind: l.kind, dueOk, notesOk, items };
    });
  return { enabled: d.ha.enabled, changes: d.settings.notifyChanges, newLists: d.settings.notifyNewLists, syncAll: d.ha.syncAll, at, entities, lists };
}

/** How the background check compares an item (HaCheckWorker.print does the same in Java). */
export function bgPrint(status: string, title: string, due?: string, notes?: string): string {
  return [status, title.replace(/\s+/g, ' ').trim(), (due ?? '').slice(0, 10), (notes ?? '').replace(/\s+/g, ' ').trim()].join('\u0001');
}

async function tellBackground() {
  await Native.bgConfig({ json: JSON.stringify(backgroundConfig()) }).catch(() => undefined);
}

function soon(ms: number) {
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => {
    timer = undefined;
    void syncNow().finally(() => {
      if (foreground && getData().ha.enabled) soon(60_000);
    });
  }, ms);
}

export function haForeground(on: boolean) {
  foreground = on;
  if (on) soon(300);
  else if (timer) {
    clearTimeout(timer);
    timer = undefined;
  }
}

export function startHa() {
  onChange((kind, listIds) => {
    if (kind === 'sync' || kind === 'load') return;
    const d = getData();
    if (!d.ha.enabled) return;
    if (kind === 'settings' || listIds.some((id) => d.lists.find((l) => l.id === id)?.source === 'ha')) soon(2500);
  });
  if (getData().ha.enabled) soon(500);
}

/** Link: saves the addresses and token, turns it on and runs the first round. */
export async function linkHa(home: string, away: string, token: string | undefined, syncAll: boolean, picked: string[]) {
  await Native.haSetup({ home, away, token });
  setHa({ enabled: true, home, away, syncAll, picked });
  setStatus({});
  await syncNow(true);
}

/** Unlink: Home Assistant's lists come off this phone (they stay in Home Assistant), or stay as the phone's own. */
export async function unlinkHa(keep: boolean) {
  await Native.haForget().catch(() => undefined);
  update((d) => {
    const now = Date.now();
    // Kept ones get new ids, so linking again later brings Home Assistant's lists in fresh beside them.
    const ha = new Map(d.lists.filter((l) => l.source === 'ha').map((l) => [l.id, uid()]));
    return {
      ...d,
      ha: { ...d.ha, enabled: false },
      haLists: {},
      lists: d.lists.map((l) =>
        !ha.has(l.id) ? l : keep && !l.deleted ? { ...l, id: ha.get(l.id)!, source: 'local' as const, entityId: undefined, haFeatures: undefined, updatedAt: now } : { ...l, deleted: true, updatedAt: now },
      ),
      todos: d.todos.map((t) =>
        !ha.has(t.listId)
          ? t
          : keep
            ? { ...t, listId: ha.get(t.listId)!, haUid: undefined, dirty: undefined, updatedAt: now }
            : t.deleted
              ? t
              : { ...t, deleted: true, dirty: undefined, updatedAt: now },
      ),
    };
  }, 'lists');
  setStatus({});
  void tellBackground();
}
