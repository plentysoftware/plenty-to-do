import { useEffect, useRef, useState } from 'react';
import { addDays, bucket, dayWords, dueDay, todayKey } from '../lib/dates';
import { liveTodos, useData } from '../lib/store';
import { FILTERS, search, visibleLists, type Filter } from '../lib/search';
import type { Todo } from '../lib/types';
import { Banner, Icon } from './components';
import { TodoRow } from './TodoRow';
import { TodoSheet } from './TodoSheet';
import { takeSearch } from './nav';

/** Today: what's overdue, what's on today and the week ahead, across every list. And search. */
export function TodayScreen() {
  const d = useData();
  const [q, setQ] = useState('');
  const [open, setOpen] = useState<Todo | 'new' | { title: string }>();
  const [filters, setFilters] = useState<Filter[]>([]);
  const [focused, setFocused] = useState(false);
  const searchBox = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (takeSearch()) searchBox.current?.focus();
  }, []);
  const today = todayKey();
  const week = addDays(today, 7);
  const lists = visibleLists(d);
  const shown = new Set(lists.map((l) => l.id));
  const open_ = liveTodos(d).filter((t) => !t.done && shown.has(t.listId));
  const sorted = (xs: Todo[]) => xs.sort((a, b) => (a.due ?? '').localeCompare(b.due ?? '') || a.order - b.order);
  const overdue = sorted(open_.filter((t) => bucket(t.due) === 'overdue'));
  const now = sorted(open_.filter((t) => bucket(t.due) === 'today'));
  const soon = sorted(open_.filter((t) => t.due && dueDay(t.due) > today && dueDay(t.due) <= week));
  const words = q.trim().toLowerCase();
  const searching = !!words || filters.length > 0;
  const found = searching ? search(d, q, filters) : [];
  const firstList = lists.find((l) => l.kind !== 'shopping') ?? lists[0];
  const flip = (f: Filter) => setFilters((xs) => (xs.includes(f) ? xs.filter((x) => x !== f) : [...xs, f]));
  const byDay = new Map<string, Todo[]>();
  for (const t of soon) byDay.set(dueDay(t.due!), [...(byDay.get(dueDay(t.due!)) ?? []), t]);

  return (
    <div className="page">
      <Banner
        title="Today"
        extra={new Date().toLocaleDateString('en-AU', { weekday: 'long', day: 'numeric', month: 'long' }).replace(',', '')}
        actions={
          firstList && (
            <button className="ibtn" aria-label="Add a to-do for today" onClick={() => setOpen('new')}>
              <Icon name="plus" size={22} />
            </button>
          )
        }
      />
      <main className="scroll">
        <div className="body">
          <div className="quick">
            <Icon name="search" size={18} color="var(--muted)" />
            <label className="sr" htmlFor="search">
              Search every list
            </label>
            <input ref={searchBox} id="search" type="search" enterKeyHint="search" placeholder="Search every list" value={q} onFocus={() => setFocused(true)} onChange={(e) => setQ(e.target.value)} />
            {q && (
              <button className="ibtn plain" aria-label="Clear search" onClick={() => setQ('')}>
                <Icon name="x" size={18} />
              </button>
            )}
          </div>
          {(focused || searching) && (
            <div className="chips" role="group" aria-label="Filters">
              {FILTERS.map((f) => (
                <button key={f.id} className="chip-btn" aria-pressed={filters.includes(f.id)} onClick={() => flip(f.id)}>
                  <Icon name={f.icon} size={14} /> {f.label}
                </button>
              ))}
            </div>
          )}
          {searching ? (
            found.length ? (
              <div className="card">
                {found.slice(0, 80).map((t) => (
                  <TodoRow key={t.id} t={t} onOpen={setOpen} showList />
                ))}
              </div>
            ) : (
              <div className="empty">
                <span>{words ? `Nothing matches “${q.trim()}”${filters.length ? ' with those filters' : ''}.` : 'Nothing matches those filters.'}</span>
                {filters.length > 0 && (
                  <button className="link" onClick={() => setFilters([])}>
                    Clear filters
                  </button>
                )}
                {firstList && words && (
                  <button className="btn small" onClick={() => setOpen({ title: q.trim() })}>
                    <Icon name="plus" size={16} /> Add “{q.trim()}”
                  </button>
                )}
              </div>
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
      </main>
      {open && firstList && (
        <TodoSheet
          todo={open !== 'new' && 'id' in open ? open : undefined}
          title={open !== 'new' && !('id' in open) ? open.title : undefined}
          listId={open !== 'new' && 'id' in open ? open.listId : firstList.id}
          defaultDue={open === 'new' ? today : undefined}
          onClose={() => setOpen(undefined)}
        />
      )}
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
