import { Directory, Encoding, Filesystem } from '@capacitor/filesystem';
import { isNative } from './native';
import { emptyData, load, setSaver, tidy } from './store';
import type { Data } from './types';

// Everything is kept in one file in the app's own private storage. Each save writes a new copy
// next to it and then swaps it in, so a phone that dies mid-save keeps the last good copy.

const FILE = 'plenty-to-do.json';
const TEMP = 'plenty-to-do.json.new';
const KEY = 'plenty-to-do';

async function readFile(): Promise<string | undefined> {
  if (!isNative()) return localStorage.getItem(KEY) ?? undefined;
  for (const path of [FILE, TEMP]) {
    try {
      const r = await Filesystem.readFile({ path, directory: Directory.Data, encoding: Encoding.UTF8 });
      if (typeof r.data === 'string' && r.data.trim()) return r.data;
    } catch {
      // not there yet
    }
  }
  return undefined;
}

let pending: Data | undefined;
let timer: ReturnType<typeof setTimeout> | undefined;
let writing: Promise<void> = Promise.resolve();

async function write(d: Data) {
  const text = JSON.stringify(d);
  if (!isNative()) {
    localStorage.setItem(KEY, text);
    return;
  }
  await Filesystem.writeFile({ path: TEMP, directory: Directory.Data, data: text, encoding: Encoding.UTF8 });
  // Out with the old copy first (the new one is safe in TEMP, which start() also reads).
  await Filesystem.deleteFile({ path: FILE, directory: Directory.Data }).catch(() => undefined);
  await Filesystem.rename({ from: TEMP, to: FILE, directory: Directory.Data, toDirectory: Directory.Data });
}

/** Saves now (the app going to the background). */
export function flush(): Promise<void> {
  if (timer) clearTimeout(timer);
  timer = undefined;
  const d = pending;
  pending = undefined;
  if (d) writing = writing.then(() => write(d)).catch((e) => console.error('save failed', e));
  return writing;
}

export async function start(): Promise<Data> {
  const text = await readFile();
  let d: Data;
  try {
    d = text ? tidy(JSON.parse(text)) : emptyData();
  } catch {
    d = emptyData();
  }
  setSaver((next) => {
    pending = next;
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => void flush(), 250);
  });
  load(d, !text);
  return d;
}
