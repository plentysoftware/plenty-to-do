import { Capacitor, registerPlugin, type PluginListenerHandle } from '@capacitor/core';

// The app's own Android code (android/app/src/main/java/family/plenty/todo/PlentyNativePlugin.java).
// Off the phone (the browser while developing) a stand-in answers instead, so the screens still work.

export interface HaAnswer {
  status: number;
  body: string;
  /** Which address answered. */
  via: 'home' | 'away';
}

export interface PlentyNative {
  /** Saves where Home Assistant is, and (when given) its long-lived access token, sealed in Android's key store. */
  haSetup(o: { home: string; away: string; token?: string }): Promise<void>;
  haHasToken(): Promise<{ has: boolean }>;
  haForget(): Promise<void>;
  /** One call to Home Assistant's API (/api/...): home address first, then away. */
  haRequest(o: { method: 'GET' | 'POST'; path: string; body?: string; token?: string; home?: string; away?: string }): Promise<HaAnswer>;
  /** What the background check needs (lists to watch, what this phone has already seen). */
  bgConfig(o: { json: string }): Promise<void>;
  /** Where a tapped notification asked to go ("list:<id>" or "page:<settings page>"), once. */
  takeOpen(): Promise<{ open?: string }>;
  /** The app's on screen: the "someone changed a list" notifications have done their job. */
  bgSeen(): Promise<void>;
  /** This phone's address on the Wi-Fi (none when it isn't on Wi-Fi). */
  lanInfo(): Promise<{ ip?: string }>;
  lanDial(o: { host: string; port: number; timeoutMs?: number }): Promise<{ id: string }>;
  lanAsk(o: { id: string; data: string; timeoutMs?: number }): Promise<{ data: string }>;
  lanClose(o: { id: string }): Promise<void>;
  lanListen(o: { key: string; port?: number }): Promise<{ port: number }>;
  lanReply(o: { conn: string; data?: string }): Promise<void>;
  lanStop(o: { key: string }): Promise<void>;
  addListener(event: 'lanMessage', fn: (e: { key: string; conn: string; from: string; data: string }) => void): Promise<PluginListenerHandle>;
  addListener(event: 'lanEnded', fn: (e: { key: string; conn: string }) => void): Promise<PluginListenerHandle>;
  /** Queues the launcher icon: Android switches it when you leave the app. */
  setIcon(o: { id: string }): Promise<{ ok: boolean }>;
  applyIconNow(): Promise<void>;
  showKeyboard(): Promise<void>;
  pickFolder(): Promise<{ uri: string; name: string }>;
  writeBackup(o: { target: 'documents' | 'folder' | 'dav'; uri?: string; name: string; json: string; keep: number }): Promise<void>;
  davSetup(o: { url: string; user: string; pass: string }): Promise<{ folder: string }>;
  nextcloudSignin(o: { server: string }): Promise<{ folder: string; user: string; server: string }>;
  nextcloudCancel(): Promise<void>;
  davForget(): Promise<void>;
  /** Opens Android's settings page for this app's alarms and reminders, or battery. */
  openSettings(o: { page: 'alarms' | 'battery' | 'app' }): Promise<void>;
}

export const isNative = () => Capacitor.isNativePlatform();

const web: PlentyNative = {
  async haSetup(o) {
    localStorage.setItem('ptd-ha', JSON.stringify(o));
  },
  async haHasToken() {
    const s = JSON.parse(localStorage.getItem('ptd-ha') ?? '{}') as { token?: string };
    return { has: !!s.token };
  },
  async haForget() {
    localStorage.removeItem('ptd-ha');
  },
  async haRequest(o) {
    const s = JSON.parse(localStorage.getItem('ptd-ha') ?? '{}') as { home?: string; away?: string; token?: string };
    const token = o.token ?? s.token;
    const tries: ['home' | 'away', string | undefined][] = [
      ['home', o.home ?? s.home],
      ['away', o.away ?? s.away],
    ];
    let last: unknown;
    for (const [via, base] of tries) {
      if (!base) continue;
      try {
        const r = await fetch(base + o.path, {
          method: o.method,
          headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
          body: o.body,
        });
        return { status: r.status, body: await r.text(), via };
      } catch (e) {
        last = e;
      }
    }
    throw last instanceof Error ? last : new Error("Couldn't reach Home Assistant.");
  },
  async bgConfig() {},
  async takeOpen() {
    return {};
  },
  async bgSeen() {},
  async lanInfo() {
    return {};
  },
  async lanDial() {
    throw new Error('Wi-Fi sharing works in the phone app only.');
  },
  async lanAsk() {
    throw new Error('Wi-Fi sharing works in the phone app only.');
  },
  async lanClose() {},
  async lanListen() {
    throw new Error('Wi-Fi sharing works in the phone app only.');
  },
  async lanReply() {},
  async lanStop() {},
  async addListener() {
    return { remove: async () => {} };
  },
  async setIcon() {
    return { ok: false };
  },
  async applyIconNow() {},
  async showKeyboard() {},
  async pickFolder() {
    throw new Error('Picking a folder works in the phone app only.');
  },
  async writeBackup(o) {
    localStorage.setItem(`ptd-backup-${o.target}`, o.json);
  },
  async davSetup(o) {
    return { folder: `${o.url.replace(/\/$/, '')}/Plenty%20To%20Do/` };
  },
  async nextcloudSignin() {
    throw new Error('Nextcloud sign-in works in the phone app only.');
  },
  async nextcloudCancel() {},
  async davForget() {},
  async openSettings() {},
};

export const Native: PlentyNative = isNative() ? registerPlugin<PlentyNative>('PlentyNative') : web;
