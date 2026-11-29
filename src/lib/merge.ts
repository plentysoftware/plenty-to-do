import type { Data, Todo, TodoList } from './types';

// Sharing lists between phones on the Wi-Fi (lan.ts) sends a snapshot of the shared lists both
// ways, and each phone merges what it gets with this. For each list and to-do the newest change
// wins (taken-off ones too, so taking something off reaches the other phone). Reminders never
// travel: each phone keeps its own.
//
// Home Assistant's lists: when both phones keep a list in step with Home Assistant themselves, it
// isn't sent at all (Home Assistant already shares it). When only one does, the other phone gets
// it through the Wi-Fi (shown as "via <phone>"), and the phone with Home Assistant sends its
// changes on to Home Assistant.

export interface Snapshot {
  deviceId: string;
  name: string;
  /** The Home Assistant lists this phone keeps in step itself. */
  haEntities: string[];
  lists: TodoList[];
  todos: Omit<Todo, 'remind' | 'remindTime' | 'remindDays' | 'dirty'>[];
}

const haSelf = (d: Data) => (d.ha.enabled ? d.lists.filter((l) => l.source === 'ha' && !l.deleted && l.entityId).map((l) => l.entityId!) : []);

/** What this phone sends a peer: the lists shared with it (taken-off ones too). */
export function snapshotFor(d: Data, listIds: string[], name: string, peerHa: string[] = []): Snapshot {
  const ids = new Set(listIds);
  const theirs = new Set(peerHa);
  const lists = d.lists.filter((l) => ids.has(l.id) && !(l.source === 'ha' && l.entityId && theirs.has(l.entityId)));
  const sent = new Set(lists.map((l) => l.id));
  const todos = d.todos
    .filter((t) => sent.has(t.listId))
    .map((t) => {
      const { remind: _r, remindTime: _rt, remindDays: _rd, dirty: _d, ...rest } = t;
      return rest;
    });
  return { deviceId: d.deviceId, name, haEntities: haSelf(d), lists, todos };
}

const newer = (a: { updatedAt: number; id: string }, b: { updatedAt: number; id: string }, aDevice: string, bDevice: string) =>
  a.updatedAt !== b.updatedAt ? a.updatedAt > b.updatedAt : aDevice > bDevice;

/**
 * Merges a peer's snapshot into this phone's data. Answers the new data and the ids of the lists
 * that came in (so they're shared back with that phone from now on).
 */
export function mergeSnapshot(d: Data, s: Snapshot): { data: Data; listIds: string[] } {
  const mineHa = new Set(haSelf(d));
  const theirHa = new Set(Array.isArray(s.haEntities) ? s.haEntities : []);
  const lists = new Map(d.lists.map((l) => [l.id, l]));
  const came: string[] = [];
  const skip = new Set<string>();
  for (const inc of s.lists) {
    if (typeof inc?.id !== 'string' || typeof inc.name !== 'string') continue;
    // Both keep it in step with Home Assistant: nothing to merge.
    if (inc.entityId && mineHa.has(inc.entityId) && theirHa.has(inc.entityId)) {
      skip.add(inc.id);
      continue;
    }
    came.push(inc.id);
    const had = lists.get(inc.id);
    // Home Assistant's list from a phone that has Home Assistant: here it's that phone's.
    const shaped: TodoList =
      inc.source === 'ha' || inc.viaPeer
        ? { ...inc, source: 'local', viaPeer: inc.viaPeer ?? s.name, haFeatures: inc.haFeatures }
        : { ...inc };
    // Pins, the archive and your own order are each phone's own.
    if (!had) lists.set(inc.id, { ...shaped, pinned: undefined, archived: undefined, itemSort: undefined });
    else if (had.source === 'ha') {
      // Mine is Home Assistant's: keep it that way, take only a newer name (Home Assistant's wins anyway).
    } else if (newer(inc, had, s.deviceId, d.deviceId)) lists.set(inc.id, { ...shaped, colour: had.colour, order: had.order, pinned: had.pinned, archived: had.archived, itemSort: had.itemSort });
  }
  const haHere = (listId: string) => lists.get(listId)?.source === 'ha';
  const todos = new Map(d.todos.map((t) => [t.id, t]));
  for (const inc of s.todos) {
    if (typeof inc?.id !== 'string' || typeof inc.listId !== 'string' || typeof inc.title !== 'string') continue;
    if (skip.has(inc.listId) || !lists.has(inc.listId)) continue;
    const had = todos.get(inc.id);
    if (!had) {
      // One that came from Home Assistant through the other phone may be here already, paired by Home Assistant's id.
      if (inc.haUid && [...todos.values()].some((t) => t.haUid === inc.haUid && t.listId === inc.listId)) continue;
      todos.set(inc.id, { ...inc, dirty: haHere(inc.listId) && !inc.deleted ? true : undefined, by: inc.by ?? s.name });
      continue;
    }
    if (newer(inc, had, s.deviceId, d.deviceId)) {
      todos.set(inc.id, { ...inc, remind: had.remind, remindTime: had.remindTime, remindDays: had.remindDays, haUid: inc.haUid ?? had.haUid, dirty: haHere(inc.listId) ? true : undefined });
    } else if (!had.haUid && inc.haUid) {
      todos.set(inc.id, { ...had, haUid: inc.haUid });
    }
  }
  return { data: { ...d, lists: [...lists.values()], todos: [...todos.values()] }, listIds: came };
}
