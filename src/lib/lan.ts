import { useSyncExternalStore } from 'react';
import { mergeSnapshot, snapshotFor, type Snapshot } from './merge';
import { Native } from './native';
import { b64, newKey, open, seal, sender } from './seal';
import { getData, onChange, update } from './store';
import type { Peer } from './types';

// Phone to phone on the same Wi-Fi. One phone shows a QR code (its address, a one-time pairing
// key); the other scans it. From then on the two share the lists each picked, sealed with that key
// (seal.ts), whenever both have the app open on the same Wi-Fi: when it opens, every couple of
// minutes, a few seconds after a change, and with Sync now. No server and no internet.
//
// Messages (JSON, sealed): pair → paired (the first time, with the pairing key), sync → sync
// (each with a snapshot of the lists shared with the other phone), bye (unpaired).

export const LAN_PORT = 47823;
const KEY = 'ptd';
const CODE = 'PTD1:';

interface Hello {
  t: 'pair' | 'paired' | 'sync' | 'bye';
  id: string;
  name: string;
  host?: string;
  port?: number;
  snap?: Snapshot;
}

export interface PairCode {
  i: string;
  n: string;
  h: string;
  p: number;
  k: string;
}

const enc = new TextEncoder();
const dec = new TextDecoder();
export const codeText = (c: PairCode) => CODE + b64.enc(enc.encode(JSON.stringify(c)));
export function readCode(text: string): PairCode | undefined {
  const t = (text ?? '').trim();
  if (!t.startsWith(CODE)) return undefined;
  try {
    const c = JSON.parse(dec.decode(b64.dec(t.slice(CODE.length)))) as Partial<PairCode>;
    if (typeof c.i === 'string' && typeof c.n === 'string' && typeof c.h === 'string' && typeof c.p === 'number' && typeof c.k === 'string' && b64.dec(c.k).length === 32) return c as PairCode;
  } catch {
    // not ours
  }
  return undefined;
}

// ---------- state for the screens ----------

export interface LanState {
  listening: boolean;
  ip?: string;
  port?: number;
  /** A code showing: waiting for the other phone to scan it. */
  pairing?: { key: string; lists: string[] };
  /** The phone that just paired (the code screen closes). */
  justPaired?: string;
  syncing: boolean;
  error?: string;
}
let state: LanState = { listening: false, syncing: false };
const subs = new Set<() => void>();
const set = (patch: Partial<LanState>) => {
  state = { ...state, ...patch };
  subs.forEach((f) => f());
};
export const useLan = () =>
  useSyncExternalStore(
    (f) => {
      subs.add(f);
      return () => subs.delete(f);
    },
    () => state,
  );

const deviceName = () => (getData().settings.name.trim() ? `${getData().settings.name.trim()}'s phone` : 'Another phone');

function savePeer(p: Peer) {
  update((d) => ({ ...d, peers: [...d.peers.filter((x) => x.id !== p.id), p] }), 'settings');
}
export function editPeer(id: string, patch: Partial<Peer>) {
  update((d) => ({ ...d, peers: d.peers.map((p) => (p.id === id ? { ...p, ...patch } : p)) }), 'settings');
}

function hello(t: Hello['t'], peer?: Peer): Hello {
  const d = getData();
  return {
    t,
    id: d.deviceId,
    name: deviceName(),
    host: state.ip,
    port: state.port,
    snap: peer ? snapshotFor(d, peer.lists, deviceName()) : undefined,
  };
}

/** Takes a peer's snapshot in, and shares back whatever lists it sent. */
function takeIn(peerId: string, raw: Snapshot | undefined) {
  if (!raw || !Array.isArray(raw.lists) || !Array.isArray(raw.todos)) return;
  const blocked = new Set(getData().peers.find((x) => x.id === peerId)?.blocked ?? []);
  const snap: Snapshot = { ...raw, lists: raw.lists.filter((l) => !blocked.has(l?.id)), todos: raw.todos.filter((t) => !blocked.has(t?.listId)) };
  let came: string[] = [];
  update(
    (d) => {
      const r = mergeSnapshot(d, snap);
      came = r.listIds;
      return r.data;
    },
    'sync',
    snap.lists.map((l) => l.id),
  );
  if (came.length) {
    const p = getData().peers.find((x) => x.id === peerId);
    if (p) editPeer(peerId, { lists: [...new Set([...p.lists, ...came])] });
  }
}

// ---------- answering ----------

async function onMessage(e: { key: string; conn: string; from: string; data: string }) {
  if (e.key !== KEY) return;
  const reply = (m?: string) => Native.lanReply({ conn: e.conn, data: m }).catch(() => undefined);
  const d = getData();
  const from = sender(e.data);
  const peer = d.peers.find((p) => p.id === from);
  let key = peer?.key;
  let m: Hello | undefined;
  try {
    if (key) m = open<Hello>(key, e.data);
  } catch {
    m = undefined;
  }
  if (!m && state.pairing) {
    try {
      key = state.pairing.key;
      m = open<Hello>(key, e.data);
    } catch {
      m = undefined;
    }
  }
  if (!m || !key || m.id !== from) return reply();
  const host = m.host || e.from;
  const port = m.port || LAN_PORT;
  if (m.t === 'pair' && state.pairing && key === state.pairing.key) {
    const p: Peer = { id: m.id, name: m.name, key, host, port, lists: [...new Set([...state.pairing.lists, ...(m.snap?.lists.map((l) => l.id) ?? [])])], pairedAt: Date.now(), lastSync: Date.now() };
    savePeer(p);
    takeIn(p.id, m.snap);
    set({ pairing: undefined, justPaired: m.name });
    return reply(seal(key, d.deviceId, hello('paired', getData().peers.find((x) => x.id === p.id))));
  }
  if (m.t === 'sync' && peer) {
    editPeer(peer.id, { host, port, name: m.name, lastSync: Date.now(), lastError: undefined });
    takeIn(peer.id, m.snap);
    return reply(seal(key, d.deviceId, hello('sync', getData().peers.find((x) => x.id === peer.id))));
  }
  if (m.t === 'bye' && peer) {
    update((dd) => ({ ...dd, peers: dd.peers.filter((p) => p.id !== peer.id) }), 'settings');
    return reply();
  }
  return reply();
}

let started = false;
export async function startLan() {
  if (!started) {
    started = true;
    await Native.addListener('lanMessage', (e) => void onMessage(e)).catch(() => undefined);
    onChange((kind, listIds) => {
      if (kind !== 'todos' && kind !== 'lists') return;
      const shared = getData().peers.some((p) => p.lists.some((l) => listIds.includes(l)));
      if (shared) later(5000);
    });
  }
  try {
    const { ip } = await Native.lanInfo();
    if (!ip) return set({ listening: false, ip: undefined });
    const { port } = await Native.lanListen({ key: KEY, port: LAN_PORT });
    set({ listening: true, ip, port, error: undefined });
  } catch (e) {
    set({ listening: false, error: e instanceof Error ? e.message : String(e) });
  }
}

export async function stopLan() {
  if (timer) clearTimeout(timer);
  timer = undefined;
  await Native.lanStop({ key: KEY }).catch(() => undefined);
  set({ listening: false, pairing: undefined });
}

// ---------- asking ----------

async function ask(host: string, port: number, key: string, m: Hello, timeoutMs = 3000): Promise<Hello | undefined> {
  const { id } = await Native.lanDial({ host, port, timeoutMs });
  try {
    const { data } = await Native.lanAsk({ id, data: seal(key, getData().deviceId, m), timeoutMs: 20_000 });
    if (!data) return undefined;
    return open<Hello>(key, data);
  } finally {
    await Native.lanClose({ id }).catch(() => undefined);
  }
}

/** Shows a code: answers what goes in the QR. */
export async function showCode(lists: string[]): Promise<PairCode> {
  await startLan();
  if (!state.ip || !state.port) throw new Error(state.error ?? 'This phone needs to be on Wi-Fi to share.');
  const key = newKey();
  set({ pairing: { key, lists }, justPaired: undefined });
  return { i: getData().deviceId, n: deviceName(), h: state.ip, p: state.port, k: key };
}
export function setPairingLists(lists: string[]) {
  if (state.pairing) set({ pairing: { ...state.pairing, lists } });
}
export function cancelCode() {
  set({ pairing: undefined });
}
export const clearJustPaired = () => set({ justPaired: undefined });

/** The other phone's code was scanned: pairs with it. Answers its name. */
export async function pairWith(c: PairCode, lists: string[]): Promise<string> {
  await startLan();
  if (c.i === getData().deviceId) throw new Error("That's this phone's own code. Scan it with the other phone.");
  const pre: Peer = { id: c.i, name: c.n, key: c.k, host: c.h, port: c.p, lists, pairedAt: Date.now() };
  let r: Hello | undefined;
  try {
    r = await ask(c.h, c.p, c.k, hello('pair', pre), 5000);
  } catch {
    throw new Error("Couldn't reach the other phone. Check both are on the same Wi-Fi and its code is still showing.");
  }
  if (!r || r.t !== 'paired' || r.id !== c.i) throw new Error('The other phone said no. Show a new code on it and scan again.');
  savePeer({ ...pre, name: r.name, host: r.host || c.h, port: r.port || c.p, lists: [...new Set([...lists, ...(r.snap?.lists.map((l) => l.id) ?? [])])], lastSync: Date.now() });
  takeIn(c.i, r.snap);
  return r.name;
}

/** One round with every paired phone (the ones on this Wi-Fi answer). */
export async function syncPeers(manual = false): Promise<{ ok: number; missed: number }> {
  const peers = getData().peers;
  if (!peers.length) return { ok: 0, missed: 0 };
  if (!state.listening) await startLan();
  if (!state.ip) {
    if (manual) set({ error: 'This phone isn’t on Wi-Fi.' });
    return { ok: 0, missed: peers.length };
  }
  set({ syncing: true });
  let ok = 0;
  let missed = 0;
  for (const p of peers) {
    try {
      const r = await ask(p.host, p.port || LAN_PORT, p.key, hello('sync', p));
      if (!r || r.t !== 'sync' || r.id !== p.id) throw new Error('no answer');
      editPeer(p.id, { name: r.name, host: r.host || p.host, port: r.port || p.port, lastSync: Date.now(), lastError: undefined });
      takeIn(p.id, r.snap);
      ok++;
    } catch {
      missed++;
      editPeer(p.id, { lastError: 'Not found on this Wi-Fi. Open Plenty To Do on it.' });
    }
  }
  set({ syncing: false });
  return { ok, missed };
}

/** Unpairs (and tells the other phone, if it's about). The lists stay on both phones. */
export async function forgetPeer(id: string) {
  const p = getData().peers.find((x) => x.id === id);
  update((d) => ({ ...d, peers: d.peers.filter((x) => x.id !== id) }), 'settings');
  if (p) await ask(p.host, p.port, p.key, hello('bye'), 1500).catch(() => undefined);
}

let timer: ReturnType<typeof setTimeout> | undefined;
let foreground = true;
function later(ms: number) {
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => {
    timer = undefined;
    void syncPeers().finally(() => {
      if (foreground && getData().peers.length) later(120_000);
    });
  }, ms);
}

export function lanForeground(on: boolean) {
  foreground = on;
  if (on) {
    void startLan().then(() => {
      if (getData().peers.length) later(800);
    });
  } else void stopLan();
}

