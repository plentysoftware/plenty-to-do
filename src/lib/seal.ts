import { xchacha20poly1305 } from '@noble/ciphers/chacha';
import { randomBytes } from '@noble/ciphers/webcrypto';

// Messages between phones are sealed with the key the two phones share (made when one scans the
// other's code): XChaCha20-Poly1305, a fresh random nonce each time. Anyone else on the Wi-Fi sees
// only noise, and a changed message won't open.

export const b64 = {
  enc(b: Uint8Array): string {
    let s = '';
    for (let i = 0; i < b.length; i += 0x8000) s += String.fromCharCode(...b.subarray(i, i + 0x8000));
    return btoa(s);
  },
  dec(s: string): Uint8Array {
    const bin = atob(s);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out;
  },
};

export const newKey = () => b64.enc(randomBytes(32));

const text = new TextEncoder();
const words = new TextDecoder();

/** A message for the Wi-Fi: {"v":1,"from":…,"n":nonce,"c":sealed}, as base64 for the bridge. */
export function seal(key: string, from: string, message: unknown): string {
  const k = b64.dec(key);
  if (k.length !== 32) throw new Error('bad key');
  const n = randomBytes(24);
  const c = xchacha20poly1305(k, n).encrypt(text.encode(JSON.stringify(message)));
  return b64.enc(text.encode(JSON.stringify({ v: 1, from, n: b64.enc(n), c: b64.enc(c) })));
}

/** Who a message says it's from (before it's opened, to pick the key). */
export function sender(wire: string): string | undefined {
  try {
    const o = JSON.parse(words.decode(b64.dec(wire))) as { from?: unknown };
    return typeof o.from === 'string' ? o.from : undefined;
  } catch {
    return undefined;
  }
}

/** Opens a message, or throws when the key's wrong or it was changed on the way. */
export function open<T = unknown>(key: string, wire: string): T {
  const o = JSON.parse(words.decode(b64.dec(wire))) as { v?: number; n?: string; c?: string };
  if (o.v !== 1 || typeof o.n !== 'string' || typeof o.c !== 'string') throw new Error('not a Plenty To Do message');
  const plain = xchacha20poly1305(b64.dec(key), b64.dec(o.n)).decrypt(b64.dec(o.c));
  return JSON.parse(words.decode(plain)) as T;
}
