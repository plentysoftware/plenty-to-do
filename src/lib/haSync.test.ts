import { describe, expect, it } from 'vitest';
import { applyRound, dueFromHa, dueToHa, FEATURE, haListId, syncRound, type HaEntity, type HaItem, type ItemFields, type Transport } from './haSync';
import { emptyData } from './store';
import type { Data, Todo } from './types';

const ALL = FEATURE.CREATE | FEATURE.DELETE | FEATURE.UPDATE | FEATURE.MOVE | FEATURE.DUE_DATE | FEATURE.DUE_DATETIME | FEATURE.DESCRIPTION;
const SHOP = FEATURE.CREATE | FEATURE.DELETE | FEATURE.UPDATE | FEATURE.MOVE;

/** A pretend Home Assistant, with the same rules as its local to-do lists. */
class FakeHa implements Transport {
  lists = new Map<string, { name: string; features: number; items: HaItem[] }>();
  next = 1;
  calls: string[] = [];
  addList(entityId: string, name: string, features = ALL, items: Omit<HaItem, 'uid'>[] = []) {
    this.lists.set(entityId, { name, features, items: items.map((i) => ({ ...i, uid: `u${this.next++}` })) });
  }
  async entities(): Promise<HaEntity[]> {
    return [...this.lists].map(([entityId, l]) => ({ entityId, name: l.name, features: l.features }));
  }
  async items(e: string) {
    this.calls.push(`items ${e}`);
    return this.lists.get(e)!.items.map((i) => ({ ...i }));
  }
  private apply(i: HaItem, f: ItemFields) {
    if (f.summary !== undefined) i.summary = f.summary;
    if (f.status) i.status = f.status;
    if (f.due !== undefined) i.due = f.due === null ? undefined : (f.due as string);
    if (f.description !== undefined) i.description = f.description ?? undefined;
  }
  async add(e: string, f: ItemFields & { summary: string }) {
    this.calls.push(`add ${e} ${f.summary}`);
    const i: HaItem = { uid: `u${this.next++}`, summary: f.summary, status: 'needs_action' };
    this.apply(i, { ...f, status: undefined });
    this.lists.get(e)!.items.push(i);
  }
  async update(e: string, uid: string, f: ItemFields) {
    this.calls.push(`update ${e} ${uid} ${Object.keys(f).join(',')}`);
    const i = this.lists.get(e)!.items.find((x) => x.uid === uid);
    if (!i) throw new Error('no item');
    this.apply(i, f);
  }
  async remove(e: string, uids: string[]) {
    this.calls.push(`remove ${e} ${uids.join(',')}`);
    const l = this.lists.get(e)!;
    l.items = l.items.filter((i) => !uids.includes(i.uid));
  }
}

async function round(ha: FakeHa, d: Data, now = 1_000): Promise<Data> {
  const r = await syncRound(ha, d, now);
  return applyRound(d, r, now);
}
const linked = (): Data => ({ ...emptyData(), ha: { enabled: true, home: 'http://ha.local', away: '', syncAll: true, picked: [] } });
const live = (d: Data, listId: string) => d.todos.filter((t) => t.listId === listId && !t.deleted);
function addLocal(d: Data, listId: string, t: Partial<Todo> & { title: string }): Data {
  const todo: Todo = { id: `t${Math.random().toString(36).slice(2)}`, listId, done: false, createdAt: 1, updatedAt: 2, order: 0, dirty: true, ...t };
  return { ...d, todos: [...d.todos, todo] };
}

describe('Home Assistant rounds', () => {
  it('brings every list in (Sync all), with their items, due dates and notes', async () => {
    const ha = new FakeHa();
    ha.addList('todo.house', 'House', ALL, [{ summary: 'Mow the lawn', status: 'needs_action', due: '2026-11-30', description: 'Front and back' }]);
    ha.addList('todo.emily', 'Emily');
    ha.addList('todo.shopping_list', 'Shopping List', SHOP, [{ summary: 'Milk', status: 'needs_action' }]);
    const d = await round(ha, linked());
    expect(d.lists.map((l) => l.name).sort()).toEqual(['House', 'Emily', 'Shopping List']);
    expect(d.lists.find((l) => l.entityId === 'todo.shopping_list')?.kind).toBe('shopping');
    const [mow] = live(d, haListId('todo.house'));
    expect(mow).toMatchObject({ title: 'Mow the lawn', due: '2026-11-30', notes: 'Front and back', by: 'Home Assistant', haUid: 'u1' });
    expect(mow.dirty).toBeUndefined();
  });

  it('a new list in Home Assistant comes in by itself; only picked ones when Sync all is off', async () => {
    const ha = new FakeHa();
    ha.addList('todo.house', 'House');
    let d = await round(ha, linked());
    ha.addList('todo.declan', 'Declan');
    d = await round(ha, d);
    expect(d.lists.filter((l) => !l.deleted).map((l) => l.name)).toEqual(['House', 'Declan']);
    d = { ...d, ha: { ...d.ha, syncAll: false, picked: ['todo.declan'] } };
    d = await round(ha, d);
    expect(d.lists.filter((l) => !l.deleted).map((l) => l.name)).toEqual(['Declan']);
  });

  it('sends a new to-do and pairs it, so it is never added twice', async () => {
    const ha = new FakeHa();
    ha.addList('todo.house', 'House');
    let d = await round(ha, linked());
    d = addLocal(d, haListId('todo.house'), { title: 'Bins out', due: '2026-12-01T19:00', notes: 'Recycling week' });
    d = await round(ha, d);
    const items = ha.lists.get('todo.house')!.items;
    expect(items).toHaveLength(1);
    expect(items[0]).toMatchObject({ summary: 'Bins out', description: 'Recycling week' });
    expect(dueFromHa(items[0].due)).toBe('2026-12-01T19:00');
    const [t] = live(d, haListId('todo.house'));
    expect(t.haUid).toBe(items[0].uid);
    expect(t.dirty).toBeUndefined();
    ha.calls = [];
    d = await round(ha, d);
    d = await round(ha, d);
    expect(ha.calls.filter((c) => c.startsWith('add'))).toEqual([]);
    expect(live(d, haListId('todo.house'))).toHaveLength(1);
  });

  it('ticks, edits and removals go both ways', async () => {
    const ha = new FakeHa();
    ha.addList('todo.house', 'House', ALL, [
      { summary: 'A', status: 'needs_action' },
      { summary: 'B', status: 'needs_action' },
    ]);
    let d = await round(ha, linked());
    const [a, b] = live(d, haListId('todo.house')).sort((x, y) => x.title.localeCompare(y.title));
    // Ticked here, B taken off here.
    d = { ...d, todos: d.todos.map((t) => (t.id === a.id ? { ...t, done: true, dirty: true, updatedAt: 5 } : t.id === b.id ? { ...t, deleted: true, dirty: true, updatedAt: 5 } : t)) };
    d = await round(ha, d);
    expect(ha.lists.get('todo.house')!.items.map((i) => [i.summary, i.status])).toEqual([['A', 'completed']]);
    // Renamed and unticked in Home Assistant.
    ha.lists.get('todo.house')!.items[0] = { ...ha.lists.get('todo.house')!.items[0], summary: 'A2', status: 'needs_action' };
    d = await round(ha, d);
    expect(live(d, haListId('todo.house')).map((t) => [t.title, t.done])).toEqual([['A2', false]]);
    // Taken off in Home Assistant.
    ha.lists.get('todo.house')!.items = [];
    d = await round(ha, d); // held once (could be Home Assistant starting up)
    expect(live(d, haListId('todo.house'))).toHaveLength(1);
    d = await round(ha, d);
    expect(live(d, haListId('todo.house'))).toHaveLength(0);
  });

  it("this phone's change wins over Home Assistant's when both changed", async () => {
    const ha = new FakeHa();
    ha.addList('todo.house', 'House', ALL, [{ summary: 'Paint', status: 'needs_action' }]);
    let d = await round(ha, linked());
    ha.lists.get('todo.house')!.items[0].summary = 'Paint fence (HA)';
    d = { ...d, todos: d.todos.map((t) => ({ ...t, title: 'Paint fence (phone)', dirty: true, updatedAt: 9 })) };
    d = await round(ha, d);
    expect(ha.lists.get('todo.house')!.items[0].summary).toBe('Paint fence (phone)');
    expect(live(d, haListId('todo.house'))[0].title).toBe('Paint fence (phone)');
  });

  it('a repeating to-do ticked in Home Assistant comes back on its next day', async () => {
    const ha = new FakeHa();
    ha.addList('todo.house', 'House', ALL, [{ summary: 'Bins', status: 'needs_action', due: '2026-12-01' }]);
    let d = await round(ha, linked(), new Date(2026, 11, 1, 20).getTime());
    d = { ...d, todos: d.todos.map((t) => ({ ...t, repeat: 'weekly' as const })) };
    ha.lists.get('todo.house')!.items[0].status = 'completed';
    const now = new Date(2026, 11, 1, 21).getTime();
    d = await round(ha, d, now);
    const [t] = live(d, haListId('todo.house'));
    expect(t).toMatchObject({ done: false, due: '2026-12-08', dirty: true });
    d = await round(ha, d, now);
    expect(ha.lists.get('todo.house')!.items[0]).toMatchObject({ status: 'needs_action', due: '2026-12-08' });
  });

  it("doesn't send due dates or notes to a list that can't keep them, and doesn't lose them here", async () => {
    const ha = new FakeHa();
    ha.addList('todo.shopping_list', 'Shopping List', SHOP, [{ summary: 'Eggs', status: 'needs_action' }]);
    let d = await round(ha, linked());
    d = { ...d, todos: d.todos.map((t) => ({ ...t, due: '2026-12-02', notes: 'Free range', dirty: true, updatedAt: 9 })) };
    d = await round(ha, d);
    expect(ha.calls.some((c) => c.startsWith('update'))).toBe(false);
    d = await round(ha, d);
    expect(live(d, haListId('todo.shopping_list'))[0]).toMatchObject({ due: '2026-12-02', notes: 'Free range' });
  });

  it('a change on the screen during a round is kept', async () => {
    const ha = new FakeHa();
    ha.addList('todo.house', 'House', ALL, [{ summary: 'X', status: 'needs_action' }]);
    let d = await round(ha, linked());
    ha.lists.get('todo.house')!.items[0].summary = 'X from HA';
    const r = await syncRound(ha, d, 50);
    // Meanwhile, on the screen:
    d = { ...d, todos: d.todos.map((t) => ({ ...t, title: 'X typed', dirty: true, updatedAt: 40 })) };
    d = applyRound(d, r, 50);
    expect(live(d, haListId('todo.house'))[0]).toMatchObject({ title: 'X typed', dirty: true });
  });
});

describe('due dates to and from Home Assistant', () => {
  it('reads both kinds', () => {
    expect(dueFromHa('2026-12-01')).toBe('2026-12-01');
    expect(dueFromHa('2026-12-01T19:30:00+10:00')).toBe('2026-12-01T19:30');
    expect(dueFromHa('2026-12-01T09:30:00+00:00')).toBe('2026-12-01T19:30');
    expect(dueFromHa('nonsense')).toBeUndefined();
  });
  it('sends what the list keeps', () => {
    expect(dueToHa('2026-12-01', ALL)).toEqual({ due_date: '2026-12-01' });
    expect(dueToHa('2026-12-01T19:30', ALL)).toEqual({ due_datetime: '2026-12-01T19:30:00+10:00' });
    expect(dueToHa('2026-12-01T19:30', FEATURE.DUE_DATE)).toEqual({ due_date: '2026-12-01' });
  });
});
