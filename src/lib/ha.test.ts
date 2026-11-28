import { describe, expect, it, vi } from 'vitest';

// Home Assistant's REST calls, as the app makes them, against a pretend Home Assistant that checks
// each call the way Home Assistant's to-do services do.

interface Item {
  uid: string;
  summary: string;
  status: string;
  due?: string;
  description?: string;
}
const lists: Record<string, { name: string; features: number; items: Item[] }> = {
  'todo.house': { name: 'House', features: 127, items: [{ uid: 'a1', summary: 'Mow', status: 'needs_action', due: '2026-12-01' }] },
  'todo.shopping_list': { name: 'Shopping List', features: 15, items: [] },
};
const calls: { path: string; body?: Record<string, unknown> }[] = [];
let n = 10;

function answer(method: string, path: string, body?: Record<string, unknown>): { status: number; body: string } {
  calls.push({ path, body });
  if (method === 'GET' && path === '/api/config') return { status: 200, body: JSON.stringify({ version: '2026.11.3' }) };
  if (method === 'GET' && path === '/api/states')
    return {
      status: 200,
      body: JSON.stringify([
        ...Object.entries(lists).map(([id, l]) => ({ entity_id: id, state: '1', attributes: { friendly_name: l.name, supported_features: l.features } })),
        { entity_id: 'light.kitchen', state: 'on', attributes: {} },
      ]),
    };
  const l = lists[body?.entity_id as string];
  if (!l) return { status: 400, body: JSON.stringify({ message: 'no such list' }) };
  if (path === '/api/services/todo/get_items?return_response') return { status: 200, body: JSON.stringify({ changed_states: [], service_response: { [body!.entity_id as string]: { items: l.items } } }) };
  if (path === '/api/services/todo/add_item') {
    if ((body!.due_date || body!.description) && l.features === 15) return { status: 400, body: JSON.stringify({ message: 'not supported' }) };
    l.items.push({ uid: `u${n++}`, summary: body!.item as string, status: 'needs_action', due: (body!.due_date ?? body!.due_datetime) as string | undefined, description: body!.description as string | undefined });
    return { status: 200, body: '[]' };
  }
  if (path === '/api/services/todo/update_item') {
    const it = l.items.find((i) => i.uid === body!.item);
    if (!it) return { status: 400, body: JSON.stringify({ message: 'no item' }) };
    if (typeof body!.rename === 'string') it.summary = body!.rename;
    if (typeof body!.status === 'string') it.status = body!.status;
    if ('due_date' in body!) it.due = (body!.due_date as string) ?? undefined;
    if ('due_datetime' in body!) it.due = body!.due_datetime as string;
    return { status: 200, body: '[]' };
  }
  if (path === '/api/services/todo/remove_item') {
    if (!Array.isArray(body!.item)) return { status: 400, body: '{}' };
    l.items = l.items.filter((i) => !(body!.item as string[]).includes(i.uid));
    return { status: 200, body: '[]' };
  }
  return { status: 404, body: '' };
}

vi.mock('./native', () => ({
  isNative: () => false,
  Native: {
    haRequest: async (o: { method: string; path: string; body?: string }) => ({ ...answer(o.method, o.path, o.body ? JSON.parse(o.body) : undefined), via: 'home' }),
    haSetup: async () => {},
    bgConfig: async () => {},
  },
}));

const { testConnection, transport, syncNow } = await import('./ha');
const { addTodo, getData, load, emptyData, editTodo } = await import('./store');

describe('Home Assistant over its REST API', () => {
  it('connects and finds only the to-do lists', async () => {
    const r = await testConnection('http://ha.local:8123', '', 'x'.repeat(40));
    expect(r.version).toBe('2026.11.3');
    expect(r.entities.map((e) => e.entityId)).toEqual(['todo.house', 'todo.shopping_list']);
  });

  it('a full round from the app: in, out, ticked, removed', async () => {
    load({ ...emptyData(), setupDone: true, ha: { enabled: true, home: 'http://ha.local:8123', away: '', syncAll: true, picked: [] } });
    await syncNow(true);
    const house = getData().todos.find((t) => t.title === 'Mow')!;
    expect(house).toMatchObject({ listId: 'ha:todo.house', due: '2026-12-01', haUid: 'a1' });
    expect(getData().lists.find((l) => l.id === 'ha:todo.shopping_list')?.kind).toBe('shopping');

    addTodo('ha:todo.house', { title: 'Bins out', due: '2026-12-02T19:00', notes: 'Recycling' });
    addTodo('ha:todo.shopping_list', { title: 'Milk', due: '2026-12-02' });
    editTodo(house.id, { done: true });
    await syncNow(true);
    expect(lists['todo.house'].items.find((i) => i.summary === 'Bins out')).toMatchObject({ due: '2026-12-02T19:00:00+10:00', description: 'Recycling' });
    expect(lists['todo.house'].items.find((i) => i.uid === 'a1')?.status).toBe('completed');
    // The shopping list can't keep dates: only the words went.
    const addMilk = calls.find((c) => c.path.endsWith('add_item') && c.body?.item === 'Milk')!;
    expect(addMilk.body).toEqual({ entity_id: 'todo.shopping_list', item: 'Milk' });
    expect(getData().todos.every((t) => !t.dirty)).toBe(true);

    // Cleared the date here: Home Assistant's goes too.
    const bins = getData().todos.find((t) => t.title === 'Bins out')!;
    editTodo(bins.id, { due: undefined });
    await syncNow(true);
    expect(calls.filter((c) => c.path.endsWith('update_item')).at(-1)?.body).toMatchObject({ item: bins.haUid, due_date: null });
    expect(lists['todo.house'].items.find((i) => i.summary === 'Bins out')?.due).toBeUndefined();
  });

  it('transport removes with a list of ids', async () => {
    await transport().remove('todo.house', ['a1']);
    expect(lists['todo.house'].items.some((i) => i.uid === 'a1')).toBe(false);
  });
});
