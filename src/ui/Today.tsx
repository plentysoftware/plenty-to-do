import { useState } from 'react';
import { addDays, bucket, dayWords, dueDay, todayKey } from '../lib/dates';
import { liveLists, liveTodos, useData } from '../lib/store';
import type { Todo } from '../lib/types';
import { Banner, Icon } from './components';
import { TodoRow } from './TodoRow';
import { TodoSheet } from './TodoSheet';

/** Today: what's overdue, what's on today and the week ahead, across every list. And search. */
export function TodayScreen() {
  const d = useData();
  const [q, setQ] = useState('');
  const [open, setOpen] = useState<Todo | 'new'>();
  const today = todayKey();
  const week = addDays(today, 7);
  const open_ = liveTodos(d).filter((t) => !t.done && liveLists(d).some((l) => l.id === t.listId));
  const sorted = (xs: Todo[]) => xs.sort((a, b) => (a.due ?? '').localeCompare(b.due ?? '') || a.order - b.order);
  const overdue = sorted(open_.filter((t) => bucket(t.due) === 'overdue'));
  const now = sorted(open_.filter((t) => bucket(t.due) === 'today'));
  const soon = sorted(open_.filter((t) => t.due && dueDay(t.due) > today && dueDay(t.due) <= week));
  const words = q.trim().toLowerCase();
  const found = words ? liveTodos(d).filter((t) => liveLists(d).some((l) => l.id === t.listId) && (t.title.toLowerCase().includes(words) || t.notes?.toLowerCase().includes(words))) : [];
  const firstList = liveLists(d).find((l) => l.kind !== 'shopping') ?? liveLists(d)[0];
  const byDay = new Map<string, Todo[]>();
  for (const t of soon) byDay.set(dueDay(t.due!), [...(byDay.get(dueDay(t.due!)) ?? []), t]);

  return (
    <div className="page">
      <Banner
        title="Today"
        sub={new Date().toLocaleDateString(undefined, { weekday: 'long', day: 'numeric', month: 'long' })}
        subIcon="sun"
        actions={
          firstList && (
            <button className="ibtn" aria-label="Add a to-do for today" onClick={() => setOpen('new')}>
              <Icon name="plus" size={22} />
            </button>
          )
        }
      />
      <div className="scroll">
        <div className="body">
          <div className="quick">
            <Icon name="search" size={18} color="var(--muted)" />
            <label className="sr" htmlFor="search">
              Search every list
            </label>
            <input id="search" type="search" placeholder="Search every list" value={q} onChange={(e) => setQ(e.target.value)} />
            {q && (
              <button className="ibtn plain" aria-label="Clear search" onClick={() => setQ('')}>
                <Icon name="x" size={18} />
              </button>
            )}
          </div>
          {words ? (
            found.length ? (
              <div className="card">
                {found.slice(0, 80).map((t) => (
                  <TodoRow key={t.id} t={t} onOpen={setOpen} showList />
                ))}
              </div>
            ) : (
              <div className="empty">Nothing matches “{q.trim()}”.</div>
            )
          ) : (
            <>
              {!overdue.length && !now.length && !soon.length && (
                <div className="empty">
                  <Icon name="sun" size={44} />
                  <span>Nothing due today or this week.</span>
                  {firstList && (
                    <button className="link" onClick={() => setOpen('new')}>
                      <Icon name="plus" size={16} /> Add something for today
                    </button>
                  )}
                </div>
              )}
              <Section title="Overdue" items={overdue} onOpen={setOpen} danger />
              <Section title="Today" items={now} onOpen={setOpen} />
              {[...byDay].map(([day, items]) => (
                <Section key={day} title={day === addDays(today, 1) ? 'Tomorrow' : dayWords(day)} items={items} onOpen={setOpen} />
              ))}
            </>
          )}
        </div>
      </div>
      {open && firstList && <TodoSheet todo={open === 'new' ? undefined : open} listId={open === 'new' ? firstList.id : open.listId} defaultDue={today} onClose={() => setOpen(undefined)} />}
    </div>
  );
}

function Section({ title, items, onOpen, danger }: { title: string; items: Todo[]; onOpen: (t: Todo) => void; danger?: boolean }) {
  if (!items.length) return null;
  return (
    <section style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
      <h2 className="h2" style={danger ? { color: 'var(--due)' } : undefined}>
        {title}
      </h2>
      <div className="card">
        {items.map((t) => (
          <TodoRow key={t.id} t={t} onOpen={onOpen} showList />
        ))}
      </div>
    </section>
  );
}
