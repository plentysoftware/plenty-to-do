// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { backgroundConfig, bgPrint } from '../lib/ha';
import { addList, emptyData, getData, load, tidy, update } from '../lib/store';
import type { Data } from '../lib/types';
import { App } from './App';
import { goTab, openSettings, useNav } from './nav';
import { openFrom, openListFromNotification } from './openFrom';

// 0.3.1: two notification switches, quieter "someone changed a list" notifications, and tapping
// a notification opens its list.

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
beforeAll(() => {
  window.matchMedia = ((q: string) => ({ matches: false, media: q, addEventListener() {}, removeEventListener() {} })) as unknown as typeof window.matchMedia;
});
let root: Root;
let el: HTMLDivElement;
beforeEach(() => {
  el = document.createElement('div');
  document.body.appendChild(el);
  root = createRoot(el);
});
afterEach(() => {
  act(() => root.unmount());
  el.remove();
  while (getData().todos.length || getData().lists.length) load(emptyData());
  goTab('lists');
});
const ready = (): Data => ({ ...emptyData(), setupDone: true, agreedAt: 1 });
const text = () => el.textContent ?? '';
let navNow: ReturnType<typeof useNav>;
function Spy() {
  navNow = useNav();
  return null;
}

describe('settings', () => {
  it('both switches start on', () => {
    expect(emptyData().settings.notifyChanges).toBe(true);
    expect(emptyData().settings.notifyNewLists).toBe(true);
  });
  it("0.3.0's switch turned off carries over as changes off", () => {
    const old = { ...ready(), settings: { ...emptyData().settings, notifyOthers: false } as unknown as Data['settings'] };
    delete (old.settings as Partial<Data['settings']>).notifyChanges;
    const s = tidy(old).settings;
    expect(s.notifyChanges).toBe(false);
    expect(s.notifyNewLists).toBe(true);
    expect('notifyOthers' in s).toBe(false);
  });
  it('Notifications shows both switches when Home Assistant is linked', () => {
    load({ ...ready(), ha: { ...emptyData().ha, enabled: true } });
    act(() => root.render(<App />));
    act(() => openSettings('notifications'));
    expect(text()).toContain('When someone changes a list');
    expect(text()).toContain('When a new list turns up');
  });
});

describe('what the background check is told', () => {
  it('each Home Assistant item as this phone has it, leaving out unsent changes and local lists', () => {
    load(ready());
    update(
      (d) => ({
        ...d,
        ha: { ...d.ha, enabled: true, syncAll: true },
        lists: [{ id: 'ha:todo.shopping', name: 'Shopping list', source: 'ha', entityId: 'todo.shopping', haFeatures: 15, kind: 'shopping', colour: 0, order: 0, createdAt: 1, updatedAt: 1 }],
        todos: [
          { id: 'a', listId: 'ha:todo.shopping', title: '  Bread   rolls ', done: false, haUid: 'u1', order: 0, createdAt: 1, updatedAt: 1, due: '2026-12-01' },
          { id: 'b', listId: 'ha:todo.shopping', title: 'Milk', done: true, haUid: 'u2', order: 1, createdAt: 1, updatedAt: 1 },
          { id: 'c', listId: 'ha:todo.shopping', title: 'Typed offline', done: false, haUid: 'u3', dirty: true, order: 2, createdAt: 1, updatedAt: 1 },
        ],
      }),
      'sync',
    );
    addList('Mine');
    const c = backgroundConfig(getData(), ['todo.shopping', 'todo.garage'], 42);
    expect(c).toMatchObject({ enabled: true, changes: true, newLists: true, syncAll: true, at: 42, entities: ['todo.shopping', 'todo.garage'] });
    expect(c.lists).toHaveLength(1);
    const l = c.lists[0];
    expect(l).toMatchObject({ entityId: 'todo.shopping', id: 'ha:todo.shopping', name: 'Shopping list', dueOk: false, notesOk: false });
    // No due date on a list that can't keep one; words tidied like Home Assistant's.
    expect(l.items).toEqual({ u1: bgPrint('needs_action', 'Bread rolls'), u2: bgPrint('completed', 'Milk') });
  });
  it('prints the same way the Java side does', () => {
    expect(bgPrint('needs_action', ' Mow  the lawn ', '2026-12-05T08:00', ' Front\nand back ')).toBe('needs_action\u0001Mow the lawn\u00012026-12-05\u0001Front and back');
  });
});

describe('tapping a notification', () => {
  it('opens the list in the tab it lives in', () => {
    load(ready());
    const s = addList('Groceries', 'shopping');
    act(() => root.render(<Spy />));
    act(() => openListFromNotification(s.id));
    expect(navNow.tab).toBe('shopping');
    expect(navNow.stack).toEqual([{ p: 'list', id: s.id }]);
  });
  it('a list that has only just turned up opens as soon as it arrives', () => {
    load(ready());
    act(() => root.render(<Spy />));
    act(() => openFrom('list:ha:todo.garage'));
    expect(navNow.tab).toBe('lists');
    expect(navNow.stack).toEqual([]);
    act(() =>
      update(
        (d) => ({ ...d, lists: [...d.lists, { id: 'ha:todo.garage', name: 'Garage', source: 'ha', entityId: 'todo.garage', kind: 'todo', colour: 0, order: 0, createdAt: 1, updatedAt: 1 }] }),
        'sync',
      ),
    );
    expect(navNow.stack).toEqual([{ p: 'list', id: 'ha:todo.garage' }]);
  });
  it('can open a settings page', () => {
    load(ready());
    act(() => root.render(<Spy />));
    act(() => openFrom('page:ha'));
    expect(navNow.tab).toBe('settings');
    expect(navNow.stack).toEqual([{ p: 'settings', s: 'ha' }]);
  });
});
