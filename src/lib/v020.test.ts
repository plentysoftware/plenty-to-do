import { describe, expect, it } from 'vitest';
import { backupText, importBackup, readBackup } from './backup';
import { remindAt } from './reminders';
import { emptyData, getData, load } from './store';
import { ACCENTS, BARS, contrast, readable } from './theme';
import type { Data, Todo, TodoList } from './types';

const todo = (p: Partial<Todo> & { id: string; listId: string }): Todo => ({ title: p.id, done: false, createdAt: 1, updatedAt: 1, order: 0, ...p });
const list = (p: Partial<TodoList> & { id: string }): TodoList => ({ name: p.id, source: 'local', kind: 'todo', colour: 0, order: 0, createdAt: 1, updatedAt: 1, ...p });

describe('reminders at a set time', () => {
  it('on the day or the day before, at the time picked', () => {
    const t = todo({ id: 'a', listId: 'l', due: '2026-12-05T08:00', remindTime: '18:30', remindDays: 1 });
    expect(remindAt(t, '09:00')?.toString()).toBe(new Date(2026, 11, 4, 18, 30).toString());
    expect(remindAt({ ...t, remindDays: 0, due: '2026-12-05' }, '09:00')?.toString()).toBe(new Date(2026, 11, 5, 18, 30).toString());
  });
});

describe('import and export', () => {
  const phone = (): Data => ({
    ...emptyData(),
    setupDone: true,
    lists: [list({ id: 'mine', name: 'Mine' })],
    todos: [todo({ id: 'm1', listId: 'mine' })],
    settings: { ...emptyData().settings, accentColour: '#7BCB8E', name: 'Here' },
  });
  const file = (): string => {
    const d: Data = {
      ...emptyData(),
      lists: [list({ id: 'house', name: 'House' }), list({ id: 'garden', name: 'Garden' }), list({ id: 'ha:todo.emily', name: 'Emily', source: 'ha', entityId: 'todo.emily' })],
      todos: [todo({ id: 'h1', listId: 'house', remindTime: '18:00', due: '2026-12-01' }), todo({ id: 'g1', listId: 'garden' }), todo({ id: 's1', listId: 'ha:todo.emily', haUid: 'u1' })],
      settings: { ...emptyData().settings, accentColour: '#C9B8FF', name: 'Old phone' },
      ha: { enabled: true, home: 'http://ha.local:8123', away: '', syncAll: true, picked: [] },
    };
    return backupText(d);
  };
  it('export holds only what was ticked, and never the Home Assistant token or peers', () => {
    const d = { ...phone(), ha: { enabled: true, home: 'http://x', away: '', syncAll: true, picked: [] } };
    const t = backupText(d, { lists: ['mine'], settings: false, haAddress: false });
    const b = readBackup(t);
    expect(b.data.lists.map((l) => l.id)).toEqual(['mine']);
    expect(b.parts).toEqual({ settings: false, haAddress: false });
    expect(b.data.ha.home).toBe('');
  });
  it('import goes alongside by default, with only the ticked lists', () => {
    load(phone());
    const n = importBackup(readBackup(file()), { lists: ['house'], settings: false, haAddress: false, fresh: false });
    expect(n).toBe(1);
    expect(getData().lists.filter((l) => !l.deleted).map((l) => l.name).sort()).toEqual(['House', 'Mine']);
    expect(getData().settings.accentColour).toBe('#7BCB8E');
    expect(getData().todos.find((t) => t.id === 'h1')?.remindTime).toBe('18:00');
  });
  it('a Home Assistant list comes in as the phone’s own when this phone doesn’t get it from Home Assistant', () => {
    load(phone());
    importBackup(readBackup(file()), { lists: ['ha:todo.emily'], settings: false, haAddress: true, fresh: false });
    const emily = getData().lists.find((l) => l.name === 'Emily')!;
    expect(emily.source).toBe('local');
    expect(getData().todos.find((t) => t.listId === emily.id)?.haUid).toBeUndefined();
    expect(getData().ha).toMatchObject({ enabled: false, home: 'http://ha.local:8123' });
  });
  it('start fresh clears this phone first; settings only when ticked', () => {
    load(phone());
    importBackup(readBackup(file()), { lists: ['house', 'garden'], settings: true, haAddress: false, fresh: true });
    expect(getData().lists.map((l) => l.name).sort()).toEqual(['Garden', 'House']);
    expect(getData().todos.some((t) => t.id === 'm1')).toBe(false);
    expect(getData().settings.accentColour).toBe('#C9B8FF');
  });
});

describe('contrast (WCAG 2.2 AA)', () => {
  it('every built-in colour, and odd ones of your own, end up readable', () => {
    for (const fg of [...ACCENTS.map((a) => a.hex), '#FFFF00', '#AAAAAA', '#FFFFFF', '#000000'])
      for (const bg of ['#FFFFFF', '#F6F4FA', '#000000', '#141414', ...BARS.map((b) => b.hex)]) expect(contrast(readable(fg, bg), bg)).toBeGreaterThanOrEqual(4.5);
  });
  it('leaves colours that already pass alone', () => {
    expect(readable('#1C1B18', '#FFFFFF')).toBe('#1C1B18');
  });
});
