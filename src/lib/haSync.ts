import { dueDay, hasTime, isDue, nextDue } from './dates';
import { NOTE_COLOURS, uid } from './store';
import type { Data, HaListState, Todo, TodoList } from './types';

// One round with Home Assistant's to-do lists (todo.* entities), both ways.
//
// What goes to Home Assistant: the to-do's words, ticked or not, its due date (and time, if the
// list can keep one) and its notes (Home Assistant calls them the description), if the list can
// keep them. Reminders and repeats stay on this phone.
//
// How a round works, for each list:
// 1. Read Home Assistant's items.
// 2. Send what changed here (dirty): new ones are added, changed ones updated, taken-off ones removed.
// 3. Read the items again if anything was sent, and pair each new one with its item there by its words.
// 4. Bring in what changed there since last time (an item whose fingerprint isn't the one this phone
//    last saw): new items added here, changed ones changed here (unless changed here too, when this
//    phone's change has just gone to Home Assistant and wins), removed ones taken off here.
// 5. Remember Home Assistant's items' fingerprints for next time.
//
// An empty list there while this phone knows items in it (Home Assistant starting up, say) is left
// alone until next time, so nothing is taken off by mistake.
//
// The round works on a copy of the data and answers what to change; the caller applies it to the
// latest data, leaving alone anything changed on the screen while the round was going.

export const FEATURE = { CREATE: 1, DELETE: 2, UPDATE: 4, MOVE: 8, DUE_DATE: 16, DUE_DATETIME: 32, DESCRIPTION: 64 } as const;

export interface HaItem {
  uid: string;
  summary: string;
  status: 'needs_action' | 'completed';
  due?: string;
  description?: string;
}

export interface HaEntity {
  entityId: string;
  name: string;
  features: number;
}

export interface ItemFields {
  summary?: string;
  status?: 'needs_action' | 'completed';
  /** A day or a day and time (this phone's), or null to clear it. */
  due?: string | null;
  description?: string | null;
}

export interface Transport {
  entities(): Promise<HaEntity[]>;
  items(entityId: string): Promise<HaItem[]>;
  add(entityId: string, f: ItemFields & { summary: string }, features: number): Promise<void>;
  update(entityId: string, uid: string, f: ItemFields, features: number): Promise<void>;
  remove(entityId: string, uids: string[]): Promise<void>;
}

export class HaError extends Error {
  constructor(
    message: string,
    readonly auth = false,
  ) {
    super(message);
  }
}

export const haListId = (entityId: string) => `ha:${entityId}`;
const can = (features: number, f: number) => (features & f) === f;
const canDue = (features: number) => can(features, FEATURE.DUE_DATE) || can(features, FEATURE.DUE_DATETIME);
const words = (s: string) => s.trim().replace(/\s+/g, ' ').toLowerCase();
const blank = (s?: string) => (s && s.trim() ? s.trim() : undefined);

/** A due from Home Assistant ("2026-12-01", or "2026-12-01T19:00:00+10:00"), in this phone's time. */
export function dueFromHa(due: unknown): string | undefined {
  if (typeof due !== 'string' || !due) return undefined;
  if (/^\d{4}-\d{2}-\d{2}$/.test(due)) return due;
  const d = new Date(due.includes('T') ? due : due.replace(' ', 'T'));
  if (Number.isNaN(d.getTime())) return undefined;
  const pad = (n: number) => String(n).padStart(2, '0');
  const local = `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
  return isDue(local) ? local : undefined;
}

/** A due for Home Assistant: what the list can keep (a day, or a day and a time with this phone's offset). */
export function dueToHa(due: string, features: number): { due_date: string } | { due_datetime: string } {
  if (hasTime(due) && can(features, FEATURE.DUE_DATETIME)) {
    const d = new Date(`${due}:00`);
    const off = -d.getTimezoneOffset();
    const pad = (n: number) => String(Math.floor(Math.abs(n))).padStart(2, '0');
    const sign = off >= 0 ? '+' : '-';
    return { due_datetime: `${due}:00${sign}${pad(off / 60)}:${pad(off % 60)}` };
  }
  // A list that only keeps a day and a time (rare): a day goes in at 9 am.
  if (!can(features, FEATURE.DUE_DATE) && can(features, FEATURE.DUE_DATETIME)) return dueToHa(`${dueDay(due)}T09:00`, features);
  return { due_date: dueDay(due) };
}

/** What this phone compares, to tell whether an item changed in Home Assistant. */
export function fingerprint(h: HaItem, features: number): string {
  const parts = [words(h.summary), h.status];
  if (canDue(features)) parts.push(dueFromHa(h.due) ?? '');
  if (can(features, FEATURE.DESCRIPTION)) parts.push(blank(h.description) ?? '');
  return parts.join('\u0001');
}

/** The fields to send for a to-do (only what the list can keep). */
function fieldsFor(t: Todo, features: number, h?: HaItem): ItemFields {
  const f: ItemFields = {};
  if (!h || words(h.summary) !== words(t.title)) f.summary = t.title;
  const status = t.done ? 'completed' : 'needs_action';
  if (!h || h.status !== status) f.status = status;
  if (canDue(features)) {
    const there = h ? dueFromHa(h.due) : undefined;
    if ((t.due ?? undefined) !== there && (t.due || there)) f.due = t.due ?? null;
  }
  if (can(features, FEATURE.DESCRIPTION)) {
    const there = h ? blank(h.description) : undefined;
    if (blank(t.notes) !== there && (blank(t.notes) || there)) f.description = blank(t.notes) ?? null;
  }
  return f;
}

/** A change for the caller to make to the latest data. */
export type Change =
  | { kind: 'add'; todo: Todo }
  | { kind: 'set'; id: string; seenAt: number; patch: Partial<Todo> }
  /** Sent to Home Assistant: no longer dirty (unless changed again on the screen meanwhile). */
  | { kind: 'sent'; id: string; seenAt: number; haUid?: string }
  | { kind: 'gone'; id: string; seenAt: number };

export interface ListResult {
  entityId: string;
  state: HaListState;
  changes: Change[];
  came: number;
  went: number;
  held: boolean;
}

export interface RoundResult {
  entities: HaEntity[];
  /** The Home Assistant lists this phone keeps (picked, or all of them). */
  targets: HaEntity[];
  lists: ListResult[];
  /** Lists to make, rename or take off here. */
  listChanges: { add: TodoList[]; rename: { id: string; name: string; features: number; entityId: string }[]; drop: string[] };
}

/** The lists this phone follows, from Home Assistant's and the settings. */
export function targetsOf(entities: HaEntity[], d: Pick<Data, 'ha'>): HaEntity[] {
  if (d.ha.syncAll) return entities;
  const picked = new Set(d.ha.picked);
  return entities.filter((e) => picked.has(e.entityId));
}

export async function syncList(t: Transport, entity: HaEntity, d: Data, now = Date.now()): Promise<ListResult> {
  const { entityId, features } = entity;
  const listId = haListId(entityId);
  const known = d.haLists[entityId]?.known ?? {};
  const mine = d.todos.filter((x) => x.listId === listId);
  const changes: Change[] = [];
  let came = 0;
  let went = 0;

  let items = await t.items(entityId);
  // Empty there while this phone knows items in it: left alone once (Home Assistant starting up,
  // say). Still empty next round: it really was emptied, and the round goes ahead.
  if (!items.length && Object.keys(known).length && !d.haLists[entityId]?.emptyOnce) {
    return { entityId, state: { known, emptyOnce: true }, changes, came, went, held: true };
  }
  const byUid = () => new Map(items.map((h) => [h.uid, h]));
  let there = byUid();

  // 2. Send what changed here.
  let sent = false;
  const adding: Todo[] = [];
  for (const x of mine) {
    if (!x.dirty) continue;
    if (x.deleted) {
      if (x.haUid && there.has(x.haUid)) {
        if (can(features, FEATURE.DELETE)) {
          await t.remove(entityId, [x.haUid]);
          sent = true;
        }
      }
      changes.push({ kind: 'sent', id: x.id, seenAt: x.updatedAt });
      continue;
    }
    if (x.haUid) {
      const h = there.get(x.haUid);
      if (!h) {
        // Taken off in Home Assistant: that wins (step 4 takes it off here).
        continue;
      }
      const f = fieldsFor(x, features, h);
      if (Object.keys(f).length && can(features, FEATURE.UPDATE)) {
        await t.update(entityId, x.haUid, f, features);
        sent = true;
      }
      changes.push({ kind: 'sent', id: x.id, seenAt: x.updatedAt });
      continue;
    }
    if (!can(features, FEATURE.CREATE)) continue;
    await t.add(entityId, { ...fieldsFor(x, features), summary: x.title }, features);
    // A new item there can't be given its ticked state or anything else in the same call
    // when the list doesn't take them: an update follows once it's paired (step 3).
    adding.push(x);
    sent = true;
  }

  // 3. Read again and pair the new ones by their words.
  const paired = new Map<string, string>(); // todo id → uid
  if (sent) {
    items = await t.items(entityId);
    there = byUid();
    const taken = new Set([...Object.keys(known), ...mine.map((x) => x.haUid).filter((u): u is string => !!u)]);
    for (const x of adding) {
      const h = items.find((i) => !taken.has(i.uid) && words(i.summary) === words(x.title));
      if (!h) continue;
      taken.add(h.uid);
      paired.set(x.id, h.uid);
      if (x.done && h.status !== 'completed' && can(features, FEATURE.UPDATE)) {
        await t.update(entityId, h.uid, { status: 'completed' }, features);
        h.status = 'completed';
      }
      changes.push({ kind: 'sent', id: x.id, seenAt: x.updatedAt, haUid: h.uid });
    }
  }

  // 4. Bring in what changed there.
  const here = new Map<string, Todo>();
  for (const x of mine) if (x.haUid) here.set(x.haUid, x);
  for (const x of adding) {
    const u = paired.get(x.id);
    if (u) here.set(u, { ...x, haUid: u });
  }
  // New ones from Home Assistant keep Home Assistant's order, above what's already here
  // (the first time, the whole list comes in just as it is there).
  const fresh = items.filter((h) => !here.has(h.uid)).length;
  const live = mine.filter((x) => !x.deleted);
  const order = live.length ? Math.min(...live.map((x) => x.order)) - fresh : 0;
  let n = 0;
  for (const h of items) {
    const x = here.get(h.uid);
    const fp = fingerprint(h, features);
    if (!x) {
      came++;
      const t2: Todo = {
        id: uid(),
        listId,
        title: h.summary.trim() || '(no words)',
        done: h.status === 'completed',
        doneAt: h.status === 'completed' ? now : undefined,
        due: canDue(features) ? dueFromHa(h.due) : undefined,
        notes: can(features, FEATURE.DESCRIPTION) ? blank(h.description) : undefined,
        haUid: h.uid,
        by: 'Home Assistant',
        createdAt: now,
        updatedAt: now,
        order: order + n++,
      };
      changes.push({ kind: 'add', todo: t2 });
      continue;
    }
    // Taken off here, or changed here (sent this round, so Home Assistant now says what this phone says).
    if (x.deleted || x.dirty) continue;
    if (known[h.uid] === fp) continue;
    const patch: Partial<Todo> = { title: h.summary.trim() || x.title };
    const done = h.status === 'completed';
    if (done && !x.done && x.repeat) {
      // Ticked in Home Assistant, but it repeats here: it comes back on its next day, there too.
      patch.done = false;
      patch.due = nextDue(x.due, x.repeat, new Date(now));
      patch.dirty = true;
    } else if (done !== x.done) {
      patch.done = done;
      patch.doneAt = done ? now : undefined;
    }
    if (canDue(features) && !patch.due) patch.due = dueFromHa(h.due);
    if (can(features, FEATURE.DESCRIPTION)) patch.notes = blank(h.description);
    changes.push({ kind: 'set', id: x.id, seenAt: x.updatedAt, patch });
  }
  for (const x of mine) {
    if (x.deleted || !x.haUid || there.has(x.haUid)) continue;
    went++;
    changes.push({ kind: 'gone', id: x.id, seenAt: x.updatedAt });
  }

  const next: Record<string, string> = {};
  for (const h of items) next[h.uid] = fingerprint(h, features);
  return { entityId, state: { known: next }, changes, came, went, held: false };
}

export async function syncRound(t: Transport, d: Data, now = Date.now()): Promise<RoundResult> {
  const entities = await t.entities();
  const targets = targetsOf(entities, d);
  const targetIds = new Set(targets.map((e) => e.entityId));
  const add: TodoList[] = [];
  const rename: RoundResult['listChanges']['rename'] = [];
  const live = d.lists.filter((l) => !l.deleted);
  let order = live.length ? Math.max(...live.map((l) => l.order)) + 1 : 0;
  for (const e of targets) {
    const id = haListId(e.entityId);
    const had = d.lists.find((l) => l.id === id);
    if (!had || had.deleted) {
      add.push({
        id,
        name: e.name,
        source: 'ha',
        entityId: e.entityId,
        haFeatures: e.features,
        kind: e.entityId === 'todo.shopping_list' ? 'shopping' : 'todo',
        colour: (live.length + add.length) % NOTE_COLOURS.length,
        order: order++,
        createdAt: now,
        updatedAt: now,
      });
      // (A list that came through another phone's Wi-Fi becomes this phone's own Home Assistant list.)
    } else if (had.name !== e.name || had.haFeatures !== e.features || had.source !== 'ha') rename.push({ id, name: e.name, features: e.features, entityId: e.entityId });
  }
  const drop = d.lists.filter((l) => l.source === 'ha' && !l.deleted && l.entityId && !targetIds.has(l.entityId)).map((l) => l.id);

  const lists: ListResult[] = [];
  for (const e of targets) {
    const dd = add.some((l) => l.entityId === e.entityId) ? { ...d, haLists: { ...d.haLists, [e.entityId]: { known: {} } } } : d;
    lists.push(await syncList(t, e, dd, now));
  }
  return { entities, targets, lists, listChanges: { add, rename, drop } };
}

/** Applies a round to the latest data. Anything changed on the screen since the round read it is left as the screen has it. */
export function applyRound(d: Data, r: RoundResult, now = Date.now()): Data {
  let lists = d.lists;
  if (r.listChanges.add.length) {
    const ids = new Set(r.listChanges.add.map((l) => l.id));
    lists = [...lists.filter((l) => !ids.has(l.id)), ...r.listChanges.add];
  }
  if (r.listChanges.rename.length || r.listChanges.drop.length) {
    const ren = new Map(r.listChanges.rename.map((x) => [x.id, x]));
    const drop = new Set(r.listChanges.drop);
    lists = lists.map((l) => {
      if (drop.has(l.id)) return { ...l, deleted: true, updatedAt: now };
      const x = ren.get(l.id);
      return x ? { ...l, name: x.name, haFeatures: x.features, source: 'ha' as const, entityId: x.entityId, viaPeer: undefined, updatedAt: now } : l;
    });
  }
  const dropped = new Set(r.listChanges.drop);
  const byId = new Map(d.todos.map((t) => [t.id, t]));
  const added: Todo[] = [];
  for (const lr of r.lists) {
    for (const c of lr.changes) {
      if (c.kind === 'add') {
        added.push(c.todo);
        continue;
      }
      const t = byId.get(c.id);
      if (!t) continue;
      const untouched = t.updatedAt === c.seenAt;
      if (c.kind === 'sent') {
        byId.set(t.id, { ...t, haUid: c.haUid ?? t.haUid, dirty: untouched ? undefined : t.dirty });
      } else if (c.kind === 'set') {
        if (untouched) byId.set(t.id, { ...t, ...c.patch, updatedAt: now });
      } else if (c.kind === 'gone') {
        if (untouched) byId.set(t.id, { ...t, deleted: true, dirty: undefined, updatedAt: now });
        // Changed here while it was taken off there: it goes back as a new item.
        else byId.set(t.id, { ...t, haUid: undefined, dirty: true });
      }
    }
  }
  let todos = [...byId.values(), ...added];
  if (dropped.size) todos = todos.map((t) => (dropped.has(t.listId) && !t.deleted ? { ...t, deleted: true, dirty: undefined, updatedAt: now } : t));
  const haLists = { ...d.haLists };
  for (const lr of r.lists) haLists[lr.entityId] = lr.state;
  for (const id of r.listChanges.drop) {
    const l = d.lists.find((x) => x.id === id);
    if (l?.entityId) delete haLists[l.entityId];
  }
  return { ...d, lists, todos, haLists };
}
