import { useState } from 'react';
import { bucket } from '../lib/dates';
import { archivedLists, arrangeLists, deleteList, liveTodos, NOTE_COLOURS, setArchived, setColour, setHa, setPinned, setSettings, sortLists, useData } from '../lib/store';
import type { Data, ListSort, TodoList } from '../lib/types';
import { Banner, Confirm, Icon, Sheet, showToast } from './components';
import { useArrange } from './arrange';
import { openList } from './nav';

// The notes on Lists and Shopping: one grid (or one wide column) of sticky notes or Planner
// cards. Pinned ones first, then the sort you picked. Hold one to arrange them: they jiggle,
// you drag them where you like, and tapping selects several to pin, recolour or archive at once.

function badge(l: TodoList, d: Data) {
  if (l.source === 'ha' || l.viaPeer) return { icon: 'home', text: 'HA' };
  if (d.peers.some((p) => p.lists.includes(l.id))) return { icon: 'wifi', text: 'Shared' };
  if (l.kind === 'shopping') return { icon: 'cart', text: 'Shopping' };
  return { icon: 'phone', text: 'Phone' };
}

function counts(l: TodoList, d: Data) {
  const open = liveTodos(d, l.id).filter((t) => !t.done);
  const due = open.filter((t) => t.due && (bucket(t.due) === 'today' || bucket(t.due) === 'overdue')).length;
  const all = liveTodos(d, l.id).length;
  return { open, due, pct: all ? Math.round(((all - open.length) / all) * 100) : 0 };
}

export const SORTS: { id: ListSort; label: string }[] = [
  { id: 'custom', label: 'Custom (your order)' },
  { id: 'az', label: 'A to Z' },
  { id: 'due', label: 'Due date' },
  { id: 'count', label: 'Most to do' },
  { id: 'recent', label: 'Recently changed' },
];

/** The sort button's sheet: how notes are ordered, grid or list, and the archive. */
export function SortSheet({ onClose, onArrange, archived, onArchive }: { onClose: () => void; onArrange: () => void; archived: number; onArchive: () => void }) {
  const d = useData();
  const s = d.settings.listSort;
  return (
    <Sheet title="Sort and view" onClose={onClose}>
      <h2 className="h2">Sort by</h2>
      <div className="card" role="radiogroup" aria-label="Sort by">
        {SORTS.map((o) => {
          const on = o.id === s || (o.id === 'az' && s === 'za');
          const label = o.id === 'az' && s === 'za' ? 'Z to A' : o.label;
          return (
            <button
              key={o.id}
              className="row"
              role="radio"
              aria-checked={on}
              onClick={() => setSettings({ listSort: o.id === 'az' && s === 'az' ? 'za' : o.id === 'az' && s === 'za' ? 'az' : o.id })}
            >
              <span className="grow">
                <span className="label">{label}</span>
                {o.id === 'az' && on && <span className="tiny muted">Tap again to flip it</span>}
              </span>
              {on && <Icon name="check" size={20} color="var(--strong)" />}
            </button>
          );
        })}
      </div>
      <span className="tiny muted">Pinned notes always stay at the top.</span>
      <h2 className="h2">View</h2>
      <div className="choices" role="group" aria-label="View">
        <button className="choice" aria-pressed={d.settings.listView === 'grid'} onClick={() => setSettings({ listView: 'grid' })}>
          <Icon name="grid" size={16} /> Grid
        </button>
        <button className="choice" aria-pressed={d.settings.listView === 'list'} onClick={() => setSettings({ listView: 'list' })}>
          <Icon name="rows" size={16} /> List
        </button>
      </div>
      <div className="btn-col">
        <button
          className="btn white"
          onClick={() => {
            onClose();
            onArrange();
          }}
        >
          <Icon name="move" size={18} /> Arrange or select notes
        </button>
        <button
          className="btn white"
          onClick={() => {
            onClose();
            onArchive();
          }}
        >
          <Icon name="archive" size={18} /> Archive{archived ? ` (${archived})` : ''}
        </button>
      </div>
    </Sheet>
  );
}

export function NotesBoard({ lists, arranging, setArranging }: { lists: TodoList[]; arranging: boolean; setArranging: (on: boolean) => void }) {
  const d = useData();
  const planner = d.settings.look === 'planner';
  const view = d.settings.listView;
  const sorted = sortLists(lists, d);
  const [selected, setSelected] = useState<string[]>([]);
  const [colour, setColourSheet] = useState(false);
  const [sure, setSure] = useState(false);
  const byId = new Map(sorted.map((l) => [l.id, l]));

  const begin = (id?: string) => {
    // Arranging works in your own order: whatever's showing now becomes it, so nothing jumps.
    if (d.settings.listSort !== 'custom') {
      arrangeLists(sortLists(d.lists.filter((l) => !l.deleted), d).map((l) => l.id));
      setSettings({ listSort: 'custom' });
      showToast('Now in your own order. Drag notes to move them.');
    }
    setSelected(id ? [id] : []);
    setArranging(true);
  };
  const a = useArrange({
    ids: sorted.map((l) => l.id),
    arranging,
    onHold: (id) => begin(id),
    onTap: (id) => setSelected((s) => (s.includes(id) ? s.filter((x) => x !== id) : [...s, id])),
    onCommit: (ids) => {
      // Pinned ones stay first: the order is kept within pinned and within the rest.
      const pinned = ids.filter((id) => byId.get(id)?.pinned);
      arrangeLists([...pinned, ...ids.filter((id) => !byId.get(id)?.pinned)]);
    },
  });
  if (!arranging && selected.length) setSelected([]);
  const shown = (arranging ? a.order : sorted.map((l) => l.id)).map((id) => byId.get(id)).filter((l): l is TodoList => !!l);
  const sel = selected.filter((id) => byId.has(id));
  const allPinned = sel.length > 0 && sel.every((id) => byId.get(id)?.pinned);
  const done = () => {
    setArranging(false);
    setSelected([]);
  };

  return (
    <>
      {arranging && (
        <div className="select-bar" role="toolbar" aria-label="Selected notes">
          <span className="grow small t-strong" aria-live="polite">
            {sel.length ? `${sel.length} selected` : 'Drag to move · tap to select'}
          </span>
          <button className="ibtn plain" aria-label={allPinned ? 'Unpin the selected notes' : 'Pin the selected notes'} disabled={!sel.length} onClick={() => setPinned(sel, !allPinned)}>
            <Icon name={allPinned ? 'pin-off' : 'pin'} size={19} />
          </button>
          <button className="ibtn plain" aria-label="Note colour for the selected notes" disabled={!sel.length} onClick={() => setColourSheet(true)}>
            <Icon name="palette" size={19} />
          </button>
          <button
            className="ibtn plain"
            aria-label="Archive the selected notes"
            disabled={!sel.length}
            onClick={() => {
              const ids = [...sel];
              setArchived(ids, true);
              setSelected([]);
              showToast(`Archived ${ids.length}`, { label: 'Undo', run: () => setArchived(ids, false) });
            }}
          >
            <Icon name="archive" size={19} />
          </button>
          <button className="ibtn plain" aria-label="Delete the selected notes" disabled={!sel.length} onClick={() => setSure(true)}>
            <Icon name="trash" size={19} />
          </button>
          <button className="btn small" onClick={done}>
            Done
          </button>
        </div>
      )}
      <div className={`notes ${view}${planner ? ' planner' : ''}${arranging ? ' arranging' : ''}`} role="list">
        {shown.map((l, i) => {
          const c = counts(l, d);
          const b = badge(l, d);
          const isSel = sel.includes(l.id);
          const preview = c.open.sort((x, y) => (x.due ?? '9999').localeCompare(y.due ?? '9999') || x.order - y.order).slice(0, view === 'list' ? 2 : 3);
          const count = `${c.open.length} to do${c.due ? ` · ${c.due} due` : ''}`;
          return (
            <div
              key={l.id}
              role="listitem"
              className={`note-wrap${a.dragging === l.id ? ' dragging' : ''}${isSel ? ' selected' : ''}`}
              style={{ ['--tilt' as string]: `${[-1, 0.8, 0.6, -0.8][i % 4]}deg`, ['--delay' as string]: `${(i % 5) * -0.07}s` }}
              {...a.props(l.id)}
            >
              <button
                className={planner ? 'pcard' : 'note'}
                style={planner ? undefined : { background: NOTE_COLOURS[l.colour % NOTE_COLOURS.length] }}
                onClick={() => (arranging ? undefined : openList(l.id))}
                aria-pressed={arranging ? isSel : undefined}
              >
                {planner ? (
                  <>
                    <span className="ic" aria-hidden="true">
                      <Icon name={b.icon === 'home' ? 'home' : l.kind === 'shopping' ? 'cart' : 'note'} size={22} />
                    </span>
                    <span className="pcard-text">
                      <span className="pcard-name">{l.name}</span>
                      <span className={c.due ? 'tiny due' : 'tiny muted'}>
                        {b.text} · {count}
                      </span>
                      <span className="bar-track" aria-hidden="true">
                        <span className="bar-fill" style={{ width: `${c.pct}%`, display: 'block' }} />
                      </span>
                    </span>
                  </>
                ) : (
                  <>
                    <span className="top">
                      <span>
                        <Icon name={b.icon} size={13} />
                        {b.text}
                      </span>
                    </span>
                    <span className="name">{l.name}</span>
                    <span className={c.due ? 'count due-c' : 'count'}>{count}</span>
                    {preview.map((t) => (
                      <span key={t.id} className="line">
                        · {t.title}
                      </span>
                    ))}
                    {!preview.length && <span className="line">All clear</span>}
                  </>
                )}
                {arranging && (
                  <span className={isSel ? 'sel-tick on' : 'sel-tick'} aria-hidden="true">
                    {isSel && <Icon name="check" size={16} stroke={2.8} />}
                  </span>
                )}
              </button>
              {!arranging ? (
                <button
                  className={l.pinned ? 'pin on' : 'pin'}
                  data-no-arrange
                  aria-label={l.pinned ? `Unpin ${l.name}` : `Pin ${l.name}`}
                  aria-pressed={!!l.pinned}
                  onClick={() => setPinned([l.id], !l.pinned)}
                >
                  <Icon name="pin" size={18} stroke={l.pinned ? 2.4 : 2} />
                </button>
              ) : (
                <span className="move-btns" data-no-arrange>
                  <button className="move" aria-label={`Move ${l.name} earlier`} disabled={i === 0} onClick={() => a.move(l.id, -1)}>
                    <Icon name={view === 'grid' ? 'left' : 'up'} size={18} />
                  </button>
                  <button className="move" aria-label={`Move ${l.name} later`} disabled={i === shown.length - 1} onClick={() => a.move(l.id, 1)}>
                    <Icon name={view === 'grid' ? 'right' : 'down'} size={18} />
                  </button>
                </span>
              )}
            </div>
          );
        })}
      </div>
      {colour && (
        <Sheet title="Note colour" onClose={() => setColourSheet(false)}>
          <div className="swatches">
            {NOTE_COLOURS.map((cc, i) => (
              <button
                key={cc}
                className="swatch"
                style={{ background: cc }}
                aria-label={`Colour ${i + 1}`}
                onClick={() => {
                  setColour(sel, i);
                  setColourSheet(false);
                }}
              />
            ))}
          </div>
        </Sheet>
      )}
      {sure && (
        <Confirm
          title={`Delete ${sel.length} ${sel.length === 1 ? 'list' : 'lists'}?`}
          text="Lists from this phone go with their to-dos. Home Assistant's stop syncing here and stay in Home Assistant."
          yes="Delete"
          danger
          onYes={() => {
            const ha = sel.map((id) => byId.get(id)).filter((l): l is TodoList => !!l && l.source === 'ha' && !!l.entityId);
            if (ha.length) {
              const all = d.lists.filter((x) => x.source === 'ha' && !x.deleted && x.entityId).map((x) => x.entityId!);
              const gone = new Set(ha.map((l) => l.entityId));
              setHa({ syncAll: false, picked: (d.ha.syncAll ? all : d.ha.picked).filter((e) => !gone.has(e)) });
            }
            for (const id of sel) deleteList(id);
            setSelected([]);
          }}
          onClose={() => setSure(false)}
        />
      )}
    </>
  );
}

/** Archived lists: out of the way, still syncing and still reminding. Tap one to look inside. */
export function ArchivePage({ onBack }: { onBack: () => void }) {
  const d = useData();
  const lists = sortLists(archivedLists(d), d);
  return (
    <div className="page">
      <Banner title="Archive" back={onBack} />
      <main className="scroll">
        <div className="body">
          <p className="p small muted">Archived lists are hidden from Lists, Shopping, Today and search. They keep syncing and their reminders still go off.</p>
          {!lists.length && (
            <div className="empty">
              <Icon name="archive" size={44} />
              <span>Nothing archived. Hold a note, tap the ones you want, then tap Archive.</span>
            </div>
          )}
          {lists.length > 0 && (
            <div className="card" role="list">
              {lists.map((l) => (
                <div key={l.id} className="row" role="listitem">
                  <button className="grow link-row" onClick={() => openList(l.id)}>
                    <span className="label">{l.name}</span>
                    <span className="tiny muted">
                      {l.kind === 'shopping' ? 'Shopping' : 'List'} · {liveTodos(d, l.id).filter((t) => !t.done).length} to do
                    </span>
                  </button>
                  <button
                    className="btn small white"
                    aria-label={`Unarchive ${l.name}`}
                    onClick={() => {
                      setArchived([l.id], false);
                      showToast(`${l.name} is back in ${l.kind === 'shopping' ? 'Shopping' : 'Lists'}`);
                    }}
                  >
                    Unarchive
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </main>
    </div>
  );
}
