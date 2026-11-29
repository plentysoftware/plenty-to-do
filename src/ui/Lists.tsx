import { useState } from 'react';
import { bucket, greeting } from '../lib/dates';
import { useHaStatus } from '../lib/ha';
import { addList, archivedLists, liveTodos, shoppingLists, todoLists, useData } from '../lib/store';
import type { Data } from '../lib/types';
import { Banner, Field, Icon, IconButton, Sheet, useBack } from './components';
import { NotesBoard, SortSheet } from './Notes';
import { ago } from './ListView';
import { goTab, openArchive, openListIn, openSettings, searchEverything } from './nav';

/** A quiet line at the bottom of Lists: when Home Assistant last synced (tap to see more). */
export function syncLine(d: Data, okAt?: number, error?: string): { icon: string; text: string } | undefined {
  if (d.ha.enabled) return { icon: error ? 'alert' : 'home', text: error ? 'Home Assistant isn’t syncing. Tap to see why.' : `Home Assistant · ${okAt ? `synced ${ago(okAt)}` : 'connecting…'}` };
  if (d.peers.length) return { icon: 'wifi', text: `Shared with ${d.peers.length === 1 ? d.peers[0].name : `${d.peers.length} phones`}` };
  return undefined;
}

function todayCounts(d: Data) {
  const open = liveTodos(d).filter((t) => !t.done && t.due);
  return { today: open.filter((t) => bucket(t.due) === 'today').length, overdue: open.filter((t) => bucket(t.due) === 'overdue').length };
}

export function ListsScreen() {
  const d = useData();
  const ha = useHaStatus();
  const [adding, setAdding] = useState(false);
  const [sorting, setSorting] = useState(false);
  const [arranging, setArranging] = useState(false);
  useBack(arranging ? () => setArranging(false) : undefined);
  const lists = todoLists(d);
  const shops = shoppingLists(d).length;
  const archived = archivedLists(d).length;
  const line = syncLine(d, ha.okAt, ha.error);
  const name = d.settings.name.trim();
  const c = todayCounts(d);

  return (
    <div className="page">
      <Banner
        title={arranging ? 'Arrange notes' : `${greeting()}${name ? `, ${name}` : ''}`}
        actions={
          arranging ? undefined : (
            <>
              <IconButton name="search" label="Search every list" onClick={searchEverything} />
              <IconButton name="sort" label="Sort and view" onClick={() => setSorting(true)} />
            </>
          )
        }
      />
      <main className="scroll">
        <div className="body">
          {!arranging && (
            <button className="card pad today-card" onClick={() => goTab('today')}>
              <Icon name="sun" size={24} color="var(--strong)" />
              <span className="grow col">
                <span className="t-strong">{c.today ? `${c.today} to do today` : 'Nothing due today'}</span>
                {c.overdue > 0 ? <span className="small due">{c.overdue} overdue</span> : <span className="small muted">See what's coming up</span>}
              </span>
              <Icon name="right" size={18} color="var(--muted)" />
            </button>
          )}

          {!lists.length && (
            <div className="empty">
              <Icon name="note" size={44} />
              <span>{shops ? 'Your shopping lists are in the Shopping tab. Make a list here for anything else.' : 'No lists yet. Make one for the house, the shopping, or anything else.'}</span>
              {archived > 0 && (
                <button className="link" onClick={openArchive}>
                  <Icon name="archive" size={16} /> See the archive ({archived})
                </button>
              )}
              {shops > 0 && (
                <button className="link" onClick={() => goTab('shopping')}>
                  <Icon name="cart" size={16} /> Go to Shopping
                </button>
              )}
              {!d.ha.enabled && (
                <button className="link" onClick={() => openSettings('ha-link')}>
                  <Icon name="home" size={16} /> Or bring in your Home Assistant lists
                </button>
              )}
            </div>
          )}

          {lists.length > 0 && <NotesBoard lists={lists} arranging={arranging} setArranging={setArranging} />}

          {!arranging && (
            <button className="add-dashed" onClick={() => setAdding(true)}>
              <Icon name="plus" size={18} /> New list
            </button>
          )}
          {line && !arranging && (
            <button className="sync-line" onClick={() => openSettings(d.ha.enabled ? 'ha' : 'devices')}>
              <Icon name={line.icon} size={15} color={ha.error && d.ha.enabled ? 'var(--due)' : undefined} />
              {line.text}
            </button>
          )}
        </div>
      </main>
      {adding && <NewList onClose={() => setAdding(false)} />}
      {sorting && <SortSheet onClose={() => setSorting(false)} onArrange={() => setArranging(true)} archived={archived} onArchive={openArchive} />}
    </div>
  );
}

export function NewList({ onClose, kind = 'todo' }: { onClose: () => void; kind?: 'todo' | 'shopping' }) {
  const [name, setName] = useState('');
  const [k, setK] = useState(kind);
  const [bad, setBad] = useState(false);
  const make = () => {
    if (!name.trim()) return setBad(true);
    const l = addList(name, k);
    onClose();
    // A shopping list lives in the Shopping tab, a to-do list in Lists: it opens where it lives.
    openListIn(k === 'shopping' ? 'shopping' : 'lists', l.id);
  };
  return (
    <Sheet title="New list" onClose={onClose}>
      <Field label="Name">
        <input className={bad ? 'input bad' : 'input'} autoFocus value={name} placeholder="Weekend jobs" onChange={(e) => (setName(e.target.value), setBad(false))} onKeyDown={(e) => e.key === 'Enter' && make()} />
      </Field>
      <div className="choices" role="group" aria-label="Kind of list">
        <button className="choice" aria-pressed={k === 'todo'} onClick={() => setK('todo')}>
          <Icon name="note" size={15} /> To-do list
        </button>
        <button className="choice" aria-pressed={k === 'shopping'} onClick={() => setK('shopping')}>
          <Icon name="cart" size={15} /> Shopping list
        </button>
      </div>
      <p className="p small muted">This list is kept on this phone. To have it in Home Assistant, make it there and it comes through here.</p>
      <button className="btn" onClick={make}>
        Make list
      </button>
    </Sheet>
  );
}
