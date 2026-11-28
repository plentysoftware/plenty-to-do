import { Directory, Encoding, Filesystem } from '@capacitor/filesystem';
import { Share } from '@capacitor/share';
import { dayKey } from './dates';
import { mergeSnapshot } from './merge';
import { isNative, Native } from './native';
import { DEFAULT_HA, getData, liveLists, tidy, uid, update } from './store';
import type { Data, Todo, TodoList } from './types';

// Backups, export and import. A backup is one JSON file with lists, to-dos and settings. Never
// in it: the Home Assistant token, the Nextcloud password (both sealed in Android's key store) and
// the keys of paired phones.
//
// Automatic backups go, once a day when something changed, to each place that's set up:
// - Documents/Plenty To Do on the phone (on by default, no setting up). It stays if the app is
//   uninstalled.
// - A folder picked with Android's folder picker: Google Drive, OneDrive, Dropbox, Nextcloud and
//   the like show up there when their apps are installed.
// - Nextcloud (signed in from the app) or any other WebDAV server.
// Each keeps the newest few.

export const FOLDER = 'Plenty To Do';
export type Place = 'documents' | 'folder' | 'dav';

export interface BackupFile {
  app: 'plenty-to-do';
  v: 1;
  exportedAt: number;
  from: string;
  /** What's in it: everything (a backup), or what was ticked (an export). */
  parts?: { settings: boolean; haAddress: boolean };
  data: Omit<Data, 'peers' | 'deviceId'>;
}

export interface Choice {
  /** The lists to include (their to-dos go with them). */
  lists: string[];
  /** Look, colours, accessibility, reminders and the rest of Settings. */
  settings: boolean;
  /** Where Home Assistant is (never the token), so linking on a new phone is quicker. */
  haAddress: boolean;
}

export const everything = (d: Data = getData()): Choice => ({ lists: liveLists(d).map((l) => l.id), settings: true, haAddress: true });

export function backupText(d: Data = getData(), c: Choice = everything(d)): string {
  const ids = new Set(c.lists);
  const lists = d.lists.filter((l) => ids.has(l.id));
  const entities = new Set(lists.map((l) => l.entityId).filter(Boolean));
  const { peers: _p, deviceId: _id, ...rest } = d;
  const data: BackupFile['data'] = {
    ...rest,
    lists,
    todos: d.todos.filter((t) => ids.has(t.listId)),
    settings: c.settings ? { ...d.settings, backupFolder: undefined, dav: undefined } : { ...tidy({}).settings },
    ha: c.haAddress ? { ...d.ha, enabled: false } : { ...DEFAULT_HA },
    haLists: Object.fromEntries(Object.entries(d.haLists).filter(([e]) => entities.has(e))),
    backupErrors: undefined,
  };
  const f: BackupFile = { app: 'plenty-to-do', v: 1, exportedAt: Date.now(), from: d.settings.name, parts: { settings: c.settings, haAddress: c.haAddress }, data };
  return JSON.stringify(f, null, 1);
}

const pad = (n: number) => String(n).padStart(2, '0');
export const backupName = (now = new Date()) => `plenty-to-do-backup-${dayKey(now)}-${pad(now.getHours())}${pad(now.getMinutes())}.json`;

export interface Incoming {
  data: Data;
  parts: { settings: boolean; haAddress: boolean };
  from: string;
  at: number;
}

export function readBackup(text: string): Incoming {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    throw new Error("That file isn't a Plenty To Do backup.");
  }
  const f = raw as Partial<BackupFile>;
  if (f?.app !== 'plenty-to-do' || !f.data) throw new Error("That file isn't a Plenty To Do backup.");
  if ((f.v ?? 0) > 1) throw new Error('That backup is from a newer Plenty To Do. Update the app first.');
  return {
    data: tidy({ ...f.data, deviceId: 'import' }),
    parts: { settings: f.parts?.settings ?? true, haAddress: f.parts?.haAddress ?? true },
    from: typeof f.from === 'string' ? f.from : '',
    at: typeof f.exportedAt === 'number' ? f.exportedAt : 0,
  };
}

export interface ImportChoice extends Choice {
  /** Clear this phone's lists first (never ticked to start with). */
  fresh: boolean;
}

/**
 * Brings a backup in. Always alongside what's here (the newest of each to-do wins) unless `fresh`,
 * which clears this phone's lists and to-dos first. Home Assistant's lists and paired phones' lists
 * are never touched there: they come back in from Home Assistant and the phones.
 * A Home Assistant list in the backup that this phone already gets from Home Assistant is skipped;
 * any other comes in as one of this phone's own lists.
 * Answers how many to-dos came in.
 */
export function importBackup(inc: Incoming, c: ImportChoice): number {
  let n = 0;
  update((d0) => {
    let d = d0;
    if (c.fresh) {
      d = { ...d, lists: [], todos: [], haLists: {} };
    }
    const mineHa = new Set(d.ha.enabled ? d.lists.filter((l) => l.source === 'ha' && !l.deleted).map((l) => l.entityId) : []);
    const picked = new Set(c.lists);
    const lists: TodoList[] = [];
    const todos: Omit<Todo, 'remind' | 'dirty'>[] = [];
    const now = Date.now();
    for (const l of inc.data.lists) {
      if (!picked.has(l.id) || l.deleted) continue;
      const items = inc.data.todos.filter((t) => t.listId === l.id);
      if (l.source === 'ha' || l.viaPeer) {
        if (l.entityId && mineHa.has(l.entityId)) continue;
        // Home Assistant's list, on a phone that doesn't get it from there: a list of this phone's own.
        const id = uid();
        lists.push({ ...l, id, source: 'local', entityId: undefined, haFeatures: undefined, viaPeer: undefined, updatedAt: now });
        for (const t of items) todos.push({ ...t, id: uid(), listId: id, haUid: undefined, updatedAt: now });
      } else {
        lists.push(l);
        todos.push(...items);
      }
    }
    const before = new Set(d.todos.map((t) => t.id));
    const r = mergeSnapshot(d, { deviceId: 'import', name: inc.from ? `${inc.from}'s backup` : 'Backup', haEntities: [], lists, todos });
    d = r.data;
    // Reminders from the backup come back too (merging leaves them out, as other phones' don't travel).
    const remind = new Map(inc.data.todos.map((t) => [t.id, t]));
    d = { ...d, todos: d.todos.map((t) => (before.has(t.id) ? t : { ...t, remind: remind.get(t.id)?.remind, remindTime: remind.get(t.id)?.remindTime, remindDays: remind.get(t.id)?.remindDays })) };
    n = d.todos.filter((t) => !before.has(t.id) && !t.deleted).length;
    if (c.settings && inc.parts.settings) d = { ...d, settings: { ...inc.data.settings, backupFolder: d.settings.backupFolder, dav: d.settings.dav } };
    if (c.haAddress && inc.parts.haAddress && !d.ha.enabled && inc.data.ha.home) d = { ...d, ha: { ...inc.data.ha, enabled: false } };
    return { ...d, setupDone: true };
  }, 'lists');
  return n;
}

/** Export: the file goes to Android's share sheet (save it to Files, Drive, email…). */
export async function exportShare(c: Choice) {
  const name = backupName().replace('-backup-', '-export-');
  const text = backupText(getData(), c);
  if (!isNative()) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
    a.download = name;
    a.click();
    return;
  }
  const w = await Filesystem.writeFile({ path: name, directory: Directory.Cache, data: text, encoding: Encoding.UTF8 });
  await Share.share({ title: 'Plenty To Do', files: [w.uri], dialogTitle: 'Save or send your lists' });
}

/** Android 8 and 9 (no MediaStore folders): the old way, with the storage permission. */
async function documentsOld(name: string, text: string, keep: number) {
  const perm = await Filesystem.checkPermissions().catch(() => ({ publicStorage: 'granted' }));
  if (perm.publicStorage !== 'granted') await Filesystem.requestPermissions().catch(() => undefined);
  await Filesystem.writeFile({ path: `${FOLDER}/${name}`, directory: Directory.Documents, data: text, encoding: Encoding.UTF8, recursive: true });
  const r = await Filesystem.readdir({ path: FOLDER, directory: Directory.Documents }).catch(() => ({ files: [] as { name: string }[] }));
  const ours = r.files
    .map((f) => f.name)
    .filter((x) => x.startsWith('plenty-to-do-backup-') && x.endsWith('.json'))
    .sort()
    .reverse();
  for (const x of ours.slice(Math.max(1, keep))) await Filesystem.deleteFile({ path: `${FOLDER}/${x}`, directory: Directory.Documents }).catch(() => undefined);
}

export const placesOf = (d: Data = getData()): Place[] => [
  ...(d.settings.autoBackup ? (['documents'] as Place[]) : []),
  ...(d.settings.backupFolder ? (['folder'] as Place[]) : []),
  ...(d.settings.dav ? (['dav'] as Place[]) : []),
];

export const placeName = (p: Place, d: Data = getData()) =>
  p === 'documents' ? `Documents/${FOLDER}` : p === 'folder' ? (d.settings.backupFolder?.name ?? 'your folder') : d.settings.dav ? `Nextcloud (${d.settings.dav.user})` : 'Nextcloud';

/** A backup now, to every place set up (or just `only`). Answers where it went; problems are kept per place. */
export async function backupNow(only?: Place[]): Promise<{ ok: Place[]; failed: Place[] }> {
  const d = getData();
  const places = only ?? placesOf(d);
  const text = backupText(d);
  const name = backupName();
  const keep = d.settings.backupsKept;
  const ok: Place[] = [];
  const failed: Place[] = [];
  const errors: NonNullable<Data['backupErrors']> = { ...d.backupErrors };
  for (const p of places) {
    try {
      if (p === 'documents') {
        try {
          await Native.writeBackup({ target: 'documents', name, json: text, keep });
        } catch (e) {
          if (e instanceof Error && e.message === 'not-available') await documentsOld(name, text, keep);
          else throw e;
        }
      } else if (p === 'folder') await Native.writeBackup({ target: 'folder', uri: d.settings.backupFolder?.uri, name, json: text, keep });
      else await Native.writeBackup({ target: 'dav', name, json: text, keep });
      ok.push(p);
      delete errors[p];
    } catch (e) {
      failed.push(p);
      errors[p] = e instanceof Error ? e.message : String(e);
    }
  }
  update((x) => ({ ...x, lastBackupAt: ok.length ? Date.now() : x.lastBackupAt, backupErrors: Object.keys(errors).length ? errors : undefined }), 'settings');
  return { ok, failed };
}

let running = false;
/** Called as the app opens and goes to the background: a backup when one's due. */
export async function autoBackup() {
  const d = getData();
  if (running || !d.setupDone || !placesOf(d).length) return;
  if (!d.todos.length && !d.lists.length) return;
  const last = d.lastBackupAt ?? 0;
  if (d.changedAt <= last || Date.now() - last < 20 * 3_600_000) return;
  running = true;
  try {
    await backupNow();
  } finally {
    running = false;
  }
}

/** Backup reminders: nowhere set up and a few to-dos in, then a week after "Not now", then every 30 days. */
export function backupNudgeDue(d: Data = getData(), now = Date.now()): boolean {
  if (placesOf(d).length) return false;
  if (d.todos.filter((t) => !t.deleted).length < 5) return false;
  if (d.lastBackupAt && now - d.lastBackupAt < 30 * 86_400_000) return false;
  return now >= (d.settings.backupNudgeAt || 0);
}
