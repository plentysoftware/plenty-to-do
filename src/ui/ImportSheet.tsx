import { useState } from 'react';
import { importBackup, type Incoming } from '../lib/backup';
import { dayWords, dayKey } from '../lib/dates';
import { useData } from '../lib/store';
import { Confirm, Sheet, showToast } from './components';

/**
 * Import or restore: tick what comes in. It always goes in alongside what's on this phone; the
 * "Clear this phone first" box (never ticked to start with) starts fresh instead, after asking.
 */
export function ImportSheet({ incoming, onClose, onDone }: { incoming: Incoming; onClose: () => void; onDone?: () => void }) {
  const d = useData();
  const lists = incoming.data.lists.filter((l) => !l.deleted);
  const haHere = new Set(d.ha.enabled ? d.lists.filter((l) => l.source === 'ha' && !l.deleted).map((l) => l.entityId) : []);
  const fromHa = (id: string) => {
    const l = lists.find((x) => x.id === id);
    return !!l && (l.source === 'ha' || !!l.viaPeer) && !!l.entityId && haHere.has(l.entityId);
  };
  const [picked, setPicked] = useState<string[]>(lists.filter((l) => !fromHa(l.id)).map((l) => l.id));
  const hasSettings = incoming.parts.settings;
  const [settings, setSettingsTick] = useState(hasSettings && !d.setupDone);
  const [ha, setHaTick] = useState(incoming.parts.haAddress && !!incoming.data.ha.home && !d.ha.enabled);
  const [fresh, setFresh] = useState(false);
  const [sure, setSure] = useState(false);
  const count = (id: string) => incoming.data.todos.filter((t) => t.listId === id && !t.deleted && !t.done).length;
  const here = d.lists.filter((l) => !l.deleted).length;

  const go = () => {
    const n = importBackup(incoming, { lists: picked, settings, haAddress: ha, fresh });
    showToast(fresh ? `Started fresh with ${n} to-dos` : `Added ${n} to-dos alongside yours`);
    onClose();
    onDone?.();
  };

  return (
    <Sheet title="Import" onClose={onClose}>
      <p className="p small muted">
        From {incoming.from ? `${incoming.from}'s ` : 'a '}backup{incoming.at ? ` made ${dayWords(dayKey(new Date(incoming.at)))}` : ''}. Tick what to bring in.
      </p>
      <h2 className="h2">Lists</h2>
      <div className="card">
        {lists.map((l) => (
          <label key={l.id} className="row" style={fromHa(l.id) ? { opacity: 0.7 } : undefined}>
            <input type="checkbox" className="check" checked={picked.includes(l.id)} onChange={(e) => setPicked(e.target.checked ? [...picked, l.id] : picked.filter((x) => x !== l.id))} />
            <span className="grow">
              <span className="label">{l.name}</span>
              <span className="tiny muted">
                {fromHa(l.id) ? 'Already comes from your Home Assistant' : `${count(l.id)} to do${l.source === 'ha' ? ' · comes in as this phone’s own list' : ''}`}
              </span>
            </span>
          </label>
        ))}
        {!lists.length && <div className="row muted">No lists in this file.</div>}
      </div>
      <h2 className="h2">Also</h2>
      <div className="card">
        <label className="row" style={!hasSettings ? { opacity: 0.6 } : undefined}>
          <input type="checkbox" className="check" disabled={!hasSettings} checked={settings} onChange={(e) => setSettingsTick(e.target.checked)} />
          <span className="grow">
            <span className="label">Settings</span>
            <span className="tiny muted">{hasSettings ? 'Look, colours, accessibility, reminders, name' : 'Not in this file'}</span>
          </span>
        </label>
        {incoming.parts.haAddress && !!incoming.data.ha.home && (
          <label className="row">
            <input type="checkbox" className="check" disabled={d.ha.enabled} checked={ha} onChange={(e) => setHaTick(e.target.checked)} />
            <span className="grow">
              <span className="label">Home Assistant's address</span>
              <span className="tiny muted">{d.ha.enabled ? 'This phone is already linked' : 'You paste the token again to link'}</span>
            </span>
          </label>
        )}
      </div>
      {here > 0 && (
        <div className="card">
          <label className="row">
            <input type="checkbox" className="check" checked={fresh} onChange={(e) => setFresh(e.target.checked)} />
            <span className="grow">
              <span className="label">Clear this phone first and start fresh</span>
              <span className="tiny muted">Takes off this phone's {here} lists before importing. Home Assistant's lists and paired phones' lists come back in from there.</span>
            </span>
          </label>
        </div>
      )}
      <button className="btn" disabled={!picked.length && !settings && !ha} onClick={() => (fresh ? setSure(true) : go())}>
        {fresh ? 'Clear and import' : 'Import alongside my lists'}
      </button>
      {sure && <Confirm title="Clear this phone first?" text={`This phone's ${here} lists and their to-dos come off before the import. This can't be undone.`} yes="Clear and import" danger onYes={go} onClose={() => setSure(false)} />}
    </Sheet>
  );
}
