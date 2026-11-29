import { useMemo, useState } from 'react';
import { bucket, todayKey } from '../lib/dates';
import { syncNow, useHaStatus } from '../lib/ha';
import { addTodo, arrangeTodos, clearDone, deleteList, editList, liveTodos, NOTE_COLOURS, restoreTodos, setArchived, setHa, setPinned, useData } from '../lib/store';
import type { Data, Todo, TodoList } from '../lib/types';
import { Banner, Confirm, Icon, Sheet, showToast, SwitchRow, useBack } from './components';
import { useArrange } from './arrange';
import { TodoRow } from './TodoRow';
import { TodoSheet } from './TodoSheet';

export function ago(ms?: number, now = Date.now()): string {
  if (!ms) return '';
  const m = Math.round((now - ms) / 60_000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m} min ago`;
  const h = Math.round(m / 60);
  if (h < 24) return `${h} hr ago`;
  return `${Math.round(h / 24)} days ago`;
}

/** The line under a list's name: where it lives and who it's shared with. */
export function whereWords(l: TodoList, d: Data, okAt?: number): { icon: string; text: string } {
  const peers = d.peers.filter((p) => p.lists.includes(l.id)).map((p) => p.name);
  if (l.source === 'ha') return { icon: 'home', text: `Home Assistant${okAt ? ` · synced ${ago(okAt)}` : ''}` };
  if (l.viaPeer) return { icon: 'home', text: `Home Assistant, via ${l.viaPeer}` };
  if (peers.length) return { icon: 'wifi', text: `Shared with ${peers.join(', ')}` };
  return { icon: 'phone', text: 'On this phone' };
}

const byOwn = (a: Todo, b: Todo) => a.order - b.order || a.createdAt - b.createdAt;
const sortTodos = (a: Todo, b: Todo) => (a.due ?? '9999').localeCompare(b.due ?? '9999') || a.order - b.order || a.createdAt - b.createdAt;

export function ListView({ listId, onBack }: { listId: string; onBack?: () => void }) {
  const d = useData();
  const ha = useHaStatus();
  const l = d.lists.find((x) => x.id === listId && !x.deleted);
  const [text, setText] = useState('');
  const [open, setOpen] = useState<Todo | 'new'>();
  const [menu, setMenu] = useState(false);
  const [showDone, setShowDone] = useState(false);
  const [arranging, setArranging] = useState(false);
  useBack(arranging ? () => setArranging(false) : undefined);
  const todos = useMemo(() => liveTodos(d, listId), [d, listId]);
  const l0 = d.lists.find((x) => x.id === listId && !x.deleted);
  // To-do lists go by due date unless you've put them in your own order; shopping lists are
  // always in your own order (the aisle you walk).
  const own = !!l0 && (l0.kind === 'shopping' || l0.itemSort === 'custom');
  const inline = !d.settings.tickedToBottom;
  const openTodos = todos.filter((t) => !t.done).sort(own ? byOwn : sortTodos);
  const rows = inline ? todos.filter((t) => !t.done || own).sort(own ? byOwn : sortTodos) : openTodos;
  const a = useArrange({
    ids: (own ? rows : openTodos).map((t) => t.id),
    arranging,
    onHold: () => {
      if (!own && l0) {
        // Holding a to-do means you want to move it: the list switches to your own order,
        // keeping whatever order it's in now.
        arrangeTodos(listId, openTodos.map((t) => t.id));
        editList(listId, { itemSort: 'custom' });
        showToast('Now in your own order. Drag to-dos to move them.', { label: 'Undo', run: () => (editList(listId, { itemSort: 'due' }), setArranging(false)) });
      }
      setArranging(true);
    },
    onTap: () => {},
    onCommit: (ids) => arrangeTodos(listId, ids),
  });
  if (!l) {
    return (
      <div className="page">
        <Banner title="List gone" back={onBack} />
        <div className="empty">This list isn't on this phone any more.</div>
      </div>
    );
  }
  const shopping = l.kind === 'shopping';
  const where = whereWords(l, d, ha.okAt);
  // Ticked ones fold away at the bottom, unless Settings → Lists and to-dos keeps them in place.
  const done = inline && own ? [] : todos.filter((t) => t.done).sort((x, y) => (y.doneAt ?? 0) - (x.doneAt ?? 0));
  const byId = new Map(todos.map((t) => [t.id, t]));
  const ordered = arranging ? a.order.map((id) => byId.get(id)).filter((t): t is Todo => !!t) : own ? rows : openTodos;
  const add = () => {
    const words = text.trim();
    if (!words) return;
    // Several at once: one per line, or "milk, bread, eggs" on a shopping list.
    const parts = shopping && words.includes(',') ? words.split(',') : words.split('\n');
    for (const p of parts.map((x) => x.trim()).filter(Boolean)) addTodo(l.id, { title: p });
    setText('');
  };

  const sections: { key: string; title: string; items: Todo[] }[] = own
    ? [{ key: 'all', title: '', items: ordered }]
    : [
        { key: 'overdue', title: 'Overdue', items: openTodos.filter((t) => bucket(t.due) === 'overdue') },
        { key: 'today', title: 'Today', items: openTodos.filter((t) => bucket(t.due) === 'today') },
        { key: 'upcoming', title: 'Coming up', items: openTodos.filter((t) => bucket(t.due) === 'upcoming') },
        { key: 'someday', title: openTodos.some((t) => t.due) ? 'No date' : '', items: openTodos.filter((t) => !t.due) },
      ];

  return (
    <div className="page">
      <Banner
        title={arranging ? `Arrange ${l.name}` : l.name}
        back={arranging ? undefined : onBack}
        actions={
          arranging ? (
            <button className="btn small" onClick={() => setArranging(false)}>
              Done
            </button>
          ) : (
            <button className="ibtn" aria-label={`${l.name} options`} onClick={() => setMenu(true)}>
              <Icon name="more" size={20} />
            </button>
          )
        }
      />
      <main className="scroll">
        <div className="body">
          <div className="quick">
            <label className="sr" htmlFor="quick-add">
              Add to {l.name}
            </label>
            <input
              id="quick-add"
              placeholder={shopping ? `Add to ${l.name}` : `Add a to-do to ${l.name}`}
              value={text}
              enterKeyHint="done"
              onChange={(e) => setText(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && add()}
            />
            <button className="round-add" aria-label={text.trim() ? 'Add' : 'Add with a date or reminder'} onClick={() => (text.trim() ? add() : setOpen('new'))}>
              <Icon name="plus" size={22} stroke={2.4} />
            </button>
          </div>
          <span className="small muted" style={{ display: 'flex', alignItems: 'center', gap: '0.375rem' }}>
            <Icon name={where.icon} size={15} />
            {where.text}
          </span>
          {!todos.length && (
            <div className="empty">
              <Icon name={shopping ? 'cart' : 'note'} size={40} />
              <span>{shopping ? 'Nothing on the list. Type above to add something.' : 'Nothing to do yet. Type above to add your first to-do.'}</span>
            </div>
          )}
          {!openTodos.length && todos.length > 0 && <div className="empty">All done. Nice work.</div>}
          {arranging && <span className="small muted">Drag a to-do, or use its arrows. Tap Done when it's right.</span>}
          {sections
            .filter((s) => s.items.length)
            .map((s) => (
              <section key={s.key} style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
                {s.title && <h2 className="h2" style={s.key === 'overdue' ? { color: 'var(--due)' } : undefined}>{s.title}</h2>}
                <div className={`${shopping ? 'card shop' : 'card'}${arranging ? ' arranging-rows' : ''}`} role="list">
                  {s.items.map((t, i) => (
                    <div key={t.id} role="listitem" className={a.dragging === t.id ? 'arrange-row dragging' : 'arrange-row'} {...a.props(t.id)}>
                      <TodoRow
                        t={t}
                        onOpen={arranging ? () => {} : setOpen}
                        simple={shopping}
                        tail={
                          arranging ? (
                            <span className="row-moves" data-no-arrange>
                              <button className="move" aria-label={`Move ${t.title} up`} disabled={i === 0} onClick={() => a.move(t.id, -1)}>
                                <Icon name="up" size={18} />
                              </button>
                              <button className="move" aria-label={`Move ${t.title} down`} disabled={i === s.items.length - 1} onClick={() => a.move(t.id, 1)}>
                                <Icon name="down" size={18} />
                              </button>
                              <span className="grip" aria-hidden="true">
                                <Icon name="grip" size={20} />
                              </span>
                            </span>
                          ) : undefined
                        }
                      />
                    </div>
                  ))}
                </div>
              </section>
            ))}
          {done.length > 0 && !arranging && (
            <section style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
              <button className="btn white" style={{ justifyContent: 'space-between' }} onClick={() => setShowDone(!showDone)} aria-expanded={showDone}>
                <span style={{ display: 'flex', alignItems: 'center', gap: '0.625rem' }}>
                  <span className="tick on" aria-hidden="true">
                    <Icon name="check" size={16} stroke={2.8} />
                  </span>
                  {done.length} {shopping ? 'ticked' : 'done'}
                </span>
                <Icon name={showDone ? 'up' : 'down'} size={18} />
              </button>
              {showDone && (
                <>
                  <div className={shopping ? 'card shop' : 'card'}>
                    {done.slice(0, 100).map((t) => (
                      <TodoRow key={t.id} t={t} onOpen={setOpen} simple={shopping} />
                    ))}
                  </div>
                  <button
                    className="link"
                    onClick={() => {
                      const gone = clearDone(l.id);
                      showToast(`Cleared ${gone.length}`, { label: 'Undo', run: () => restoreTodos(gone) });
                    }}
                  >
                    <Icon name="trash" size={15} /> Clear {shopping ? 'ticked' : 'done'}
                  </button>
                </>
              )}
            </section>
          )}
          {l.source === 'ha' && ha.error && (
            <button className="warn-box" style={{ textAlign: 'left' }} onClick={() => void syncNow(true)}>
              <Icon name="alert" size={18} color="var(--due)" />
              <span>
                {ha.error} <b>Try again</b>
              </span>
            </button>
          )}
        </div>
      </main>
      {open && <TodoSheet todo={open === 'new' ? undefined : open} listId={l.id} defaultDue={open === 'new' && !shopping ? todayKey() : undefined} onClose={() => setOpen(undefined)} />}
      {menu && <ListMenu l={l} onClose={() => setMenu(false)} onGone={onBack} />}
    </div>
  );
}

function ListMenu({ l, onClose, onGone }: { l: TodoList; onClose: () => void; onGone?: () => void }) {
  const d = useData();
  const [name, setName] = useState(l.name);
  const [sure, setSure] = useState(false);
  const isHa = l.source === 'ha';
  const doneCount = liveTodos(d, l.id).filter((t) => t.done).length;
  return (
    <Sheet title="List options" onClose={onClose}>
      {!isHa ? (
        <div className="field">
          <label htmlFor="list-name" className="small muted t-strong">
            Name
          </label>
          <div style={{ display: 'flex', gap: '0.5rem' }}>
            <input id="list-name" className="input" value={name} onChange={(e) => setName(e.target.value)} />
            <button
              className="btn small"
              style={{ minHeight: '3rem' }}
              disabled={!name.trim() || name.trim() === l.name}
              onClick={() => {
                editList(l.id, { name: name.trim() });
                showToast('Renamed');
              }}
            >
              Save
            </button>
          </div>
        </div>
      ) : (
        <div className="info-box">
          <Icon name="home" size={18} />
          <span>This list is Home Assistant's. Rename it in Home Assistant and the new name comes through here.</span>
        </div>
      )}
      <div className="field">
        <span className="small muted t-strong">Note colour</span>
        <div className="swatches">
          {NOTE_COLOURS.map((c, i) => (
            <button key={c} className="swatch" style={{ background: c }} aria-label={`Colour ${i + 1}`} aria-pressed={l.colour % NOTE_COLOURS.length === i} onClick={() => editList(l.id, { colour: i })}>
              {l.colour % NOTE_COLOURS.length === i && <Icon name="check" size={18} color="#23211C" stroke={2.6} />}
            </button>
          ))}
        </div>
      </div>
      <div className="card">
        <SwitchRow
          label="Shopping list"
          sub="Shows in the Shopping tab, as a plain tick-off list."
          checked={l.kind === 'shopping'}
          onChange={(v) => {
            editList(l.id, { kind: v ? 'shopping' : 'todo' });
            showToast(v ? 'Moved to Shopping' : 'Moved to Lists');
          }}
        />
        <SwitchRow label="Pinned" sub="Pinned notes stay at the top." checked={!!l.pinned} onChange={(v) => setPinned([l.id], v)} />
      </div>
      {l.kind !== 'shopping' && (
        <div className="field">
          <span className="small muted t-strong" id="order-label">
            To-dos in order of
          </span>
          <div className="choices" role="group" aria-labelledby="order-label">
            <button className="choice" aria-pressed={l.itemSort !== 'custom'} onClick={() => editList(l.id, { itemSort: 'due' })}>
              <Icon name="cal" size={15} /> Due date
            </button>
            <button className="choice" aria-pressed={l.itemSort === 'custom'} onClick={() => editList(l.id, { itemSort: 'custom' })}>
              <Icon name="move" size={15} /> Your own order
            </button>
          </div>
          <span className="tiny muted">Hold a to-do to move it.</span>
        </div>
      )}
      <div className="btn-col">
        {doneCount > 0 && (
          <button
            className="btn white"
            onClick={() => {
              const gone = clearDone(l.id);
              showToast(`Cleared ${gone.length}`, { label: 'Undo', run: () => restoreTodos(gone) });
              onClose();
            }}
          >
            <Icon name="check" size={18} /> Clear {doneCount} done
          </button>
        )}
        <button
          className="btn white"
          onClick={() => {
            setArchived([l.id], !l.archived);
            showToast(l.archived ? `${l.name} is back` : `Archived ${l.name}`, l.archived ? undefined : { label: 'Undo', run: () => setArchived([l.id], false) });
            onClose();
            if (!l.archived) onGone?.();
          }}
        >
          <Icon name="archive" size={18} /> {l.archived ? 'Unarchive list' : 'Archive list'}
        </button>
        <button className="btn danger" onClick={() => setSure(true)}>
          <Icon name="trash" size={18} /> {isHa ? 'Stop syncing this list' : 'Delete list'}
        </button>
      </div>
      {sure && (
        <Confirm
          title={isHa ? `Stop syncing ${l.name}?` : `Delete ${l.name}?`}
          text={
            isHa
              ? 'It comes off this phone and stays in Home Assistant. You can pick it again in Settings → Home Assistant.'
              : d.peers.some((p) => p.lists.includes(l.id))
                ? 'It comes off the phones you share it with too.'
                : 'Its to-dos go with it.'
          }
          yes={isHa ? 'Stop syncing' : 'Delete'}
          danger
          onYes={() => {
            if (isHa && l.entityId) {
              const all = d.lists.filter((x) => x.source === 'ha' && !x.deleted && x.entityId).map((x) => x.entityId!);
              setHa({ syncAll: false, picked: (d.ha.syncAll ? all : d.ha.picked).filter((e) => e !== l.entityId) });
            }
            deleteList(l.id);
            onClose();
            onGone?.();
          }}
          onClose={() => setSure(false)}
        />
      )}
    </Sheet>
  );
}
