import { useSyncExternalStore } from 'react';
import { nextDue } from './dates';
import type { Data, HaConfig, Settings, Todo, TodoList } from './types';

// The whole app's data, in memory, saved to one file on the phone a moment after each change
// (persist.ts). Screens read it with useData(); everything that changes it goes through here, so
// every change is saved, bumps updatedAt (for Wi-Fi sharing) and marks Home Assistant's lists dirty.

export const LOOK_COLOURS = {
  sticky: { bar: '#2A2823', accent: '#F5C842' },
  planner: { bar: '#2F2550', accent: '#C9B8FF' },
} as const;

/** The sticky notes' colours on the Lists screen (light mode; dark mode dims them in CSS). */
export const NOTE_COLOURS = ['#FBE7A1', '#F8D3D9', '#CDEBD9', '#D3E4F7', '#E6DCFB', '#FAD9B8', '#D9F0F0', '#E8E8E8'];

export const DEFAULT_SETTINGS: Settings = {
  name: '',
  look: 'sticky',
  barColour: LOOK_COLOURS.sticky.bar,
  accentColour: LOOK_COLOURS.sticky.accent,
  darkMode: 'system',
  trueBlack: true,
  iconFollows: true,
  textSize: 'normal',
  boldText: false,
  reduceMotion: false,
  highContrast: false,
  easierReading: false,
  underlineLinks: false,
  biggerButtons: false,
  longerMessages: false,
  dayReminderTime: '09:00',
  reminders: true,
  notifyChanges: true,
  notifyNewLists: true,
  autoBackup: true,
  backupsKept: 5,
  backupNudgeAt: 0,
  shoppingTab: false,
  listSort: 'custom',
  listView: 'grid',
  newItemsAt: 'top',
  tickedToBottom: true,
};

export const DEFAULT_HA: HaConfig = { enabled: false, home: '', away: '', syncAll: true, picked: [] };

export function uid(): string {
  const b = new Uint8Array(9);
  crypto.getRandomValues(b);
  return Array.from(b, (x) => x.toString(36).padStart(2, '0')).join('').slice(0, 14);
}

export function emptyData(): Data {
  return {
    v: 1,
    deviceId: uid(),
    setupDone: false,
    lists: [],
    todos: [],
    settings: { ...DEFAULT_SETTINGS },
    ha: { ...DEFAULT_HA },
    haLists: {},
    peers: [],
    changedAt: Date.now(),
  };
}

/** Taken-off lists and to-dos are kept this long, so a phone that was away hears about it. */
const KEEP_GONE_MS = 60 * 86_400_000;

/** Fills in anything missing from a saved or imported file (older versions, hand-edited files). */
export function tidy(raw: unknown): Data {
  const base = emptyData();
  if (!raw || typeof raw !== 'object') return base;
  const d = raw as Partial<Data>;
  const now = Date.now();
  const lists = (Array.isArray(d.lists) ? d.lists : [])
    .filter((l): l is TodoList => !!l && typeof l.id === 'string' && typeof l.name === 'string')
    .map((l, i) => ({
      ...l,
      source: l.source === 'ha' ? ('ha' as const) : ('local' as const),
      kind: l.kind === 'shopping' ? ('shopping' as const) : ('todo' as const),
      colour: Number.isInteger(l.colour) ? l.colour : i % NOTE_COLOURS.length,
      order: typeof l.order === 'number' ? l.order : i,
      createdAt: typeof l.createdAt === 'number' ? l.createdAt : now,
      updatedAt: typeof l.updatedAt === 'number' ? l.updatedAt : now,
    }))
    .filter((l) => !(l.deleted && now - l.updatedAt > KEEP_GONE_MS));
  const todos = (Array.isArray(d.todos) ? d.todos : [])
    .filter((t): t is Todo => !!t && typeof t.id === 'string' && typeof t.listId === 'string' && typeof t.title === 'string')
    .map((t, i) => ({
      ...t,
      done: !!t.done,
      order: typeof t.order === 'number' ? t.order : i,
      createdAt: typeof t.createdAt === 'number' ? t.createdAt : now,
      updatedAt: typeof t.updatedAt === 'number' ? t.updatedAt : now,
    }))
    .filter((t) => !(t.deleted && !t.haUid && now - t.updatedAt > KEEP_GONE_MS));
  return {
    v: 1,
    deviceId: typeof d.deviceId === 'string' && d.deviceId ? d.deviceId : base.deviceId,
    setupDone: !!d.setupDone,
    agreedAt: typeof d.agreedAt === 'number' ? d.agreedAt : undefined,
    lists,
    todos,
    settings: settingsFrom(d.settings),
    ha: { ...DEFAULT_HA, ...d.ha, picked: Array.isArray(d.ha?.picked) ? d.ha!.picked.filter((x) => typeof x === 'string') : [] },
    haLists: d.haLists && typeof d.haLists === 'object' ? d.haLists : {},
    peers: Array.isArray(d.peers) ? d.peers.filter((p) => p && typeof p.id === 'string' && typeof p.key === 'string') : [],
    lastBackupAt: typeof d.lastBackupAt === 'number' ? d.lastBackupAt : undefined,
    backupErrors: d.backupErrors && typeof d.backupErrors === 'object' ? d.backupErrors : undefined,
    changedAt: typeof d.changedAt === 'number' ? d.changedAt : now,
  };
}

// ---------- the store ----------

export type ChangeKind = 'todos' | 'lists' | 'settings' | 'sync' | 'load';
type Listener = () => void;

let data: Data = emptyData();
const listeners = new Set<Listener>();
const changeHooks = new Set<(kind: ChangeKind, listIds: string[]) => void>();
let saver: ((d: Data) => void) | undefined;

export const getData = () => data;
export const subscribe = (fn: Listener) => {
  listeners.add(fn);
  return () => listeners.delete(fn);
};
export function useData(): Data {
  return useSyncExternalStore(subscribe, getData, getData);
}

/** HA sync, Wi-Fi sharing, reminders and backups hear about each change (and which lists). */
export function onChange(fn: (kind: ChangeKind, listIds: string[]) => void): () => void {
  changeHooks.add(fn);
  return () => changeHooks.delete(fn);
}

export function setSaver(fn: (d: Data) => void) {
  saver = fn;
}

/** Replaces everything (loading the file, a restore). */
/** Saved settings over the defaults. 0.3.0's one "tell me" switch becomes both of 0.3.1's. */
function settingsFrom(saved: Partial<Settings> & { notifyOthers?: boolean } = {}): Settings {
  const { notifyOthers, ...rest } = saved;
  const s = { ...DEFAULT_SETTINGS, ...rest };
  if (notifyOthers === false && saved.notifyChanges === undefined) s.notifyChanges = false;
  return s;
}

export function load(d: Data, save = false) {
  data = d;
  listeners.forEach((fn) => fn());
  if (save) saver?.(data);
  changeHooks.forEach((fn) => fn('load', []));
}

/**
 * One change. `kind` 'sync' (a change that came from Home Assistant or another phone) doesn't
 * start another round of sharing straight back.
 */
export function update(fn: (d: Data) => Data, kind: ChangeKind = 'todos', listIds: string[] = []) {
  const next = fn(data);
  if (next === data) return;
  data = { ...next, changedAt: kind === 'settings' ? next.changedAt : Date.now() };
  listeners.forEach((l) => l());
  saver?.(data);
  changeHooks.forEach((h) => h(kind, listIds));
}

// ---------- reading ----------

export const liveLists = (d: Data = data) => d.lists.filter((l) => !l.deleted).sort((a, b) => a.order - b.order || a.createdAt - b.createdAt);
export const listById = (id: string, d: Data = data) => d.lists.find((l) => l.id === id && !l.deleted);
export const liveTodos = (d: Data = data, listId?: string) => d.todos.filter((t) => !t.deleted && (!listId || t.listId === listId));
export const openCount = (listId: string, d: Data = data) => d.todos.reduce((n, t) => n + (!t.deleted && !t.done && t.listId === listId ? 1 : 0), 0);
export const shoppingLists = (d: Data = data) => liveLists(d).filter((l) => l.kind === 'shopping' && !l.archived);
/** The Lists tab: everything but shopping lists and archived ones. */
export const todoLists = (d: Data = data) => liveLists(d).filter((l) => l.kind !== 'shopping' && !l.archived);
export const archivedLists = (d: Data = data) => liveLists(d).filter((l) => l.archived);

// ---------- changing ----------

const isHa = (listId: string) => !!data.lists.find((l) => l.id === listId && (l.source === 'ha' || l.viaPeer));

export function addList(name: string, kind: 'todo' | 'shopping' = 'todo'): TodoList {
  const now = Date.now();
  const lists = liveLists();
  const l: TodoList = {
    id: uid(),
    name: name.trim() || 'New list',
    source: 'local',
    kind,
    colour: lists.length % NOTE_COLOURS.length,
    order: lists.length ? Math.max(...lists.map((x) => x.order)) + 1 : 0,
    createdAt: now,
    updatedAt: now,
  };
  update((d) => ({ ...d, lists: [...d.lists, l] }), 'lists', [l.id]);
  return l;
}

export function editList(id: string, patch: Partial<Pick<TodoList, 'name' | 'kind' | 'colour' | 'order' | 'itemSort'>>) {
  update((d) => ({ ...d, lists: d.lists.map((l) => (l.id === id ? { ...l, ...patch, updatedAt: Date.now() } : l)) }), 'lists', [id]);
}

/** Takes a list (and its to-dos) off this phone. A Home Assistant list stays in Home Assistant. */
export function deleteList(id: string) {
  const now = Date.now();
  update(
    (d) => ({
      ...d,
      lists: d.lists.map((l) => (l.id === id ? { ...l, deleted: true, updatedAt: now } : l)),
      todos: d.todos.map((t) => (t.listId === id && !t.deleted ? { ...t, deleted: true, updatedAt: now, dirty: false } : t)),
    }),
    'lists',
    [id],
  );
}

export function addTodo(listId: string, fields: Partial<Omit<Todo, 'id' | 'listId'>> & { title: string }): Todo {
  const now = Date.now();
  const mine = liveTodos(data, listId);
  const t: Todo = {
    id: uid(),
    listId,
    done: false,
    createdAt: now,
    updatedAt: now,
    order: !mine.length ? 0 : data.settings.newItemsAt === 'bottom' ? Math.max(...mine.map((x) => x.order)) + 1 : Math.min(...mine.map((x) => x.order)) - 1,
    ...fields,
    title: fields.title.trim(),
    dirty: isHa(listId) ? true : undefined,
  };
  update((d) => ({ ...d, todos: [...d.todos, t] }), 'todos', [listId]);
  return t;
}

export function editTodo(id: string, patch: Partial<Omit<Todo, 'id'>>) {
  const was = data.todos.find((t) => t.id === id);
  if (!was) return;
  const moved = patch.listId && patch.listId !== was.listId;
  if (moved) {
    // To another list: it's a new to-do there (Home Assistant can't move items between lists).
    const now = Date.now();
    const copy: Todo = { ...was, ...patch, id: uid(), haUid: undefined, createdAt: now, updatedAt: now, dirty: isHa(patch.listId!) ? true : undefined };
    update(
      (d) => ({ ...d, todos: [...d.todos.map((t) => (t.id === id ? { ...t, deleted: true, updatedAt: now, dirty: isHa(was.listId) ? true : t.dirty } : t)), copy] }),
      'todos',
      [was.listId, patch.listId!],
    );
    return;
  }
  // Only what's kept in Home Assistant makes it dirty (reminders and repeats are this phone's).
  const shared = (['title', 'done', 'due', 'notes'] as const).some((k) => k in patch && patch[k] !== was[k]);
  update(
    (d) => ({
      ...d,
      todos: d.todos.map((t) => (t.id === id ? { ...t, ...patch, updatedAt: Date.now(), dirty: shared && isHa(t.listId) ? true : t.dirty } : t)),
    }),
    'todos',
    [was.listId],
  );
}

export interface TickResult {
  repeated?: string;
}

/** Ticks a to-do (or unticks it). A repeating one comes back on its next day instead. */
export function toggleDone(id: string, now = new Date()): TickResult {
  const t = data.todos.find((x) => x.id === id);
  if (!t) return {};
  if (!t.done && t.repeat) {
    const due = nextDue(t.due, t.repeat, now);
    editTodo(id, { due });
    return { repeated: due };
  }
  editTodo(id, t.done ? { done: false, doneAt: undefined } : { done: true, doneAt: now.getTime() });
  return {};
}

export function deleteTodo(id: string) {
  const t = data.todos.find((x) => x.id === id);
  if (!t) return;
  update(
    (d) => ({ ...d, todos: d.todos.map((x) => (x.id === id ? { ...x, deleted: true, updatedAt: Date.now(), dirty: isHa(x.listId) ? true : x.dirty } : x)) }),
    'todos',
    [t.listId],
  );
}

/** Puts back to-dos exactly as they were (Undo). */
export function restoreTodos(before: Todo[]) {
  const ids = new Map(before.map((t) => [t.id, t]));
  const now = Date.now();
  update(
    (d) => ({
      ...d,
      todos: d.todos.map((t) => {
        const b = ids.get(t.id);
        return b ? { ...b, updatedAt: now, dirty: isHa(b.listId) ? true : b.dirty } : t;
      }),
    }),
    'todos',
    [...new Set(before.map((t) => t.listId))],
  );
}

export function clearDone(listId: string): Todo[] {
  const gone = liveTodos(data, listId).filter((t) => t.done);
  if (!gone.length) return [];
  const ids = new Set(gone.map((t) => t.id));
  const now = Date.now();
  update(
    (d) => ({ ...d, todos: d.todos.map((t) => (ids.has(t.id) ? { ...t, deleted: true, updatedAt: now, dirty: isHa(t.listId) ? true : t.dirty } : t)) }),
    'todos',
    [listId],
  );
  return gone;
}

export function setSettings(patch: Partial<Settings>) {
  update((d) => ({ ...d, settings: { ...d.settings, ...patch } }), 'settings');
}

export function setHa(patch: Partial<HaConfig>) {
  update((d) => ({ ...d, ha: { ...d.ha, ...patch } }), 'settings');
}

// ---------- this phone's own arranging (never sent to Home Assistant or other phones) ----------

const ownPatch = (ids: string[], patch: Partial<TodoList>) =>
  update((d) => ({ ...d, lists: d.lists.map((l) => (ids.includes(l.id) ? { ...l, ...patch } : l)) }), 'settings');

export const setPinned = (ids: string[], pinned: boolean) => ownPatch(ids, { pinned: pinned || undefined });
/** Archiving also unpins (like Google Keep); the list still syncs, it's just out of the way. */
export const setArchived = (ids: string[], archived: boolean) => ownPatch(ids, archived ? { archived: true, pinned: undefined } : { archived: undefined });
export const setColour = (ids: string[], colour: number) => ownPatch(ids, { colour });

/** Your own order of notes: the ids in the order you arranged them (the rest keep theirs, after). */
export function arrangeLists(ids: string[]) {
  const at = new Map(ids.map((id, i) => [id, i]));
  update((d) => {
    const rest = d.lists.filter((l) => !at.has(l.id)).sort((a, b) => a.order - b.order);
    const restAt = new Map(rest.map((l, i) => [l.id, ids.length + i]));
    return { ...d, lists: d.lists.map((l) => ({ ...l, order: at.get(l.id) ?? restAt.get(l.id) ?? l.order })) };
  }, 'settings');
}

/** Your own order of to-dos in a list. Kept on this phone (Home Assistant's API can't reorder). */
export function arrangeTodos(listId: string, ids: string[]) {
  const at = new Map(ids.map((id, i) => [id, i]));
  update((d) => ({ ...d, todos: d.todos.map((t) => (t.listId === listId && at.has(t.id) ? { ...t, order: at.get(t.id)! } : t)) }), 'settings');
}

/** When a list's soonest open to-do is due ("9999" when nothing is). */
export function soonestDue(listId: string, d: Data = data): string {
  let best = '9999';
  for (const t of d.todos) if (t.listId === listId && !t.deleted && !t.done && t.due && t.due < best) best = t.due;
  return best;
}

/** Notes in the order Lists and Shopping show them: pinned first, then by the chosen sort. */
export function sortLists(lists: TodoList[], d: Data = data): TodoList[] {
  const s = d.settings.listSort;
  const name = (l: TodoList) => l.name.toLocaleLowerCase();
  const changed = (l: TodoList) => Math.max(l.updatedAt, ...d.todos.filter((t) => t.listId === l.id).map((t) => t.updatedAt));
  const by = (a: TodoList, b: TodoList): number => {
    switch (s) {
      case 'az':
        return name(a).localeCompare(name(b));
      case 'za':
        return name(b).localeCompare(name(a));
      case 'due':
        return soonestDue(a.id, d).localeCompare(soonestDue(b.id, d)) || name(a).localeCompare(name(b));
      case 'count':
        return openCount(b.id, d) - openCount(a.id, d) || name(a).localeCompare(name(b));
      case 'recent':
        return changed(b) - changed(a);
      default:
        return a.order - b.order || a.createdAt - b.createdAt;
    }
  };
  return [...lists].sort((a, b) => Number(!!b.pinned) - Number(!!a.pinned) || by(a, b));
}
