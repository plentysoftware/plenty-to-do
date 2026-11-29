import { useEffect, useState } from 'react';
import type { HaEntity } from '../lib/haSync';
import { knownEntities, linkHa, syncNow, testConnection, tidyAddress, unlinkHa, useHaStatus } from '../lib/ha';
import { Native } from '../lib/native';
import { askForNotifications } from '../lib/reminders';
import { setHa, setSettings, useData } from '../lib/store';
import { Banner, Field, Icon, Info, Sheet, showToast, SwitchRow } from './components';
import { ago } from './ListView';

const HOW_TO = (
  <>
    <span>In Home Assistant, tap your name (bottom left), then Security. At the bottom, under Long-lived access tokens, tap Create token, call it “Plenty To Do”, and copy it.</span>
    <span>Paste it here. It's kept sealed in Android's key store on this phone, never in backups, and only ever sent to the Home Assistant addresses you typed.</span>
  </>
);

/** Link Home Assistant: addresses and token, then which lists. */
export function HaConnect({ onDone, onBack, inSetup }: { onDone: () => void; onBack: () => void; inSetup?: boolean }) {
  const d = useData();
  const [home, setHome] = useState(d.ha.home);
  const [away, setAway] = useState(d.ha.away);
  const [token, setToken] = useState('');
  const [show, setShow] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const [hasToken, setHasToken] = useState(false);
  const [found, setFound] = useState<{ version: string; entities: HaEntity[] }>();
  const [syncAll, setSyncAll] = useState(d.ha.syncAll);
  const [picked, setPicked] = useState<string[]>(d.ha.picked);
  const [notify, setNotify] = useState(d.settings.notifyChanges || d.settings.notifyNewLists);
  useEffect(() => {
    void Native.haHasToken().then((r) => setHasToken(r.has)).catch(() => undefined);
  }, []);

  const connect = async () => {
    setError(undefined);
    const h = tidyAddress(home);
    const a = away.trim() ? tidyAddress(away) : '';
    if (!h) return setError('Type Home Assistant’s address at home, like http://192.168.1.20:8123 or homeassistant.local:8123.');
    if (a === undefined) return setError('The away address doesn’t look like a web address.');
    const t = token.trim().replace(/^Bearer\s+/i, '');
    if (!t && !hasToken) return setError('Paste a long-lived access token from Home Assistant.');
    setBusy(true);
    try {
      if (t) await Native.haSetup({ home: h, away: a, token: t });
      else await Native.haSetup({ home: h, away: a });
      const r = await testConnection(h, a, t || undefined);
      setHome(h);
      setAway(a);
      setFound(r);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  const finish = async () => {
    setBusy(true);
    if (notify) await askForNotifications();
    setSettings({ notifyChanges: notify, notifyNewLists: notify });
    await linkHa(home, away, undefined, syncAll, syncAll ? [] : picked);
    setBusy(false);
    showToast('Home Assistant linked');
    onDone();
  };

  if (found) {
    return (
      <div className="page">
        <Banner title="Pick your lists" back={() => setFound(undefined)} />
        <main className="scroll">
          <div className="body">
            <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.375rem' }}>
              <Icon name="check" size={15} color="var(--strong)" /> Connected to Home Assistant {found.version}
            </span>
            <div className="card">
              <SwitchRow label="Sync all lists" sub="New lists you make in Home Assistant show up here by themselves." checked={syncAll} onChange={setSyncAll} />
            </div>
            <section style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
              <h2 className="h2">Found {found.entities.length} {found.entities.length === 1 ? 'list' : 'lists'}</h2>
              {found.entities.length ? (
                <div className="card">
                  {found.entities.map((e) => (
                    <label key={e.entityId} className="row" style={{ opacity: syncAll ? 0.6 : 1 }}>
                      <input
                        type="checkbox"
                        className="check"
                        disabled={syncAll}
                        checked={syncAll || picked.includes(e.entityId)}
                        onChange={(ev) => setPicked(ev.target.checked ? [...picked, e.entityId] : picked.filter((x) => x !== e.entityId))}
                      />
                      <span className="grow">
                        <span className="label">{e.name}</span>
                        <span className="tiny muted">{e.entityId}</span>
                      </span>
                    </label>
                  ))}
                </div>
              ) : (
                <div className="info-box">No to-do lists in Home Assistant yet. Add the Local To-do integration there to make some; they'll show up here.</div>
              )}
              {syncAll && found.entities.length > 0 && <span className="tiny muted">Turn off Sync all lists to pick just some.</span>}
            </section>
            <div className="card">
              <SwitchRow label="Tell me when someone changes a list" sub="Or when a new list turns up. You can pick in Settings later." checked={notify} onChange={setNotify} />
            </div>
            <button className="btn" disabled={busy || (!syncAll && !picked.length)} onClick={() => void finish()}>
              {busy ? 'Bringing your lists in…' : 'Done'}
            </button>
          </div>
        </main>
      </div>
    );
  }

  return (
    <div className="page">
      <Banner title="Home Assistant" back={onBack} />
      <main className="scroll">
        <div className="body">
          <p className="p">Link your Home Assistant and its to-do lists show up here. Add something on either side and it turns up on the other.</p>
          <Field label="Home address">
            <input className="input" inputMode="url" autoCapitalize="none" autoCorrect="off" placeholder="http://homeassistant.local:8123" value={home} onChange={(e) => setHome(e.target.value)} />
          </Field>
          <Field label="Away address (optional)">
            <input className="input" inputMode="url" autoCapitalize="none" autoCorrect="off" placeholder="https://your-away-address" value={away} onChange={(e) => setAway(e.target.value)} />
          </Field>
          <span className="small muted" style={{ display: 'flex', gap: '0.5rem', alignItems: 'center' }}>
            <Icon name="info" size={16} /> It tries home first, then away. No location needed.
          </span>
          <div className="field">
            <span className="small muted t-strong" style={{ display: 'flex', alignItems: 'center', gap: '0.25rem' }}>
              Long-lived access token <Info title="Getting a token">{HOW_TO}</Info>
            </span>
            <div style={{ position: 'relative' }}>
              <input
                className="input"
                type={show ? 'text' : 'password'}
                autoCapitalize="none"
                autoCorrect="off"
                placeholder={hasToken ? 'Saved (paste a new one to change it)' : 'Paste it here'}
                value={token}
                onChange={(e) => setToken(e.target.value)}
                style={{ paddingRight: '3rem' }}
              />
              <button aria-label={show ? 'Hide token' : 'Show token'} onClick={() => setShow(!show)} style={{ position: 'absolute', right: '0.5rem', top: '50%', transform: 'translateY(-50%)', border: 'none', background: 'none', color: 'var(--muted)', padding: '0.5rem' }}>
                <Icon name="eye" size={19} />
              </button>
            </div>
          </div>
          {error && (
            <div className="warn-box">
              <Icon name="alert" size={18} color="var(--due)" />
              <span>{error}</span>
            </div>
          )}
          <div className="btn-col">
            <button className="btn" disabled={busy} onClick={() => void connect()}>
              <Icon name="home" size={19} /> {busy ? 'Checking…' : 'Connect'}
            </button>
            {inSetup && (
              <button className="btn white" onClick={onBack}>
                Not now
              </button>
            )}
          </div>
        </div>
      </main>
    </div>
  );
}

/** Settings → Home Assistant, once linked. */
export function HaSettings({ onBack, onChange }: { onBack: () => void; onChange: () => void }) {
  const d = useData();
  const s = useHaStatus();
  const [unlink, setUnlink] = useState(false);
  const [busy, setBusy] = useState(false);
  const entities: { entityId: string; name: string }[] = knownEntities().length
    ? knownEntities()
    : d.lists.filter((l) => l.source === 'ha' && !l.deleted && l.entityId).map((l) => ({ entityId: l.entityId!, name: l.name }));
  const now = async () => {
    setBusy(true);
    await syncNow(true);
    setBusy(false);
  };
  return (
    <div className="page">
      <Banner title="Home Assistant" back={onBack} />
      <main className="scroll">
        <div className="body">
          {!s.error && (
            <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.375rem' }}>
              <Icon name="home" size={15} /> {s.okAt ? `Synced ${ago(s.okAt)}${s.via === 'away' ? ', through the away address' : ''}` : 'Connecting…'}
            </span>
          )}
          {s.error && (
            <div className="warn-box">
              <Icon name="alert" size={18} color="var(--due)" />
              <span>{s.error}</span>
            </div>
          )}
          <button className="btn" disabled={busy} onClick={() => void now()}>
            <Icon name="sync" size={18} /> {busy ? 'Syncing…' : s.error ? 'Try again' : 'Sync now'}
          </button>
          <div className="card">
            <SwitchRow
              label="Sync all lists"
              sub="New lists in Home Assistant show up here by themselves."
              checked={d.ha.syncAll}
              onChange={(v) => setHa(v ? { syncAll: true, picked: [] } : { syncAll: false, picked: entities.map((e) => e.entityId) })}
            />
          </div>
          {entities.length > 0 && (
            <section style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
              <h2 className="h2">Lists</h2>
              <div className="card">
                {entities.map((e) => (
                  <label key={e.entityId} className="row" style={{ opacity: d.ha.syncAll ? 0.6 : 1 }}>
                    <input
                      type="checkbox"
                      className="check"
                      disabled={d.ha.syncAll}
                      checked={d.ha.syncAll || d.ha.picked.includes(e.entityId)}
                      onChange={(ev) => setHa({ picked: ev.target.checked ? [...d.ha.picked, e.entityId] : d.ha.picked.filter((x) => x !== e.entityId) })}
                    />
                    <span className="grow">
                      <span className="label">{e.name}</span>
                      <span className="tiny muted">{e.entityId}</span>
                    </span>
                  </label>
                ))}
              </div>
            </section>
          )}
          <div className="card">
            <NotifySwitches />
          </div>
          <div className="info-box">
            <Icon name="info" size={18} />
            <span>Due dates and notes go to Home Assistant (where the list can keep them). Reminders and repeats stay on this phone.</span>
          </div>
          <div className="btn-col">
            <button className="btn white" onClick={onChange}>
              <Icon name="pencil" size={18} /> Change address or token
            </button>
            <button className="btn danger" onClick={() => setUnlink(true)}>
              Unlink Home Assistant
            </button>
          </div>
        </div>
      </main>
      {unlink && (
        <Sheet title="Unlink Home Assistant?" onClose={() => setUnlink(false)}>
          <p className="p muted">Your lists stay in Home Assistant either way. What should happen to them on this phone?</p>
          <div className="btn-col">
            <button
              className="btn white"
              onClick={() => {
                void unlinkHa(true);
                setUnlink(false);
                onBack();
              }}
            >
              Keep them as this phone's own lists
            </button>
            <button
              className="btn danger"
              onClick={() => {
                void unlinkHa(false);
                setUnlink(false);
                onBack();
              }}
            >
              Take them off this phone
            </button>
          </div>
        </Sheet>
      )}
    </div>
  );
}

/** The two "someone else" notifications, here and in Settings → Notifications and reminders. */
export function NotifySwitches({ after }: { after?: (allowed: boolean) => void }) {
  const d = useData();
  const ask = () => void askForNotifications().then((ok) => after?.(ok));
  return (
    <>
      <SwitchRow
        label="When someone changes a list"
        sub="One notification for each list, updated quietly: new, ticked, changed or taken off. Checked about every 15 minutes while the app is closed."
        checked={d.settings.notifyChanges}
        onChange={(v) => {
          setSettings({ notifyChanges: v });
          if (v) ask();
        }}
      />
      <SwitchRow
        label="When a new list turns up"
        sub="A list someone makes in Home Assistant."
        checked={d.settings.notifyNewLists}
        onChange={(v) => {
          setSettings({ notifyNewLists: v });
          if (v) ask();
        }}
      />
    </>
  );
}
