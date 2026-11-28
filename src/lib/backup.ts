import { Directory, Encoding, Filesystem } from '@capacitor/filesystem';
import { Share } from '@capacitor/share';
import { dayKey } from './dates';
import { mergeSnapshot } from './merge';
import { isNative } from './native';
import { getData, load, tidy, update } from './store';
import type { Data } from './types';

// Backups and export: one JSON file with every list, to-do and setting. Never in it: the Home
// Assistant token (it's sealed in Android's key store) and the keys of paired phones.
//
// Automatic backups go in Documents/Plenty To Do on the phone, one a day when something changed,
// keeping the newest few. They stay there if the app is uninstalled, so Restore from a backup can
// pick one up again.

export const FOLDER = 'Plenty To Do';

export interface BackupFile {
  app: 'plenty-to-do';
  v: 1;
  exportedAt: number;
  from: string;
  data: Omit<Data, 'peers' | 'deviceId'>;
}

export function backupText(d: Data = getData()): string {
  const { peers: _p, deviceId: _id, ...rest } = d;
  const f: BackupFile = { app: 'plenty-to-do', v: 1, exportedAt: Date.now(), from: d.settings.name, data: rest };
  return JSON.stringify(f, null, 1);
}

export const backupName = (now = new Date()) => `plenty-to-do-backup-${dayKey(now)}.json`;

export function readBackup(text: string): Data {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    throw new Error("That file isn't a Plenty To Do backup.");
  }
  const f = raw as Partial<BackupFile>;
  if (f?.app !== 'plenty-to-do' || !f.data) throw new Error("That file isn't a Plenty To Do backup.");
  if ((f.v ?? 0) > 1) throw new Error('That backup is from a newer Plenty To Do. Update the app first.');
  return tidy({ ...f.data, deviceId: 'import' });
}

/** Restore: replaces everything with the backup (this phone keeps its own id and paired phones). */
export function restoreReplace(b: Data) {
  const d = getData();
  load({ ...b, deviceId: d.deviceId, peers: d.peers, setupDone: true, changedAt: Date.now() }, true);
}

/** Add alongside: lists and to-dos from the backup join this phone's (the newest of each wins). */
export function restoreAdd(b: Data): number {
  let n = 0;
  update((d) => {
    const before = new Set(d.todos.map((t) => t.id));
    const r = mergeSnapshot(d, { deviceId: 'import', name: 'Backup', haEntities: [], lists: b.lists.filter((l) => l.source !== 'ha'), todos: b.todos });
    n = r.data.todos.filter((t) => !before.has(t.id) && !t.deleted).length;
    return r.data;
  }, 'lists');
  return n;
}

/** Export: the file goes to Android's share sheet (save it to Files, Drive, email…). */
export async function exportShare() {
  const name = backupName();
  const text = backupText();
  if (!isNative()) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
    a.download = name;
    a.click();
    return;
  }
  const w = await Filesystem.writeFile({ path: name, directory: Directory.Cache, data: text, encoding: Encoding.UTF8 });
  await Share.share({ title: 'Plenty To Do backup', files: [w.uri], dialogTitle: 'Save your lists' });
}

/** A backup into Documents/Plenty To Do now. Answers where it went. */
export async function backupNow(): Promise<string> {
  const d = getData();
  if (!isNative()) {
    localStorage.setItem('ptd-backup', backupText(d));
  } else {
    const perm = await Filesystem.checkPermissions().catch(() => ({ publicStorage: 'granted' }));
    if (perm.publicStorage !== 'granted') await Filesystem.requestPermissions().catch(() => undefined);
    await Filesystem.writeFile({ path: `${FOLDER}/${backupName()}`, directory: Directory.Documents, data: backupText(d), encoding: Encoding.UTF8, recursive: true });
    await prune(d.settings.backupsKept);
  }
  update((x) => ({ ...x, lastBackupAt: Date.now() }), 'settings');
  return `Documents/${FOLDER}`;
}

async function prune(keep: number) {
  try {
    const r = await Filesystem.readdir({ path: FOLDER, directory: Directory.Documents });
    const ours = r.files
      .map((f) => f.name)
      .filter((n) => /^plenty-to-do-backup-\d{4}-\d{2}-\d{2}\.json$/.test(n))
      .sort()
      .reverse();
    for (const n of ours.slice(Math.max(1, keep))) await Filesystem.deleteFile({ path: `${FOLDER}/${n}`, directory: Directory.Documents }).catch(() => undefined);
  } catch {
    // no folder yet
  }
}

/** Called as the app opens and goes to the background: a backup when it's due. */
export async function autoBackup() {
  const d = getData();
  if (!d.settings.autoBackup || !d.setupDone) return;
  if (!d.todos.length && !d.lists.length) return;
  const last = d.lastBackupAt ?? 0;
  if (d.changedAt <= last || Date.now() - last < 20 * 3_600_000) return;
  await backupNow().catch((e) => console.error('auto backup', e));
}

/** Backup reminders: after a few to-dos, then a week after "Not now", then every 30 days (backups off). */
export function backupNudgeDue(d: Data = getData(), now = Date.now()): boolean {
  if (d.settings.autoBackup) return false;
  if (d.todos.filter((t) => !t.deleted).length < 5) return false;
  if (d.lastBackupAt && now - d.lastBackupAt < 30 * 86_400_000) return false;
  return now >= (d.settings.backupNudgeAt || 0);
}
