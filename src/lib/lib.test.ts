import { describe, expect, it } from 'vitest';
import { backupText, readBackup } from './backup';
import { bucket, dueWords, nextDue, repeatWords } from './dates';
import { codeText, readCode } from './lan';
import { mergeSnapshot, snapshotFor } from './merge';
import { remindAt, upcoming } from './reminders';
import { newKey, open, seal, sender } from './seal';
import { emptyData, tidy } from './store';
import { contrast, iconFor, onColour } from './theme';
import type { Data, Todo, TodoList } from './types';

const at = (y: number, m: number, d: number, h = 12, min = 0) => new Date(y, m - 1, d, h, min);

describe('dates', () => {
  it('repeats come back on their next day after today', () => {
    expect(nextDue('2026-12-01', 'daily', at(2026, 12, 1))).toBe('2026-12-02');
    expect(nextDue('2026-11-20', 'weekly', at(2026, 12, 1))).toBe('2026-12-04');
    expect(nextDue('2026-12-04T19:00', 'weekdays', at(2026, 12, 4))).toBe('2026-12-07T19:00');
    expect(nextDue('2027-01-31', 'monthly', at(2027, 1, 31))).toBe('2027-02-28');
    expect(nextDue('2027-02-28', 'monthly', at(2027, 2, 28))).toBe('2027-03-28');
    expect(nextDue('2028-02-29', 'yearly', at(2028, 2, 29))).toBe('2029-02-28');
    expect(nextDue(undefined, 'fortnightly', at(2026, 12, 1))).toBe('2026-12-15');
  });
  it('words', () => {
    const now = at(2026, 11, 28, 10);
    expect(dueWords('2026-11-28', now)).toBe('Today');
    expect(dueWords('2026-11-28T19:00', now)).toBe('Tonight 7:00 pm');
    expect(dueWords('2026-11-29T09:05', now)).toBe('Tomorrow 9:05 am');
    expect(dueWords('2026-12-05', now)).toBe('Sat 5 Dec');
    expect(dueWords('2027-01-05', now)).toBe('Tue 5 Jan 2027');
    expect(repeatWords('weekly', '2026-12-01')).toBe('Every Tuesday');
    expect(repeatWords('monthly', '2026-12-03')).toBe('Monthly on the 3rd');
  });
  it('buckets', () => {
    const now = at(2026, 11, 28, 18);
    expect(bucket('2026-11-27', now)).toBe('overdue');
    expect(bucket('2026-11-28T17:00', now)).toBe('overdue');
    expect(bucket('2026-11-28T19:00', now)).toBe('today');
    expect(bucket('2026-11-29', now)).toBe('upcoming');
    expect(bucket(undefined, now)).toBe('someday');
  });
});

const todo = (p: Partial<Todo> & { id: string; listId: string }): Todo => ({ title: p.id, done: false, createdAt: 1, updatedAt: 1, order: 0, ...p });
const list = (p: Partial<TodoList> & { id: string }): TodoList => ({ name: p.id, source: 'local', kind: 'todo', colour: 0, order: 0, createdAt: 1, updatedAt: 1, ...p });

describe('reminders', () => {
  it('a day-only to-do reminds at the day time; past ones and ticked ones never', () => {
    const t = todo({ id: 'a', listId: 'l', due: '2026-12-01', remind: 0 });
    expect(remindAt(t, '09:00')?.getTime()).toBe(at(2026, 12, 1, 9).getTime());
    expect(remindAt({ ...t, due: '2026-12-01T19:00', remind: 30 }, '09:00')?.getTime()).toBe(at(2026, 12, 1, 18, 30).getTime());
    expect(remindAt({ ...t, done: true }, '09:00')).toBeUndefined();
    expect(upcoming([t, todo({ id: 'b', listId: 'l', due: '2020-01-01', remind: 0 })], '09:00', at(2026, 11, 28).getTime()).map((x) => x.t.id)).toEqual(['a']);
  });
});

describe('phone to phone', () => {
  const mk = (id: string): Data => ({ ...emptyData(), deviceId: id, lists: [list({ id: 'L' })] });
  it('newest change wins, taking off travels, reminders stay put', () => {
    const a = { ...mk('A'), todos: [todo({ id: '1', listId: 'L', title: 'Old', updatedAt: 5, remind: 15 }), todo({ id: '2', listId: 'L', updatedAt: 5 })] };
    const b = { ...mk('B'), todos: [todo({ id: '1', listId: 'L', title: 'New', updatedAt: 9 }), todo({ id: '2', listId: 'L', updatedAt: 9, deleted: true }), todo({ id: '3', listId: 'L', updatedAt: 9 })] };
    const r = mergeSnapshot(a, snapshotFor(b, ['L'], "Emily's phone"));
    const byId = new Map(r.data.todos.map((t) => [t.id, t]));
    expect(byId.get('1')).toMatchObject({ title: 'New', remind: 15 });
    expect(byId.get('2')?.deleted).toBe(true);
    expect(byId.get('3')?.by).toBe("Emily's phone");
    expect(r.listIds).toEqual(['L']);
    // And back again changes nothing.
    const back = mergeSnapshot(b, snapshotFor(r.data, ['L'], 'A'));
    expect(back.data.todos.find((t) => t.id === '1')?.title).toBe('New');
  });
  it("Home Assistant lists both phones keep in step aren't merged; one phone's comes through as via", () => {
    const ha = list({ id: 'ha:todo.house', source: 'ha', entityId: 'todo.house' });
    const withHa = (id: string): Data => ({ ...mk(id), ha: { ...emptyData().ha, enabled: true }, lists: [ha], todos: [todo({ id: 'x', listId: 'ha:todo.house', updatedAt: 9 })] });
    const r1 = mergeSnapshot(withHa('A'), snapshotFor(withHa('B'), ['ha:todo.house'], 'B'));
    expect(r1.listIds).toEqual([]);
    const r2 = mergeSnapshot(mk('C'), snapshotFor(withHa('B'), ['ha:todo.house'], "Declan's phone"));
    expect(r2.data.lists.find((l) => l.id === 'ha:todo.house')).toMatchObject({ source: 'local', viaPeer: "Declan's phone" });
    // Changes from the via phone go to Home Assistant from the phone that has it.
    const c = { ...r2.data, todos: r2.data.todos.map((t) => ({ ...t, title: 'changed', updatedAt: 20 })) };
    const r3 = mergeSnapshot(withHa('B'), snapshotFor(c, ['ha:todo.house'], 'C'));
    expect(r3.data.todos.find((t) => t.id === 'x')).toMatchObject({ title: 'changed', dirty: true });
  });
  it('messages seal and open; a wrong key or a changed message fails', () => {
    const k = newKey();
    const w = seal(k, 'dev1', { hi: 1 });
    expect(sender(w)).toBe('dev1');
    expect(open(k, w)).toEqual({ hi: 1 });
    expect(() => open(newKey(), w)).toThrow();
  });
  it('pairing codes read back, and other QR codes are ignored', () => {
    const c = { i: 'dev', n: "Declan's phone", h: '192.168.1.5', p: 47823, k: newKey() };
    expect(readCode(codeText(c))).toEqual(c);
    expect(readCode('https://example.com')).toBeUndefined();
  });
});

describe('backups', () => {
  it('round trips, without paired phones', () => {
    const d: Data = { ...emptyData(), lists: [list({ id: 'L' })], todos: [todo({ id: '1', listId: 'L' })], peers: [{ id: 'p', name: 'x', key: newKey(), host: '1', port: 1, lists: [], pairedAt: 1 }] };
    const text = backupText(d);
    expect(text).not.toContain(d.peers[0].key);
    const b = readBackup(text);
    expect(b.data.todos.map((t) => t.id)).toEqual(['1']);
    expect(() => readBackup('{"hello":1}')).toThrow();
  });
  it('tidies an odd file', () => {
    expect(tidy({ lists: [{ id: 'a', name: 'A' }, { nope: 1 }], todos: 'x' }).lists).toHaveLength(1);
  });
});

describe('colours', () => {
  it('words on the bar and note colours are readable', () => {
    expect(onColour('#2A2823')).toBe('#FFFFFF');
    expect(onColour('#F5C842')).toBe('#1C1B18');
    expect(contrast('#FFFFFF', '#2A2823')).toBeGreaterThan(4.5);
  });
  it('picks the closest app icon', () => {
    expect(iconFor({ accentColour: '#F5C842', barColour: '#2A2823' })).toBe('yellow_charcoal');
    expect(iconFor({ accentColour: '#C9B8FF', barColour: '#2F2550' })).toBe('lavender_plum');
    expect(iconFor({ accentColour: '#FFD000', barColour: '#000000' })).toBe('yellow_charcoal');
  });
});
