import { useEffect, useMemo, useRef, useState } from 'react';
import { backupNow, exportShare, placeName, readBackup, type Choice, type Incoming, type Place } from '../lib/backup';
import { timeWords } from '../lib/dates';
import { useHaStatus } from '../lib/ha';
import { Native } from '../lib/native';
import { POLICY_DATE, PRIVACY, TERMS } from '../lib/policy';
import { askForNotifications, exactAllowed, notificationsAllowed, openExactSetting } from '../lib/reminders';
import { archivedLists, emptyData, liveLists, load, LOOK_COLOURS, setSettings, update, useData } from '../lib/store';
import { ACCENTS, BARS, isHex } from '../lib/theme';
import type { Data, Look } from '../lib/types';
import { Banner, Confirm, Field, Icon, Info, Logo, NavRow, Sheet, showToast, SwitchRow, useBack } from './components';
import { DevicesScreen } from './Devices';
import { HaConnect, HaSettings } from './HomeAssistant';
import { ImportSheet } from './ImportSheet';
import { ago } from './ListView';
import { openArchive, openSettings, pop, replaceTop, type SettingsPage } from './nav';

/** Everything Settings can find: what it's called, other words people might search for, and where it is. */
const INDEX: { label: string; words: string; page: SettingsPage; icon: string }[] = [
  { label: 'Your name', words: 'name greeting nickname me', page: 'you', icon: 'user' },
  { label: 'Look and colours', words: 'look layout sticky notes planner colour color theme bar accent note icon app icon', page: 'look', icon: 'palette' },
  { label: 'Dark mode', words: 'dark light night black true black system theme', page: 'look', icon: 'palette' },
  { label: 'App icon', words: 'icon launcher home screen', page: 'look', icon: 'palette' },
  { label: 'Lists and to-dos', words: 'lists to-dos todos new top bottom ticked done order sort grid list view notes pinned archive arrange', page: 'lists', icon: 'list' },
  { label: 'Archive', words: 'archive archived hidden lists unarchive', page: 'lists', icon: 'archive' },
  { label: 'Notifications and reminders', words: 'notifications reminders alarms remind time 9 am day reminder', page: 'notifications', icon: 'bell' },
  { label: 'Home Assistant', words: 'home assistant ha sync token address away lists shopping list', page: 'ha', icon: 'home' },
  { label: 'Share with a device', words: 'share wifi wi-fi phone tablet qr code pair sync device', page: 'devices', icon: 'wifi' },
  { label: 'Backups', words: 'backup backups restore documents folder cloud google drive onedrive dropbox nextcloud webdav', page: 'data', icon: 'box' },
  { label: 'Import and export', words: 'import export file move new phone restore', page: 'data', icon: 'box' },
  { label: 'Accessibility', words: 'accessibility text size bigger larger bold contrast spacing dyslexia underline links buttons motion animation messages talkback', page: 'accessibility', icon: 'text' },
  { label: 'Privacy and agreement', words: 'privacy policy agreement terms licence license data', page: 'privacy', icon: 'shield' },
  { label: 'Help', words: 'help how questions problem', page: 'help', icon: 'help' },
  { label: 'About', words: 'about version credits licence source github', page: 'about', icon: 'info' },
  { label: 'Erase everything', words: 'erase reset delete everything start again advanced', page: 'advanced', icon: 'alert' },
];

export function SettingsScreen() {
  const d = useData();
  const ha = useHaStatus();
  const [q, setQ] = useState('');
  const words = q.trim().toLowerCase();
  const found = useMemo(() => (words ? INDEX.filter((x) => `${x.label} ${x.words}`.toLowerCase().includes(words)) : []), [words]);
  const go = (p: SettingsPage) => openSettings(p === 'ha' && !d.ha.enabled ? 'ha-link' : p);
  return (
    <div className="page">
      <Banner
        title="Settings"
        actions={
          <label className="search-bar" style={{ width: 'min(13rem, 52vw)' }}>
            <Icon name="search" size={18} />
            <span className="sr">Search settings</span>
            <input type="search" enterKeyHint="search" placeholder="Search" value={q} onChange={(e) => setQ(e.target.value)} />
          </label>
        }
      />
      <main className="scroll">
        <div className="body">
          {words ? (
            found.length ? (
              <div className="card">
                {found.map((x) => (
                  <NavRow key={x.label} icon={x.icon} label={x.label} onClick={() => go(x.page)} />
                ))}
              </div>
            ) : (
              <div className="empty">No setting matches “{q.trim()}”.</div>
            )
          ) : (
            <>
              <div className="card">
                <NavRow icon="user" label="Your name" value={d.settings.name || 'Not set'} onClick={() => go('you')} />
                <NavRow icon="palette" label="Look and colours" value={d.settings.look === 'planner' ? 'Planner' : 'Sticky notes'} onClick={() => go('look')} />
                <NavRow icon="list" label="Lists and to-dos" onClick={() => go('lists')} />
                <NavRow icon="bell" label="Notifications and reminders" onClick={() => go('notifications')} />
                <NavRow icon="text" label="Accessibility" onClick={() => go('accessibility')} />
              </div>
              <h2 className="h2">Sync</h2>
              <div className="card">
                <NavRow icon="home" label="Home Assistant" value={d.ha.enabled ? (ha.error ? 'Not syncing' : ha.okAt ? `Synced ${ago(ha.okAt)}` : 'Linked') : 'Not linked'} onClick={() => go('ha')} />
                <NavRow icon="wifi" label="Share with a device" value={d.peers.length ? `${d.peers.length} paired` : 'Phone to phone on Wi-Fi'} onClick={() => go('devices')} />
              </div>
              <h2 className="h2">Your data</h2>
              <div className="card">
                <NavRow
                  icon="box"
                  label="Backups, import and export"
                  value={d.backupErrors && Object.keys(d.backupErrors).length ? 'A backup didn’t work. Tap to see.' : d.lastBackupAt ? `Last backup ${ago(d.lastBackupAt)}` : 'No backup yet'}
                  onClick={() => go('data')}
                />
              </div>
              <h2 className="h2">More</h2>
              <div className="card">
                <NavRow icon="shield" label="Privacy and agreement" onClick={() => go('privacy')} />
                <NavRow icon="help" label="Help" onClick={() => go('help')} />
                <NavRow icon="info" label="About" value={`Version ${__APP_VERSION__}`} onClick={() => go('about')} />
                <NavRow icon="alert" label="Advanced" onClick={() => go('advanced')} />
              </div>
            </>
          )}
        </div>
      </main>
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
    case 'lists':
      return <ListsPage />;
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

function Shell({ title, back = pop, children }: { title: string; back?: () => void; children: React.ReactNode }) {
  return (
    <div className="page">
      <Banner title={title} back={back} />
      <main className="scroll">
        <div className="body">{children}</div>
      </main>
    </div>
  );
}

function ListsPage() {
  const d = useData();
  const s = d.settings;
  const archived = archivedLists(d).length;
  return (
    <Shell title="Lists and to-dos">
      <h2 className="h2">New to-dos go</h2>
      <div className="choices" role="group" aria-label="New to-dos go">
        <button className="choice" aria-pressed={s.newItemsAt === 'top'} onClick={() => setSettings({ newItemsAt: 'top' })}>
          At the top
        </button>
        <button className="choice" aria-pressed={s.newItemsAt === 'bottom'} onClick={() => setSettings({ newItemsAt: 'bottom' })}>
          At the bottom
        </button>
      </div>
      <span className="tiny muted">For lists in your own order and shopping lists. Lists by due date put them by their date.</span>
      <div className="card">
        <SwitchRow
          label="Move ticked to-dos to the bottom"
          sub={s.tickedToBottom ? 'They fold away under “done”.' : 'In lists in your own order, they stay where they are, crossed out.'}
          checked={s.tickedToBottom}
          onChange={(v) => setSettings({ tickedToBottom: v })}
        />
      </div>
      <h2 className="h2">Notes on Lists and Shopping</h2>
      <div className="choices" role="group" aria-label="Notes view">
        <button className="choice" aria-pressed={s.listView === 'grid'} onClick={() => setSettings({ listView: 'grid' })}>
          <Icon name="grid" size={15} /> Grid
        </button>
        <button className="choice" aria-pressed={s.listView === 'list'} onClick={() => setSettings({ listView: 'list' })}>
          <Icon name="rows" size={15} /> List
        </button>
      </div>
      <span className="tiny muted">Sort them with the button beside search. Hold a note to move it, or to pick several to pin, colour or archive.</span>
      <div className="card">
        <NavRow icon="archive" label="Archive" value={archived ? `${archived} archived` : 'Nothing archived'} onClick={openArchive} />
      </div>
    </Shell>
  );
}

function YouPage() {
  const d = useData();
  const [name, setName] = useState(d.settings.name);
  const [leave, setLeave] = useState(false);
  const changed = name.trim() !== d.settings.name;
  const save = () => {
    setSettings({ name: name.trim() });
    showToast('Saved');
    pop();
  };
  const back = () => (changed ? setLeave(true) : pop());
  useBack(back);
  return (
    <Shell title="Your name" back={back}>
      <Field label="What should we call you?">
        <input className="input" value={name} placeholder="Your name or a nickname" onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && save()} />
      </Field>
      <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.25rem' }}>
        Where it's used
        <Info title="Your name">
          <span>The greeting on the Lists screen, and the name other phones see when you share lists with them (“Sam's phone”).</span>
          <span>It stays on your phones. It's never sent anywhere else.</span>
        </Info>
      </span>
      <button className="btn" disabled={!changed} onClick={save}>
        Save
      </button>
      {leave && <Confirm title="Save your name?" yes="Save" no="Leave without saving" onYes={save} onNo={pop} onClose={() => setLeave(false)} />}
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
  const icon = (patch: Partial<Data['settings']>) => {
    setSettings(patch);
    if (s.iconFollows) showToast('Your app icon changes to match when you leave the app.');
  };
  return (
    <Shell title="Look and colours">
      <h2 className="h2">Layout</h2>
      <LookChoice value={s.look} onPick={(l) => pickLook(d, l)} />
      <h2 className="h2">Colours</h2>
      <ColourPicker label="Note colour (buttons, ticks and the app icon's note)" value={s.accentColour} presets={ACCENTS} onPick={(hex) => icon({ accentColour: hex })} />
      <ColourPicker label="Top bar and menu colour" value={s.barColour} presets={BARS} onPick={(hex) => icon({ barColour: hex })} />
      <span className="small muted">Your own colours are made a little darker or lighter where they need it, so words and ticks stay easy to read.</span>
      <div className="card">
        <div className="row">
          <Logo size={56} note={s.accentColour} bar={s.barColour} />
          <span className="grow">
            <span className="label">App icon follows the colours</span>
            <span className="small muted">The closest of the app's icons. It changes when you leave the app.</span>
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
      <button className="btn white" onClick={() => icon({ barColour: LOOK_COLOURS[s.look].bar, accentColour: LOOK_COLOURS[s.look].accent })}>
        Back to the {s.look === 'planner' ? 'Planner' : 'Sticky notes'} colours
      </button>
    </Shell>
  );
}

function AccessibilityPage() {
  const d = useData();
  const s = d.settings;
  return <Shell title="Accessibility"><AccessibilityOptions s={s} /></Shell>;
}

/** The same choices on the first screen's Accessibility button and in Settings. */
export function AccessibilityOptions({ s }: { s: Data['settings'] }) {
  return (
    <>
      <h2 className="h2">Text size</h2>
      <div className="choices" role="group" aria-label="Text size">
        {(
          [
            ['normal', 'Normal'],
            ['large', 'Large'],
            ['larger', 'Larger'],
            ['largest', 'Largest'],
          ] as const
        ).map(([v, label]) => (
          <button key={v} className="choice" aria-pressed={s.textSize === v} onClick={() => setSettings({ textSize: v })}>
            {label}
          </button>
        ))}
      </div>
      <span className="small muted">On top of your phone's own font size. Nothing gets cut off.</span>
      <div className="card">
        <SwitchRow label="Bold text" checked={s.boldText} onChange={(v) => setSettings({ boldText: v })} />
        <SwitchRow label="High contrast" sub="Darker words and stronger borders." checked={s.highContrast} onChange={(v) => setSettings({ highContrast: v })} />
        <SwitchRow label="Easier reading spacing" sub="More space between letters, words and lines. Can help with dyslexia." checked={s.easierReading} onChange={(v) => setSettings({ easierReading: v })} />
        <SwitchRow label="Underline links" checked={s.underlineLinks} onChange={(v) => setSettings({ underlineLinks: v })} />
        <SwitchRow label="Bigger buttons" sub="Every button and tick box finger-sized or bigger." checked={s.biggerButtons} onChange={(v) => setSettings({ biggerButtons: v })} />
        <SwitchRow label="Less motion" sub="No tilted notes, sliding or popping. Also follows your phone's “remove animations”." checked={s.reduceMotion} onChange={(v) => setSettings({ reduceMotion: v })} />
        <SwitchRow label="Messages stay longer" sub="Messages and their Undo stay three times as long." checked={s.longerMessages} onChange={(v) => setSettings({ longerMessages: v })} />
      </div>
      <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.25rem' }}>
        Made to WCAG 2.2 level AA
        <Info title="Accessibility standards">
          <span>Plenty To Do is built to the Web Content Accessibility Guidelines (WCAG) 2.2 at level AA, the standard the Australian Government's Digital Service Standard and the Australian Human Rights Commission's advice under the Disability Discrimination Act point to.</span>
          <span>Words have enough contrast in light and dark mode and with your own colours, everything works with TalkBack, buttons are big enough to tap, and colour is never the only way something is shown.</span>
          <span>The screens are checked with an automatic audit (axe) for each release. If something is hard to use, please say so on GitHub.</span>
        </Info>
      </span>
    </>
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
    <Shell title="Notifications">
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

function ExportSheet({ onClose }: { onClose: () => void }) {
  const d = useData();
  const lists = liveLists(d);
  const [c, setC] = useState<Choice>({ lists: lists.map((l) => l.id), settings: true, haAddress: d.ha.enabled });
  const tick = (id: string, on: boolean) => setC({ ...c, lists: on ? [...c.lists, id] : c.lists.filter((x) => x !== id) });
  return (
    <Sheet title="Export" onClose={onClose}>
      <p className="p muted small">Tick what goes in the file. Then save it or send it with Android's share menu.</p>
      <h2 className="h2">Lists</h2>
      <div className="card">
        {lists.map((l) => (
          <label key={l.id} className="row">
            <input type="checkbox" className="check" checked={c.lists.includes(l.id)} onChange={(e) => tick(l.id, e.target.checked)} />
            <span className="grow">
              <span className="label">{l.name}</span>
              <span className="tiny muted">{l.source === 'ha' ? 'Home Assistant' : l.kind === 'shopping' ? 'Shopping list' : 'This phone'}</span>
            </span>
          </label>
        ))}
        {!lists.length && <div className="row muted">No lists yet.</div>}
      </div>
      <h2 className="h2">Also</h2>
      <div className="card">
        <label className="row">
          <input type="checkbox" className="check" checked={c.settings} onChange={(e) => setC({ ...c, settings: e.target.checked })} />
          <span className="grow">
            <span className="label">Settings</span>
            <span className="tiny muted">Look, colours, accessibility, reminders, your name</span>
          </span>
        </label>
        <label className="row">
          <input type="checkbox" className="check" checked={c.haAddress} onChange={(e) => setC({ ...c, haAddress: e.target.checked })} />
          <span className="grow">
            <span className="label">Home Assistant's address</span>
            <span className="tiny muted">Never the token: you paste that again on the new phone</span>
          </span>
        </label>
      </div>
      <button
        className="btn"
        disabled={!c.lists.length && !c.settings}
        onClick={() => {
          void exportShare(c).catch(() => undefined);
          onClose();
        }}
      >
        <Icon name="upload" size={18} /> Export
      </button>
    </Sheet>
  );
}

function NextcloudSheet({ onClose }: { onClose: () => void }) {
  const [kind, setKind] = useState<'nextcloud' | 'webdav'>('nextcloud');
  const [url, setUrl] = useState('');
  const [user, setUser] = useState('');
  const [pass, setPass] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const done = (who: string, label: string) => {
    update((x) => ({ ...x, settings: { ...x.settings, dav: { url: label, user: who } } }), 'settings');
    showToast('Backups will go there too. Backing up now…');
    void backupNow(['dav']);
    onClose();
  };
  const signIn = async () => {
    setError(undefined);
    setBusy(true);
    try {
      if (kind === 'nextcloud') {
        const r = await Native.nextcloudSignin({ server: url.trim() });
        done(r.user, r.server);
      } else {
        const r = await Native.davSetup({ url: url.trim(), user: user.trim(), pass });
        done(user.trim(), r.folder);
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <Sheet
      title="Nextcloud or WebDAV"
      onClose={() => {
        if (busy) void Native.nextcloudCancel();
        onClose();
      }}
    >
      <div className="choices" role="group" aria-label="Kind of server">
        <button className="choice" aria-pressed={kind === 'nextcloud'} onClick={() => setKind('nextcloud')}>
          Nextcloud
        </button>
        <button className="choice" aria-pressed={kind === 'webdav'} onClick={() => setKind('webdav')}>
          Other WebDAV
        </button>
      </div>
      <Field label={kind === 'nextcloud' ? "Your Nextcloud's address" : "The folder's WebDAV address"}>
        <input className="input" inputMode="url" autoCapitalize="none" autoCorrect="off" placeholder={kind === 'nextcloud' ? 'https://cloud.example.com' : 'https://dav.example.com/files'} value={url} onChange={(e) => setUrl(e.target.value)} />
      </Field>
      {kind === 'webdav' && (
        <>
          <Field label="User name">
            <input className="input" autoCapitalize="none" autoCorrect="off" value={user} onChange={(e) => setUser(e.target.value)} />
          </Field>
          <Field label="Password">
            <input className="input" type="password" value={pass} onChange={(e) => setPass(e.target.value)} />
          </Field>
        </>
      )}
      <p className="p small muted">
        {kind === 'nextcloud'
          ? 'Your browser opens Nextcloud’s sign-in. Approve Plenty To Do there and come back: the app gets a password of its own, never yours.'
          : 'A “Plenty To Do” folder is made there. The password is sealed on this phone and only sent to this server.'}
      </p>
      {error && (
        <div className="warn-box" role="alert">
          <Icon name="alert" size={18} color="var(--due)" />
          <span>{error}</span>
        </div>
      )}
      <button className="btn" disabled={busy || !url.trim() || (kind === 'webdav' && (!user.trim() || !pass))} onClick={() => void signIn()}>
        {busy ? (kind === 'nextcloud' ? 'Waiting for you to approve it in the browser…' : 'Checking…') : kind === 'nextcloud' ? 'Sign in with Nextcloud' : 'Connect'}
      </button>
    </Sheet>
  );
}

function DataPage() {
  const d = useData();
  const s = d.settings;
  const file = useRef<HTMLInputElement>(null);
  const [incoming, setIncoming] = useState<Incoming>();
  const [error, setError] = useState<string>();
  const [exporting, setExporting] = useState(false);
  const [dav, setDav] = useState(false);
  const [busy, setBusy] = useState(false);
  const errs = d.backupErrors ?? {};
  const now = async () => {
    setBusy(true);
    const r = await backupNow();
    setBusy(false);
    if (r.ok.length && !r.failed.length) showToast(`Backed up to ${r.ok.map((p) => placeName(p)).join(' and ')}`);
    else if (!r.ok.length && !r.failed.length) showToast('Nowhere to back up to yet. Turn on Documents or add a folder below.');
    else if (r.failed.length) showToast(`Couldn't back up to ${r.failed.map((p) => placeName(p)).join(' and ')}. See below.`);
  };
  const pick = async () => {
    try {
      const f = await Native.pickFolder();
      update((x) => ({ ...x, settings: { ...x.settings, backupFolder: f } }), 'settings');
      showToast(`Backups will go to ${f.name} too. Backing up now…`);
      void backupNow(['folder']);
    } catch (e) {
      if (!(e instanceof Error && /No folder/.test(e.message))) showToast(e instanceof Error ? e.message : String(e));
    }
  };
  const problem = (p: Place) =>
    errs[p] ? (
      <span className="tiny due" role="status">
        {errs[p]}
      </span>
    ) : null;
  return (
    <Shell title="Backups and data">
      <span className="small muted">{d.lastBackupAt ? `Last backup ${ago(d.lastBackupAt)}.` : 'No backup yet.'} Backups happen once a day when your lists change.</span>
      <h2 className="h2">Where backups go</h2>
      <div className="card">
        <SwitchRow
          label={`Documents/Plenty To Do`}
          sub="On this phone. Stays if the app is uninstalled."
          checked={s.autoBackup}
          onChange={(v) => {
            setSettings({ autoBackup: v });
            if (v) void backupNow(['documents']);
          }}
        />
        {problem('documents')}
        {s.backupFolder ? (
          <div className="row">
            <span className="row-icon">
              <Icon name="file" size={19} />
            </span>
            <span className="grow">
              <span className="label">{s.backupFolder.name}</span>
              <span className="small muted">A folder you picked</span>
              {problem('folder')}
            </span>
            <button className="btn small white" onClick={() => void pick()}>
              Change
            </button>
            <button
              className="ibtn plain"
              aria-label={`Stop backing up to ${s.backupFolder.name}`}
              onClick={() => update((x) => ({ ...x, settings: { ...x.settings, backupFolder: undefined }, backupErrors: { ...x.backupErrors, folder: undefined } }), 'settings')}
            >
              <Icon name="x" size={18} />
            </button>
          </div>
        ) : (
          <NavRow icon="file" label="Back up to a cloud folder" value="Google Drive, OneDrive, Dropbox, Nextcloud or any folder" onClick={() => void pick()} />
        )}
        {s.dav ? (
          <div className="row">
            <span className="row-icon">
              <Icon name="upload" size={19} />
            </span>
            <span className="grow">
              <span className="label">Nextcloud / WebDAV</span>
              <span className="small muted">
                {s.dav.user} · {s.dav.url.replace(/^https?:\/\//, '').split('/')[0]}
              </span>
              {problem('dav')}
            </span>
            <button
              className="btn small white"
              onClick={() => {
                void Native.davForget();
                update((x) => ({ ...x, settings: { ...x.settings, dav: undefined }, backupErrors: { ...x.backupErrors, dav: undefined } }), 'settings');
              }}
            >
              Remove
            </button>
          </div>
        ) : (
          <NavRow icon="upload" label="Back up to Nextcloud or WebDAV" value="Signed in from the app" onClick={() => setDav(true)} />
        )}
      </div>
      <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.25rem' }}>
        Which should I use?
        <Info title="Where backups go">
          <span>Documents/Plenty To Do is on this phone. It's set up for you and survives the app being uninstalled, but not losing the phone.</span>
          <span>A cloud folder keeps a copy off the phone. Android's folder picker shows Google Drive, OneDrive, Dropbox, Nextcloud and others when their apps are installed.</span>
          <span>Nextcloud or WebDAV works without their app: sign in once here.</span>
          <span>Use more than one if you like. Each keeps the newest {s.backupsKept}.</span>
        </Info>
      </span>
      <div className="card">
        <label className="row">
          <span className="grow">
            <span className="label">Backups to keep</span>
            <span className="small muted">In each place</span>
          </span>
          <select className="input" style={{ width: '5.5rem' }} value={s.backupsKept} aria-label="Backups to keep" onChange={(e) => setSettings({ backupsKept: Number(e.target.value) })}>
            {[3, 5, 10, 30].map((n) => (
              <option key={n} value={n}>
                {n}
              </option>
            ))}
          </select>
        </label>
      </div>
      <button className="btn" disabled={busy} onClick={() => void now()}>
        <Icon name="download" size={18} /> {busy ? 'Backing up…' : 'Back up now'}
      </button>
      <h2 className="h2">Move your lists</h2>
      <div className="btn-col">
        <button className="btn white" onClick={() => setExporting(true)}>
          <Icon name="upload" size={18} /> Export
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
      {error && (
        <div className="warn-box" role="alert">
          {error}
        </div>
      )}
      <div className="info-box">
        <Icon name="info" size={18} />
        <span>Backups and exports never hold the Home Assistant token, the Nextcloud password or paired phones' keys. You link those again on a new phone.</span>
      </div>
      {incoming && <ImportSheet incoming={incoming} onClose={() => setIncoming(undefined)} />}
      {exporting && <ExportSheet onClose={() => setExporting(false)} />}
      {dav && <NextcloudSheet onClose={() => setDav(false)} />}
    </Shell>
  );
}

export function PolicyText() {
  const part = (title: string, secs: typeof PRIVACY) => (
    <section className="policy" style={{ display: 'flex', flexDirection: 'column', gap: '0.625rem' }}>
      <h2 className="title">{title}</h2>
      {secs.map((s) => (
        <div key={s.title} className="card pad">
          <h3 style={{ margin: 0, fontSize: '1rem' }}>{s.title}</h3>
          {s.lines.map((l, i) => (
            <p key={i} className="p small">
              {l}
            </p>
          ))}
        </div>
      ))}
    </section>
  );
  return (
    <>
      <span className="small muted">Last updated {POLICY_DATE}</span>
      {part('Privacy policy', PRIVACY)}
      {part('Agreement', TERMS)}
      <a className="link" href="https://github.com/d-plenty/plenty-to-do/blob/main/PRIVACY.md" target="_blank" rel="noreferrer">
        The same on GitHub <Icon name="right" size={14} />
      </a>
    </>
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
        <span className="small muted">Only to your own Home Assistant, phones you pair with, and backup places you set up.</span>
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
    <Shell title="Privacy and agreement">
      <PolicyText />
    </Shell>
  );
}

function AboutPage() {
  return (
    <Shell title="About">
      <div className="card pad" style={{ alignItems: 'center', textAlign: 'center' }}>
        <Logo size={88} />
        <span className="title">Plenty To Do</span>
        <span className="small">Version {__APP_VERSION__}</span>
        <span className="small muted">Free, open-source to-do lists. Local first, works offline, syncs with Home Assistant.</span>
        <span className="tiny muted">By D Plenty · GPL-3.0</span>
      </div>
      <h2 className="h2">Credits</h2>
      <div className="card pad small" style={{ lineHeight: 1.5 }}>
        <span>Capacitor (MIT) · React (MIT) · zxing-cpp and zxing-wasm (Apache-2.0, MIT) for scanning codes · qrcode-generator (MIT) · noble-ciphers (MIT) for sealing messages between phones. The Wi-Fi bridge, backups and Nextcloud sign-in come from Restock, by the same author.</span>
      </div>
      <a className="link" href="https://github.com/d-plenty/plenty-to-do" target="_blank" rel="noreferrer">
        Source code on GitHub <Icon name="right" size={14} />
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
    <Shell title="Help">
      {q('Add several at once', 'On a shopping list, type them with commas: milk, bread, eggs.')}
      {q('Repeating to-dos', 'Tick one off and it comes back on its next day. Undo puts it back.')}
      {q('Home Assistant lists', "Lists come from Home Assistant's to-do lists (the Local To-do integration, or Shopping List). Make new lists there and they show up here.")}
      {q("Home Assistant isn't syncing", 'Check the address works in the phone’s browser, and that the token is still in Home Assistant (your name → Security). Away from home, add an away address.')}
      {q('Backups', 'Settings → Backups. Documents/Plenty To Do is on from the start. Add a cloud folder (Google Drive, OneDrive, Dropbox, Nextcloud) or sign in to Nextcloud to keep a copy off the phone.')}
      {q('Moving to a new phone', 'Install the app, tap Restore from a backup on the first screen and pick your newest backup. Then link Home Assistant again.')}
      {q('Sharing with another phone', 'Both phones need the app open and the same Wi-Fi to keep in step. Changes wait until they next see each other.')}
      <a className="link" href="https://github.com/d-plenty/plenty-to-do/issues" target="_blank" rel="noreferrer">
        Report a problem or ask for something on GitHub <Icon name="right" size={14} />
      </a>
    </Shell>
  );
}

function AdvancedPage() {
  const [sure, setSure] = useState(false);
  return (
    <Shell title="Advanced">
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
