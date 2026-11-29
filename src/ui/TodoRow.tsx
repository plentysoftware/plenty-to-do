import { useState } from 'react';
import { bucket, dueWords, repeatWords } from '../lib/dates';
import { hasReminder } from '../lib/reminders';
import { listById, restoreTodos, toggleDone, useData } from '../lib/store';
import type { Todo } from '../lib/types';
import { Icon, showToast } from './components';

/** One to-do: the tick, its words, and a line of when / repeats / reminder / who added it. */
export function TodoRow({ t, onOpen, showList, simple, tail }: { t: Todo; onOpen: (t: Todo) => void; showList?: boolean; simple?: boolean; tail?: React.ReactNode }) {
  const d = useData();
  const [pop, setPop] = useState(false);
  const late = t.due && !t.done ? bucket(t.due) : undefined;
  const tick = () => {
    const before = { ...t };
    setPop(true);
    setTimeout(() => setPop(false), 260);
    const r = toggleDone(t.id);
    if (r.repeated) showToast(`Done. Back ${dueWords(r.repeated)}`, { label: 'Undo', run: () => restoreTodos([before]) });
    else if (!t.done) showToast(`Ticked off “${t.title}”`, { label: 'Undo', run: () => restoreTodos([before]) });
  };
  const list = showList ? listById(t.listId, d) : undefined;
  const meta: React.ReactNode[] = [];
  if (!simple && t.due)
    meta.push(
      <span key="due" className={late === 'overdue' || late === 'today' ? 'due' : undefined}>
        <Icon name={hasReminder(t) ? 'bell' : 'cal'} size={13} />
        {dueWords(t.due)}
      </span>,
    );
  if (!simple && t.repeat)
    meta.push(
      <span key="rep">
        <Icon name="repeat" size={13} />
        {repeatWords(t.repeat, t.due)}
      </span>,
    );
  if (list)
    meta.push(
      <span key="list">
        <Icon name="list" size={13} />
        {list.name}
      </span>,
    );
  // Home Assistant lists already say where they live, so only a person who added it is named.
  if (t.by && t.by !== 'Home Assistant' && !simple)
    meta.push(
      <span key="by">
        <Icon name="user" size={13} />
        Added by {t.by}
      </span>,
    );
  if (t.notes && !simple)
    meta.push(
      <span key="notes">
        <Icon name="note" size={13} />
        Note
      </span>,
    );
  return (
    <div className={t.done ? 'todo done' : 'todo'}>
      <button data-no-arrange className={`tick${t.done ? ' on' : ''}${pop ? ' pop' : ''}`} aria-label={t.done ? `Untick ${t.title}` : `Tick off ${t.title}`} aria-pressed={t.done} onClick={tick}>
        {t.done && <Icon name="check" size={16} stroke={2.8} />}
      </button>
      <button className="todo-main" onClick={() => onOpen(t)}>
        <span className="todo-title">{t.title}</span>
        {meta.length > 0 && <span className="meta">{meta}</span>}
      </button>
      {tail}
    </div>
  );
}
