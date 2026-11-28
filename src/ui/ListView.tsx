import { useMemo, useState } from 'react';
import { bucket, todayKey } from '../lib/dates';
import { syncNow, useHaStatus } from '../lib/ha';
import { addTodo, clearDone, deleteList, editList, liveLists, liveTodos, NOTE_COLOURS, openCount, restoreTodos, setHa, useData } from '../lib/store';
import type { Data, Todo, TodoList } from '../lib/types';
import { Banner, Confirm, Icon, Sheet, showToast, SwitchRow } from './components';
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

const sortTodos = (a: Todo, b: Todo) => (a.due ?? '9999').localeCompare(b.due ?? '9999') || a.order - b.order || a.createdAt - b.createdAt;

export function ListView({ listId, onBack, onSwitch, inShoppingTab }: { listId: string; onBack?: () => void; onSwitch?: (id: string) => void; inShoppingTab?: boolean }) {
  const d = useData();
  const ha = useHaStatus();
  const l = d.lists.find((x) => x.id === listId && !x.deleted);
  const [text, setText] = useState('');
  const [open, setOpen] = useState<Todo | 'new'>();
  const [menu, setMenu] = useState(false);
  const [change, setChange] = useState(false);
  const [showDone, setShowDone] = useState(false);
  const todos = useMemo(() => liveTodos(d, listId), [d, listId]);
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
  const openTodos = todos.filter((t) => !t.done).sort(sortTodos);
  const done = todos.filter((t) => t.done).sort((a, b) => (b.doneAt ?? 0) - (a.doneAt ?? 0));
  const add = () => {
    const words = text.trim();
    if (!words) return;
    // Several at once: one per line, or "milk, bread, eggs" on a shopping list.
    const parts = shopping && words.includes(',') ? words.split(',') : words.split('\n');
    for (const p of parts.map((x) => x.trim()).filter(Boolean)) addTodo(l.id, { title: p });
    setText('');
  };

  const sections: { key: string; title: string; items: Todo[] }[] = shopping
    ? [{ key: 'all', title: '', items: openTodos }]
    : [
        { key: 'overdue', title: 'Overdue', items: openTodos.filter((t) => bucket(t.due) === 'overdue') },
        { key: 'today', title: 'Today', items: openTodos.filter((t) => bucket(t.due) === 'today') },
        { key: 'upcoming', title: 'Coming up', items: openTodos.filter((t) => bucket(t.due) === 'upcoming') },
        { key: 'someday', title: openTodos.some((t) => t.due) ? 'No date' : '', items: openTodos.filter((t) => !t.due) },
      ];

  return (
    <div className="page">
      <Banner
        title={l.name}
        sub={where.text}
        subIcon={where.icon}
        back={onBack}
        actions={
          <>
            {liveLists(d).filter((x) => (inShoppingTab ? x.kind === 'shopping' : true)).length > 1 && (
              <button className="pill-btn" onClick={() => setChange(true)} aria-label="Change list">
                Change <Icon name="down" size={16} />
              </button>
            )}
            <button className="ibtn" aria-label="List options" onClick={() => setMenu(true)}>
              <Icon name="more" size={20} />
            </button>
          </>
        }
      />
      <div className="scroll">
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
          {!openTodos.length && !done.length && (
            <div className="empty">
              <Icon name={shopping ? 'cart' : 'note'} size={40} />
              <span>{shopping ? 'Nothing on the list. Type above to add something.' : 'Nothing to do yet. Type above to add your first to-do.'}</span>
            </div>
          )}
          {!openTodos.length && done.length > 0 && <div className="empty">All done. Nice work.</div>}
          {sections
            .filter((s) => s.items.length)
            .map((s) => (
              <section key={s.key} style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
                {s.title && <h2 className="h2" style={s.key === 'overdue' ? { color: 'var(--due)' } : undefined}>{s.title}</h2>}
                <div className={shopping ? 'card shop' : 'card'}>
                  {s.items.map((t) => (
                    <TodoRow key={t.id} t={t} onOpen={setOpen} simple={shopping} />
                  ))}
                </div>
              </section>
            ))}
          {done.length > 0 && (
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
      </div>
      {open && <TodoSheet todo={open === 'new' ? undefined : open} listId={l.id} defaultDue={open === 'new' && !shopping ? todayKey() : undefined} onClose={() => setOpen(undefined)} />}
      {menu && <ListMenu l={l} onClose={() => setMenu(false)} onGone={onBack} />}
      {change && (
        <Sheet title="Change list" onClose={() => setChange(false)}>
          <div className="card">
            {liveLists(d)
              .filter((x) => (inShoppingTab ? x.kind === 'shopping' : true))
              .map((x) => (
                <button
                  key={x.id}
                  className="row"
                  onClick={() => {
                    setChange(false);
                    onSwitch?.(x.id);
                  }}
                  aria-current={x.id === l.id ? 'true' : undefined}
                >
                  <span className="row-icon" style={{ background: NOTE_COLOURS[x.colour % NOTE_COLOURS.length], color: '#23211C' }}>
                    <Icon name={x.source === 'ha' ? 'home' : x.kind === 'shopping' ? 'cart' : 'note'} size={18} />
                  </span>
                  <span className="grow">
                    <span className="label">{x.name}</span>
                    <span className="small value">{openCount(x.id, d)} to do</span>
                  </span>
                  {x.id === l.id && <Icon name="check" size={20} color="var(--strong)" />}
                </button>
              ))}
          </div>
        </Sheet>
      )}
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
        <label className="field">
          <span>Name</span>
          <input className="input" value={name} onChange={(e) => setName(e.target.value)} onBlur={() => name.trim() && name.trim() !== l.name && editList(l.id, { name: name.trim() })} />
        </label>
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
        <SwitchRow label="Shopping list" sub="Shows in the Shopping tab, as a plain tick-off list." checked={l.kind === 'shopping'} onChange={(v) => editList(l.id, { kind: v ? 'shopping' : 'todo' })} />
      </div>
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
