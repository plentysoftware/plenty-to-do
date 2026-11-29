import { useState } from 'react';
import { addDays, dayWords, dueDay, dueTime, parseDay, REPEATS, timeWords, todayKey, withTime } from '../lib/dates';
import { FEATURE } from '../lib/haSync';
import { askForNotifications, exactAllowed } from '../lib/reminders';
import { addTodo, deleteTodo, editTodo, listById, liveLists, restoreTodos, setSettings, useData } from '../lib/store';
import type { Repeat, Todo } from '../lib/types';
import { Confirm, Field, Icon, Info, Sheet, showToast } from './components';

/** How a reminder is set in the sheet: off, minutes before the due time, or at a set time. */
type Remind = { kind: 'off' } | { kind: 'before'; minutes: number } | { kind: 'at'; time: string; days: number };

const remindOf = (t?: Todo): Remind =>
  t?.remindTime ? { kind: 'at', time: t.remindTime, days: t.remindDays ?? 0 } : t?.remind !== undefined ? { kind: 'before', minutes: t.remind } : { kind: 'off' };
const sameRemind = (a: Remind, b: Remind) => JSON.stringify(a) === JSON.stringify(b);

/** New to-do, or editing one: words, when, remind me, repeat, which list, notes. */
export function TodoSheet({ todo, title: startTitle, listId, defaultDue, onClose }: { todo?: Todo; title?: string; listId: string; defaultDue?: string; onClose: () => void }) {
  const d = useData();
  const lists = liveLists(d).filter((l) => !l.archived || l.id === (todo?.listId ?? listId));
  const [title, setTitle] = useState(todo?.title ?? startTitle ?? '');
  const [bad, setBad] = useState(false);
  const [list, setList] = useState(todo?.listId ?? listId);
  const [day, setDay] = useState<string | undefined>(todo?.due ? dueDay(todo.due) : defaultDue);
  const [time, setTime] = useState<string | undefined>(dueTime(todo?.due));
  const [remind, setRemind] = useState<Remind>(remindOf(todo));
  const [repeat, setRepeat] = useState<Repeat | undefined>(todo?.repeat);
  const [notes, setNotes] = useState(todo?.notes ?? '');
  const [sure, setSure] = useState(false);
  const [leave, setLeave] = useState(false);
  const target = listById(list, d);
  const shopping = target?.kind === 'shopping';
  const [more, setMore] = useState(!shopping || !!todo?.due || !!todo?.notes);

  const today = todayKey();
  // This weekend: Saturday (today, if it's already the weekend).
  const sat = (() => {
    const wd = parseDay(today).getDay();
    return addDays(today, wd === 0 ? 0 : 6 - wd);
  })();
  const quick: { label: string; day?: string }[] = [
    { label: 'No date' },
    { label: 'Today', day: today },
    { label: 'Tomorrow', day: addDays(today, 1) },
    { label: 'This weekend', day: sat },
  ];
  const before: { label: string; minutes: number }[] = time
    ? [
        { label: 'At the time', minutes: 0 },
        { label: '10 min before', minutes: 10 },
        { label: '1 hour before', minutes: 60 },
      ]
    : [{ label: `On the day, ${timeWords(d.settings.dayReminderTime)}`, minutes: 0 }];
  const haKeeps = (f: number) => target?.source !== 'ha' || ((target.haFeatures ?? 0) & f) === f;
  const haDue = haKeeps(FEATURE.DUE_DATE) || haKeeps(FEATURE.DUE_DATETIME);
  const haNotes = haKeeps(FEATURE.DESCRIPTION);

  const changed =
    title.trim() !== (todo?.title ?? startTitle ?? '').trim() ||
    list !== (todo?.listId ?? listId) ||
    (day ? withTime(day, time) : undefined) !== (todo ? todo.due : defaultDue) ||
    !sameRemind(remind, remindOf(todo)) ||
    repeat !== todo?.repeat ||
    notes.trim() !== (todo?.notes ?? '').trim();
  // Back, the X or a tap outside: asks first when something was typed or changed (like Restock).
  const close = () => (changed && title.trim() ? setLeave(true) : onClose());

  const save = async () => {
    const words = title.trim();
    if (!words) {
      setBad(true);
      return;
    }
    const due = day ? withTime(day, time) : undefined;
    const fields: Partial<Todo> & { title: string } = {
      title: words,
      due,
      remind: due && remind.kind === 'before' ? remind.minutes : undefined,
      remindTime: due && remind.kind === 'at' ? remind.time : undefined,
      remindDays: due && remind.kind === 'at' ? remind.days : undefined,
      repeat,
      notes: notes.trim() || undefined,
    };
    if (todo) {
      const was = { ...todo };
      editTodo(todo.id, { ...fields, listId: list });
      if (list !== todo.listId) showToast(`Moved to ${target?.name}`, { label: 'Undo', run: () => restoreTodos([was]) });
    } else addTodo(list, fields);
    onClose();
    if (due && remind.kind !== 'off') {
      if (!d.settings.reminders) setSettings({ reminders: true });
      const ok = await askForNotifications();
      if (!ok) showToast('Reminders need notifications. Turn them on in Settings → Notifications.');
      else if (!(await exactAllowed())) showToast('Reminders may be a few minutes late. Settings → Notifications can fix that.');
    }
  };

  return (
    <Sheet title={todo ? 'Edit to-do' : 'New to-do'} onClose={close}>
      <label className="sr" htmlFor="todo-title">
        What needs doing?
      </label>
      <input
        id="todo-title"
        className={bad ? 'input bad' : 'input'}
        style={{ fontSize: '1.0625rem', fontWeight: 600, minHeight: '3.25rem' }}
        placeholder={shopping ? 'What do you need?' : 'What needs doing?'}
        value={title}
        autoFocus={!todo}
        enterKeyHint="done"
        aria-invalid={bad}
        aria-describedby={bad ? 'title-error' : undefined}
        onChange={(e) => {
          setTitle(e.target.value);
          setBad(false);
        }}
        onKeyDown={(e) => e.key === 'Enter' && void save()}
      />
      {bad && (
        <span id="title-error" className="small due" role="alert">
          Type what needs doing first.
        </span>
      )}

      {!more ? (
        <button className="link" onClick={() => setMore(true)}>
          <Icon name="cal" size={16} /> Add a date, reminder or note
        </button>
      ) : (
        <>
          <div className="choices" role="group" aria-label="When">
            {quick.map((q) => (
              <button
                key={q.label}
                className="choice"
                aria-pressed={q.day ? day === q.day : !day}
                onClick={() => {
                  setDay(q.day);
                  if (!q.day) {
                    setTime(undefined);
                    setRemind({ kind: 'off' });
                    setRepeat(undefined);
                  }
                }}
              >
                {q.label}
              </button>
            ))}
            <label className={day && !quick.some((q) => q.day === day) ? 'choice on' : 'choice'} style={{ position: 'relative' }}>
              <Icon name="cal" size={15} />
              {day && !quick.some((q) => q.day === day) ? dayWords(day) : 'Pick a date'}
              <input type="date" aria-label="Pick a date" value={day ?? ''} onChange={(e) => setDay(e.target.value || undefined)} style={{ position: 'absolute', inset: 0, opacity: 0 }} />
            </label>
          </div>

          {day && (
            <div className="card">
              <div className="row">
                <span className="row-icon">
                  <Icon name="clock" size={19} />
                </span>
                <span className="grow">
                  <span className="label">Time</span>
                  <span className="small value">{time ? timeWords(time) : 'Any time that day'}</span>
                </span>
                {time && (
                  <button className="btn small white" onClick={() => setTime(undefined)} aria-label="Clear the time">
                    Clear
                  </button>
                )}
                <input type="time" aria-label="Time" value={time ?? ''} onChange={(e) => setTime(e.target.value || undefined)} className="input time-input" />
              </div>
              <div className="row" style={{ flexDirection: 'column', alignItems: 'stretch', gap: '0.625rem' }}>
                <span className="label" style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                  <Icon name="bell" size={19} color="var(--muted)" /> Remind me
                  <Info title="Reminders">
                    <span>Reminders go off on this phone, even with the app closed and no internet.</span>
                    <span>“At a set time” lets you pick the time yourself, on the day or the day before.</span>
                    <span>They're kept on this phone only. Other phones and Home Assistant get the to-do and its date.</span>
                  </Info>
                </span>
                <div className="choices" role="group" aria-label="Remind me">
                  <button className="choice" aria-pressed={remind.kind === 'off'} onClick={() => setRemind({ kind: 'off' })}>
                    Off
                  </button>
                  {before.map((c) => (
                    <button key={c.minutes} className="choice" aria-pressed={remind.kind === 'before' && remind.minutes === c.minutes} onClick={() => setRemind({ kind: 'before', minutes: c.minutes })}>
                      {c.label}
                    </button>
                  ))}
                  <button
                    className="choice"
                    aria-pressed={remind.kind === 'at'}
                    onClick={() => setRemind(remind.kind === 'at' ? remind : { kind: 'at', time: time ?? d.settings.dayReminderTime, days: 0 })}
                  >
                    At a set time
                  </button>
                </div>
                {remind.kind === 'at' && (
                  <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.5rem', alignItems: 'center' }}>
                    <div className="choices" role="group" aria-label="Which day">
                      <button className="choice" aria-pressed={remind.days === 0} onClick={() => setRemind({ ...remind, days: 0 })}>
                        On the day
                      </button>
                      <button className="choice" aria-pressed={remind.days === 1} onClick={() => setRemind({ ...remind, days: 1 })}>
                        The day before
                      </button>
                    </div>
                    <input type="time" aria-label="Reminder time" className="input time-input" value={remind.time} onChange={(e) => e.target.value && setRemind({ ...remind, time: e.target.value })} />
                  </div>
                )}
              </div>
              <div className="row" style={{ flexDirection: 'column', alignItems: 'stretch', gap: '0.625rem' }}>
                <span className="label" style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                  <Icon name="repeat" size={19} color="var(--muted)" /> Repeat
                  <Info title="Repeat">
                    <span>When you tick off a repeating to-do, it comes back on its next day instead of disappearing.</span>
                    <span>Repeats are kept on this phone (and phones you share the list with). Home Assistant just sees the date move on.</span>
                  </Info>
                </span>
                <div className="choices" role="group" aria-label="Repeat">
                  <button className="choice" aria-pressed={!repeat} onClick={() => setRepeat(undefined)}>
                    Never
                  </button>
                  {REPEATS.map((r) => (
                    <button key={r.id} className="choice" aria-pressed={repeat === r.id} onClick={() => setRepeat(r.id)}>
                      {r.label}
                    </button>
                  ))}
                </div>
              </div>
            </div>
          )}
          {day && !haDue && <div className="info-box">{target?.name} in Home Assistant can't keep dates, so this date stays on this phone.</div>}

          <Field label="Notes">
            <textarea className="input" value={notes} placeholder="Add a note" onChange={(e) => setNotes(e.target.value)} />
          </Field>
          {notes.trim() && !haNotes && <div className="info-box">{target?.name} in Home Assistant can't keep notes, so this note stays on this phone.</div>}
        </>
      )}

      <Field label="List">
        <select className="input" value={list} onChange={(e) => setList(e.target.value)}>
          {lists.map((l) => (
            <option key={l.id} value={l.id}>
              {l.name}
              {l.source === 'ha' ? ' (Home Assistant)' : ''}
            </option>
          ))}
        </select>
      </Field>

      <div className="btn-col">
        <button className="btn" onClick={() => void save()}>
          {todo ? 'Save' : `Add to ${target?.name ?? 'list'}`}
        </button>
        {todo && (
          <button className="btn danger" onClick={() => setSure(true)}>
            <Icon name="trash" size={18} /> Delete
          </button>
        )}
      </div>
      {sure && todo && (
        <Confirm
          title="Delete this to-do?"
          text={target?.source === 'ha' ? 'It comes off Home Assistant too.' : undefined}
          yes="Delete"
          danger
          onYes={() => {
            const was = { ...todo };
            deleteTodo(todo.id);
            showToast('Deleted', { label: 'Undo', run: () => restoreTodos([was]) });
            onClose();
          }}
          onClose={() => setSure(false)}
        />
      )}
      {leave && (
        <Confirm title="Save your changes?" yes="Save" no="Leave without saving" onYes={() => void save()} onClose={() => setLeave(false)} onNo={onClose} />
      )}
    </Sheet>
  );
}
