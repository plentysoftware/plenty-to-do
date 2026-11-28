import { useState } from 'react';
import { bucket, greeting } from '../lib/dates';
import { useHaStatus } from '../lib/ha';
import { addList, liveLists, liveTodos, NOTE_COLOURS, openCount, useData } from '../lib/store';
import type { Data, TodoList } from '../lib/types';
import { Banner, Field, Icon, IconButton, Sheet } from './components';
import { ago } from './ListView';
import { goTab, openList, openSettings, searchEverything } from './nav';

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
  const lists = liveLists(d);
  const line = syncLine(d, ha.okAt, ha.error);
  const planner = d.settings.look === 'planner';
  const name = d.settings.name.trim();
  const fromHa = lists.filter((l) => l.source === 'ha' || l.viaPeer);
  const mine = lists.filter((l) => l.source !== 'ha' && !l.viaPeer);
  const c = todayCounts(d);

  return (
    <div className="page">
      <Banner title={`${greeting()}${name ? `, ${name}` : ''}`} actions={<IconButton name="search" label="Search every list" onClick={searchEverything} />} />
      <main className="scroll">
        <div className="body">
          <button className="card pad" style={{ flexDirection: 'row', alignItems: 'center', textAlign: 'left', color: 'var(--ink)' }} onClick={() => goTab('today')}>
            <Icon name="sun" size={24} color="var(--strong)" />
            <span style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: '0.125rem' }}>
              <span className="t-strong">{c.today ? `${c.today} to do today` : 'Nothing due today'}</span>
              {c.overdue > 0 ? <span className="small due">{c.overdue} overdue</span> : <span className="small muted">See what's coming up</span>}
            </span>
            <Icon name="right" size={18} color="var(--muted)" />
          </button>

          {!lists.length && (
            <div className="empty">
              <Icon name="note" size={44} />
              <span>No lists yet. Make one for the house, the shopping, or anything else.</span>
              {!d.ha.enabled && (
                <button className="link" onClick={() => openSettings('ha-link')}>
                  <Icon name="home" size={16} /> Or bring in your Home Assistant lists
                </button>
              )}
            </div>
          )}

          {fromHa.length > 0 && <Group title="From Home Assistant" lists={fromHa} d={d} planner={planner} />}
          {mine.length > 0 && <Group title={fromHa.length ? 'Only on this phone' : 'Your lists'} lists={mine} d={d} planner={planner} />}

          <button className="add-dashed" onClick={() => setAdding(true)}>
            <Icon name="plus" size={18} /> New list
          </button>
          {line && (
            <button className="sync-line" onClick={() => openSettings(d.ha.enabled ? 'ha' : 'devices')}>
              <Icon name={line.icon} size={15} color={ha.error && d.ha.enabled ? 'var(--due)' : undefined} />
              {line.text}
            </button>
          )}
        </div>
      </main>
      {adding && <NewList onClose={() => setAdding(false)} />}
    </div>
  );
}

export function Group({ title, lists, d, planner }: { title: string; lists: TodoList[]; d: Data; planner: boolean }) {
  return (
    <section style={{ display: 'flex', flexDirection: 'column', gap: '0.625rem' }}>
      <h2 className="h2">{title}</h2>
      {planner ? (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
          {lists.map((l) => (
            <PlannerCard key={l.id} l={l} d={d} />
          ))}
        </div>
      ) : (
        <div className="notes">
          {lists.map((l) => (
            <StickyNote key={l.id} l={l} d={d} />
          ))}
        </div>
      )}
    </section>
  );
}

function badge(l: TodoList, d: Data) {
  if (l.source === 'ha' || l.viaPeer) return { icon: 'home', text: 'HA' };
  if (d.peers.some((p) => p.lists.includes(l.id))) return { icon: 'wifi', text: 'Shared' };
  if (l.kind === 'shopping') return { icon: 'cart', text: 'Shopping' };
  return { icon: 'phone', text: 'Phone' };
}

function StickyNote({ l, d }: { l: TodoList; d: Data }) {
  const open = liveTodos(d, l.id).filter((t) => !t.done);
  const due = open.filter((t) => t.due && (bucket(t.due) === 'today' || bucket(t.due) === 'overdue')).length;
  const b = badge(l, d);
  const preview = open.sort((a, c) => (a.due ?? '9999').localeCompare(c.due ?? '9999') || a.order - c.order).slice(0, 3);
  return (
    <button className="note" style={{ background: NOTE_COLOURS[l.colour % NOTE_COLOURS.length] }} onClick={() => openList(l.id)}>
      <span className="top">
        <span>
          <Icon name={b.icon} size={13} />
          {b.text}
        </span>
        <span className={due ? 'count due-c' : 'count'}>{due ? `${due} due` : `${open.length} to do`}</span>
      </span>
      <span className="name">{l.name}</span>
      {preview.map((t) => (
        <span key={t.id} className="line">
          · {t.title}
        </span>
      ))}
      {!preview.length && <span className="line">All clear</span>}
    </button>
  );
}

function PlannerCard({ l, d }: { l: TodoList; d: Data }) {
  const all = liveTodos(d, l.id);
  const open = all.filter((t) => !t.done);
  const due = open.filter((t) => t.due && (bucket(t.due) === 'today' || bucket(t.due) === 'overdue')).length;
  const pct = all.length ? Math.round(((all.length - open.length) / all.length) * 100) : 0;
  const icon = l.source === 'ha' || l.viaPeer ? 'home' : l.kind === 'shopping' ? 'cart' : 'note';
  return (
    <button className="pcard" onClick={() => openList(l.id)}>
      <span className="ic">
        <Icon name={icon} size={22} />
      </span>
      <span style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column', gap: '0.375rem' }}>
        <span className="row-between" style={{ alignItems: 'baseline' }}>
          <span style={{ fontSize: '1.0625rem', fontWeight: 600 }}>{l.name}</span>
          <span className="tiny muted">
            {openCount(l.id, d)} to do{due ? <span className="due"> · {due} today</span> : null}
          </span>
        </span>
        <span className="bar-track" aria-hidden="true">
          <span className="bar-fill" style={{ width: `${pct}%`, display: 'block' }} />
        </span>
      </span>
    </button>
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
    openList(l.id);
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
