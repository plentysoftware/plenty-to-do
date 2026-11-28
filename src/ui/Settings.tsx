import { useEffect, useRef, useState } from 'react';
import { backupNow, exportShare, readBackup, restoreAdd, restoreReplace } from '../lib/backup';
import { timeWords } from '../lib/dates';
import { useHaStatus } from '../lib/ha';
import { Native } from '../lib/native';
import { askForNotifications, exactAllowed, notificationsAllowed, openExactSetting } from '../lib/reminders';
import { emptyData, load, LOOK_COLOURS, setSettings, useData } from '../lib/store';
import { ACCENTS, BARS, isHex } from '../lib/theme';
import type { Data, Look } from '../lib/types';
import { Banner, Confirm, Field, Icon, Info, Logo, NavRow, Sheet, showToast, SwitchRow } from './components';
import { DevicesScreen } from './Devices';
import { HaConnect, HaSettings } from './HomeAssistant';
import { ago } from './ListView';
import { openSettings, pop, replaceTop, type SettingsPage } from './nav';

export function SettingsScreen() {
  const d = useData();
  const ha = useHaStatus();
  return (
    <div className="page">
      <Banner title="Settings" sub={`Plenty To Do ${__APP_VERSION__}`} subIcon="cog" />
      <div className="scroll">
        <div className="body">
          <div className="card">
            <NavRow icon="user" label="Your name" value={d.settings.name || 'Not set'} onClick={() => openSettings('you')} />
            <NavRow icon="palette" label="Look and colours" value={d.settings.look === 'planner' ? 'Planner' : 'Sticky notes'} onClick={() => openSettings('look')} />
            <NavRow icon="bell" label="Notifications and reminders" onClick={() => openSettings('notifications')} />
          </div>
          <h2 className="h2">Sync</h2>
          <div className="card">
            <NavRow
              icon="home"
              label="Home Assistant"
              value={d.ha.enabled ? (ha.error ? 'Not syncing' : ha.okAt ? `Synced ${ago(ha.okAt)}` : 'Linked') : 'Not linked'}
              onClick={() => openSettings(d.ha.enabled ? 'ha' : 'ha-link')}
            />
            <NavRow icon="wifi" label="Share with a device" value={d.peers.length ? `${d.peers.length} paired` : 'Phone to phone on Wi-Fi'} onClick={() => openSettings('devices')} />
          </div>
          <h2 className="h2">Your data</h2>
          <div className="card">
            <NavRow icon="box" label="Backups, import and export" value={d.lastBackupAt ? `Last backup ${ago(d.lastBackupAt)}` : 'No backup yet'} onClick={() => openSettings('data')} />
          </div>
          <h2 className="h2">More</h2>
          <div className="card">
            <NavRow icon="text" label="Accessibility" onClick={() => openSettings('accessibility')} />
            <NavRow icon="shield" label="Privacy and agreement" onClick={() => openSettings('privacy')} />
            <NavRow icon="help" label="Help" onClick={() => openSettings('help')} />
            <NavRow icon="info" label="About" onClick={() => openSettings('about')} />
            <NavRow icon="alert" label="Advanced" onClick={() => openSettings('advanced')} />
          </div>
        </div>
      </div>
    </div>
  );
}

export function SettingsPageView({ s }: { s: SettingsPage }) {
  switch (s) {
    case 'you':
      return <YouPage />;
    case 'look':
      return <LookPage />;
    case 'notifications':
      return <NotificationsPage />;
    case 'ha':
      return <HaSettings onBack={pop} onChange={() => replaceTop({ p: 'settings', s: 'ha-link' })} />;
    case 'ha-link':
    case 'ha-lists':
      return <HaConnect onBack={pop} onDone={() => replaceTop({ p: 'settings', s: 'ha' })} />;
    case 'devices':
      return <DevicesScreen onBack={pop} />;
    case 'data':
      return <DataPage />;
    case 'accessibility':
      return <AccessibilityPage />;
    case 'privacy':
      return <PrivacyPage />;
    case 'help':
      return <HelpPage />;
    case 'about':
      return <AboutPage />;
    case 'advanced':
      return <AdvancedPage />;
  }
}

function Shell({ title, sub, icon, children }: { title: string; sub?: string; icon?: string; children: React.ReactNode }) {
  return (
    <div className="page">
      <Banner title={title} sub={sub} subIcon={icon} back={pop} />
      <div className="scroll">
        <div className="body">{children}</div>
      </div>
    </div>
  );
}

function YouPage() {
  const d = useData();
  const [name, setName] = useState(d.settings.name);
  return (
    <Shell title="Your name" icon="user" sub="Used for the greeting and sharing">
      <Field label="What should we call you?">
        <input className="input" value={name} placeholder="Your name or a nickname" onChange={(e) => setName(e.target.value)} />
      </Field>
      <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.25rem' }}>
        Where it's used
        <Info title="Your name">
          <span>The greeting on the Lists screen, and the name other phones see when you share lists with them (“Emily's phone”).</span>
          <span>It stays on your phones. It's never sent anywhere else.</span>
        </Info>
      </span>
      <button
        className="btn"
        onClick={() => {
          setSettings({ name: name.trim() });
          showToast('Saved');
          pop();
        }}
      >
        Save
      </button>
    </Shell>
  );
}

export function LookChoice({ value, onPick }: { value: Look; onPick: (l: Look) => void }) {
  const card = (look: Look, title: string, sub: string) => {
    const c = LOOK_COLOURS[look];
    const ground = look === 'planner' ? '#F6F4FA' : '#FFFFFF';
    const notes = ['#FBE7A1', '#F8D3D9', '#CDEBD9', '#D3E4F7'];
    return (
      <button className="look-card" aria-pressed={value === look} onClick={() => onPick(look)}>
        {value === look && (
          <span className="tickmark" aria-hidden="true">
            <Icon name="check" size={16} stroke={2.8} />
          </span>
        )}
        <span className="mini" aria-hidden="true" style={{ background: ground, border: '1px solid var(--line)' }}>
          <span className="mini-bar" style={{ background: c.bar, display: 'block' }}>
            <span style={{ display: 'block', width: '6.5rem', height: '0.625rem', borderRadius: 5, background: '#fff' }} />
            <span style={{ display: 'block', width: '4.25rem', height: '0.375rem', borderRadius: 3, background: c.accent, marginTop: '0.375rem' }} />
          </span>
          <span className="mini-grid">
            {notes.map((n, i) =>
              look === 'sticky' ? (
                <span key={i} style={{ height: '2.5rem', borderRadius: '3px 3px 8px 3px', background: n }} />
              ) : (
                <span key={i} style={{ height: '2.5rem', borderRadius: 8, background: '#fff', border: '1px solid #E7E2F1', display: 'flex', alignItems: 'center', gap: 6, padding: '0 6px' }}>
                  <span style={{ width: 16, height: 16, borderRadius: 5, background: '#ECE6FB' }} />
                  <span style={{ flex: 1, height: 5, borderRadius: 3, background: '#5B45B0' }} />
                </span>
              ),
            )}
          </span>
        </span>
        <span style={{ display: 'flex', flexDirection: 'column', gap: '0.125rem' }}>
          <span style={{ fontSize: '1.0625rem', fontWeight: 700 }}>{title}</span>
          <span className="small muted">{sub}</span>
        </span>
      </button>
    );
  };
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '0.875rem' }}>
      {card('sticky', 'Sticky notes', 'Bright notes on a clean board. The default.')}
      {card('planner', 'Planner', 'Calm cards in plum and lavender.')}
    </div>
  );
}

/** Picking a look brings its colours, unless the colours were changed by hand. */
export function pickLook(d: Data, look: Look) {
  const s = d.settings;
  const own = !Object.values(LOOK_COLOURS).some((c) => c.bar === s.barColour && c.accent === s.accentColour);
  setSettings(own ? { look } : { look, barColour: LOOK_COLOURS[look].bar, accentColour: LOOK_COLOURS[look].accent });
}

function ColourPicker({ label, value, presets, onPick }: { label: string; value: string; presets: readonly { id: string; name: string; hex: string }[]; onPick: (hex: string) => void }) {
  const [own, setOwn] = useState(presets.some((p) => p.hex.toLowerCase() === value.toLowerCase()) ? '' : value);
  return (
    <div className="card pad">
      <span className="t-strong">{label}</span>
      <div className="swatches">
        {presets.map((p) => (
          <button key={p.id} className="swatch" style={{ background: p.hex }} aria-label={p.name} aria-pressed={p.hex.toLowerCase() === value.toLowerCase()} onClick={() => onPick(p.hex)}>
            {p.hex.toLowerCase() === value.toLowerCase() && <Icon name="check" size={18} color={p.id === 'charcoal' || p.id === 'navy' || p.id === 'plum' || p.id === 'forest' ? '#fff' : '#23211C'} stroke={2.6} />}
          </button>
        ))}
        <label className="swatch" style={{ background: own && isHex(own) ? own : 'var(--card)', position: 'relative' }} aria-label="Your own colour">
          <Icon name="plus" size={18} />
          <input
            type="color"
            value={isHex(value) ? value : '#000000'}
            onChange={(e) => {
              setOwn(e.target.value);
              onPick(e.target.value);
            }}
            style={{ position: 'absolute', inset: 0, opacity: 0, width: '100%', height: '100%' }}
          />
        </label>
      </div>
    </div>
  );
}

function LookPage() {
  const d = useData();
  const s = d.settings;
  return (
    <Shell title="Look and colours" icon="palette" sub="Changes show straight away">
      <h2 className="h2">Layout</h2>
      <LookChoice value={s.look} onPick={(l) => pickLook(d, l)} />
      <h2 className="h2">Colours</h2>
      <ColourPicker label="Note colour (buttons, ticks and the app icon's note)" value={s.accentColour} presets={ACCENTS} onPick={(hex) => setSettings({ accentColour: hex })} />
      <ColourPicker label="Top bar and menu colour" value={s.barColour} presets={BARS} onPick={(hex) => setSettings({ barColour: hex })} />
      <div className="card">
        <div className="row">
          <Logo size={56} note={s.accentColour} bar={s.barColour} />
          <span className="grow">
            <span className="label">App icon follows the colours</span>
            <span className="small muted">The closest of the app's icons. Some launchers take a moment to update it.</span>
          </span>
          <span className="switch">
            <input type="checkbox" role="switch" aria-label="App icon follows the colours" checked={s.iconFollows} onChange={(e) => setSettings({ iconFollows: e.target.checked })} />
            <span />
          </span>
        </div>
      </div>
      <h2 className="h2">Dark mode</h2>
      <div className="choices" role="group" aria-label="Dark mode">
        {(
          [
            ['system', 'Same as the phone'],
            ['light', 'Light'],
            ['dark', 'Dark'],
          ] as const
        ).map(([v, label]) => (
          <button key={v} className="choice" aria-pressed={s.darkMode === v} onClick={() => setSettings({ darkMode: v })}>
            {label}
          </button>
        ))}
      </div>
      <div className="card">
        <SwitchRow label="True black" sub="A black background in dark mode. Easier on OLED screens' batteries." checked={s.trueBlack} onChange={(v) => setSettings({ trueBlack: v })} />
      </div>
      <button className="btn white" onClick={() => setSettings({ barColour: LOOK_COLOURS[s.look].bar, accentColour: LOOK_COLOURS[s.look].accent })}>
        Back to the {s.look === 'planner' ? 'Planner' : 'Sticky notes'} colours
      </button>
    </Shell>
  );
}

function NotificationsPage() {
  const d = useData();
  const s = d.settings;
  const [allowed, setAllowed] = useState<boolean>();
  const [exact, setExact] = useState<boolean>();
  const check = () => {
    void notificationsAllowed().then(setAllowed);
    void exactAllowed().then(setExact);
  };
  useEffect(check, []);
  return (
    <Shell title="Notifications" icon="bell" sub="Reminders and news from others">
      {allowed === false && (
        <div className="warn-box" style={{ flexDirection: 'column' }}>
          <span>Notifications are off for Plenty To Do, so reminders can't show.</span>
          <button
            className="btn small"
            onClick={async () => {
              const ok = await askForNotifications();
              if (!ok) await Native.openSettings({ page: 'app' }).catch(() => undefined);
              check();
            }}
          >
            Turn them on
          </button>
        </div>
      )}
      <div className="card">
        <SwitchRow label="Reminders" sub="The ones you set on to-dos." checked={s.reminders} onChange={(v) => setSettings({ reminders: v })} />
        <label className="row">
          <span className="grow">
            <span className="label">Reminder time for a day</span>
            <span className="small muted">When a reminder goes off for a to-do with a day but no time.</span>
          </span>
          <input type="time" className="input" style={{ width: '7.5rem' }} value={s.dayReminderTime} aria-label="Reminder time for a day" onChange={(e) => e.target.value && setSettings({ dayReminderTime: e.target.value })} />
        </label>
        <SwitchRow
          label="Tell me when someone adds to a list"
          sub="From Home Assistant, while the app is closed."
          checked={s.notifyOthers}
          onChange={(v) => {
            setSettings({ notifyOthers: v });
            if (v) void askForNotifications().then(setAllowed);
          }}
        />
      </div>
      {exact === false && (
        <div className="info-box" style={{ flexDirection: 'column' }}>
          <span>Android may hold reminders back a few minutes to save battery. Allow “Alarms and reminders” for Plenty To Do to have them right on time.</span>
          <button className="btn small" onClick={() => void openExactSetting().then(check)}>
            Open the setting
          </button>
        </div>
      )}
      <span className="small muted">Reminders for a day go off at {timeWords(s.dayReminderTime)}.</span>
    </Shell>
  );
}

function AccessibilityPage() {
  const d = useData();
  const s = d.settings;
  return (
    <Shell title="Accessibility" icon="text" sub="Bigger, bolder, calmer">
      <h2 className="h2">Text size</h2>
      <div className="choices" role="group" aria-label="Text size">
        {(
          [
            ['normal', 'Normal'],
            ['large', 'Large'],
            ['larger', 'Larger'],
          ] as const
        ).map(([v, label]) => (
          <button key={v} className="choice" aria-pressed={s.textSize === v} onClick={() => setSettings({ textSize: v })}>
            {label}
          </button>
        ))}
      </div>
      <div className="card">
        <SwitchRow label="Bold text" checked={s.boldText} onChange={(v) => setSettings({ boldText: v })} />
        <SwitchRow label="Less movement" sub="No tilted notes or pop-in animations." checked={s.reduceMotion} onChange={(v) => setSettings({ reduceMotion: v })} />
      </div>
      <span className="small muted">Android's own font size and screen reader (TalkBack) work in the app too.</span>
    </Shell>
  );
}

function DataPage() {
  const d = useData();
  const file = useRef<HTMLInputElement>(null);
  const [incoming, setIncoming] = useState<Data>();
  const [error, setError] = useState<string>();
  return (
    <Shell title="Backups and data" icon="box" sub={d.lastBackupAt ? `Last backup ${ago(d.lastBackupAt)}` : 'No backup yet'}>
      <div className="card">
        <SwitchRow
          label="Back up automatically"
          sub="A copy in Documents/Plenty To Do each day your lists change. It stays there if the app is uninstalled."
          checked={d.settings.autoBackup}
          onChange={(v) => {
            setSettings({ autoBackup: v });
            if (v) void backupNow().catch(() => undefined);
          }}
        />
        <label className="row">
          <span className="grow">
            <span className="label">Backups to keep</span>
          </span>
          <select className="input" style={{ width: '5.5rem' }} value={d.settings.backupsKept} aria-label="Backups to keep" onChange={(e) => setSettings({ backupsKept: Number(e.target.value) })}>
            {[3, 5, 10, 30].map((n) => (
              <option key={n} value={n}>
                {n}
              </option>
            ))}
          </select>
        </label>
      </div>
      <div className="btn-col">
        <button
          className="btn"
          onClick={async () => {
            try {
              const where = await backupNow();
              showToast(`Backed up to ${where}`);
            } catch (e) {
              showToast(`Couldn't back up: ${e instanceof Error ? e.message : e}`);
            }
          }}
        >
          <Icon name="download" size={18} /> Back up now
        </button>
        <button className="btn white" onClick={() => void exportShare().catch(() => undefined)}>
          <Icon name="upload" size={18} /> Export (send or save a copy)
        </button>
        <button className="btn white" onClick={() => file.current?.click()}>
          <Icon name="file" size={18} /> Import or restore a backup
        </button>
      </div>
      <input
        ref={file}
        type="file"
        accept="application/json,.json"
        hidden
        onChange={async (e) => {
          const f = e.target.files?.[0];
          e.target.value = '';
          if (!f) return;
          try {
            setIncoming(readBackup(await f.text()));
            setError(undefined);
          } catch (err) {
            setError(err instanceof Error ? err.message : String(err));
          }
        }}
      />
      {error && <div className="warn-box">{error}</div>}
      <div className="info-box">
        <Icon name="info" size={18} />
        <span>Backups hold your lists, to-dos and settings. Never the Home Assistant token or the keys of paired phones, so you'll link those again on a new phone.</span>
      </div>
      {incoming && (
        <Sheet title="Import this backup?" onClose={() => setIncoming(undefined)}>
          <p className="p muted">
            {incoming.lists.filter((l) => !l.deleted).length} lists and {incoming.todos.filter((t) => !t.deleted).length} to-dos.
          </p>
          <div className="btn-col">
            <button
              className="btn"
              onClick={() => {
                const n = restoreAdd(incoming);
                setIncoming(undefined);
                showToast(`Added ${n} to-dos alongside yours`);
              }}
            >
              Add alongside what's here
            </button>
            <button
              className="btn danger"
              onClick={() => {
                restoreReplace(incoming);
                setIncoming(undefined);
                showToast('Restored');
              }}
            >
              Replace everything here
            </button>
          </div>
        </Sheet>
      )}
    </Shell>
  );
}

export function AgreementText() {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '0.875rem' }}>
      <div className="card pad">
        <span className="t-strong">Your lists stay on your phone</span>
        <span className="small muted">No account, no ads, no tracking. Nothing is sent to us. Ever.</span>
      </div>
      <div className="card pad">
        <span className="t-strong">You choose where they go</span>
        <span className="small muted">Only to your own Home Assistant, and to phones you pair with on your Wi-Fi.</span>
      </div>
      <div className="card pad">
        <span className="t-strong">Free and open source</span>
        <span className="small muted">GPL-3.0. Provided as is, with no warranty. Keep a backup of anything important.</span>
      </div>
    </div>
  );
}

function PrivacyPage() {
  return (
    <Shell title="Privacy" icon="shield" sub="What happens to your lists">
      <AgreementText />
      <div className="card pad small" style={{ lineHeight: 1.5 }}>
        <span className="t-strong">The details</span>
        <span>Everything is saved in the app's own storage on this phone, and in backups in Documents/Plenty To Do if automatic backups are on.</span>
        <span>Home Assistant: the app talks only to the addresses you type, with the token you paste (sealed in Android's key store). Plain http is only used for addresses on your home network or Tailscale.</span>
        <span>Sharing with a device: lists go straight to the other phone over your Wi-Fi, sealed with a key only the two phones have. Nothing goes over the internet.</span>
        <span>Permissions are asked when they're first needed: notifications for reminders, the camera to scan a pairing code.</span>
      </div>
      <a className="link" href="https://github.com/d-plenty/plenty-to-do/blob/main/PRIVACY.md" target="_blank" rel="noreferrer">
        Full privacy policy and agreement on GitHub <Icon name="right" size={14} />
      </a>
    </Shell>
  );
}

function HelpPage() {
  const q = (title: string, body: string) => (
    <div className="card pad">
      <span className="t-strong">{title}</span>
      <span className="small muted" style={{ lineHeight: 1.5 }}>
        {body}
      </span>
    </div>
  );
  return (
    <Shell title="Help" icon="help" sub="Quick answers">
      {q('Add several at once', 'On a shopping list, type them with commas: milk, bread, eggs.')}
      {q('Repeating to-dos', 'Tick one off and it comes back on its next day. Undo puts it back.')}
      {q('Home Assistant lists', "Lists come from Home Assistant's to-do lists (the Local To-do integration, or Shopping List). Make new lists there and they show up here.")}
      {q("Home Assistant isn't syncing", 'Check the address works in the phone’s browser, and that the token is still in Home Assistant (your name → Security). Away from home, add an away address.')}
      {q('Sharing with another phone', 'Both phones need the app open and the same Wi-Fi to keep in step. Changes wait until they next see each other.')}
      <a className="link" href="https://github.com/d-plenty/plenty-to-do/issues" target="_blank" rel="noreferrer">
        Report a problem or ask for something on GitHub <Icon name="right" size={14} />
      </a>
    </Shell>
  );
}

function AboutPage() {
  return (
    <Shell title="About" icon="info" sub={`Version ${__APP_VERSION__}`}>
      <div className="card pad" style={{ alignItems: 'center', textAlign: 'center' }}>
        <Logo size={88} />
        <span className="title">Plenty To Do</span>
        <span className="small muted">Free, open-source to-do lists. Local first, works offline, syncs with Home Assistant.</span>
        <span className="tiny muted">By D Plenty · GPL-3.0</span>
      </div>
      <h2 className="h2">Credits</h2>
      <div className="card pad small" style={{ lineHeight: 1.5 }}>
        <span>Capacitor (MIT) · React (MIT) · zxing-cpp / zxing-wasm (Apache-2.0 / MIT) for scanning codes · qrcode-generator (MIT) · noble-ciphers (MIT) for sealing messages between phones · Inter-style system fonts.</span>
      </div>
      <a className="link" href="https://github.com/d-plenty/plenty-to-do" target="_blank" rel="noreferrer">
        Source code on GitHub <Icon name="right" size={14} />
      </a>
    </Shell>
  );
}

function AdvancedPage() {
  const [sure, setSure] = useState(false);
  return (
    <Shell title="Advanced" icon="alert">
      <div className="card">
        <NavRow icon="trash" label="Erase everything" value="Every list, to-do and setting on this phone" danger onClick={() => setSure(true)} />
      </div>
      {sure && (
        <Confirm
          title="Erase everything?"
          text="Every list, to-do and setting on this phone goes, and Home Assistant is unlinked. Your lists in Home Assistant and on other phones stay. This can't be undone."
          yes="Erase everything"
          danger
          onYes={() => {
            void Native.haForget().catch(() => undefined);
            load(emptyData(), true);
          }}
          onClose={() => setSure(false)}
        />
      )}
    </Shell>
  );
}
