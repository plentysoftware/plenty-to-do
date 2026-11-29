// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { mergeSnapshot } from '../lib/merge';
import { search } from '../lib/search';
import { addList, addTodo, archivedLists, arrangeLists, emptyData, getData, load, setArchived, setPinned, setSettings, shoppingLists, sortLists, todoLists, toggleDone } from '../lib/store';
import type { Data } from '../lib/types';
import { App } from './App';
import { goTab, openSettings } from './nav';

// 0.3.0: shopping only in Shopping, pins, sorting, hold to arrange, selecting several, the
// archive, your own order of to-dos, Today's filters, and no "From Home Assistant" lines.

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
  vi.useRealTimers();
  while (getData().todos.length || getData().lists.length) load(emptyData());
  goTab('lists');
});

const render = () => act(() => root.render(<App />));
const text = () => el.textContent ?? '';
const names = () => [...el.querySelectorAll('.note .name, .pcard-name')].map((x) => x.textContent);
function click(label: string | RegExp) {
  const b = [...el.querySelectorAll('button, a, label')].find((x) => (typeof label === 'string' ? x.textContent?.trim() === label || x.getAttribute('aria-label') === label : label.test(x.textContent ?? '')));
  if (!b) throw new Error(`no button "${label}" in: ${text().slice(0, 300)}`);
  act(() => (b as HTMLElement).click());
}
function hold(target: Element) {
  vi.useFakeTimers();
  act(() => {
    target.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true, button: 0, clientX: 10, clientY: 10 }));
  });
  act(() => vi.advanceTimersByTime(600));
  act(() => {
    target.dispatchEvent(new MouseEvent('pointerup', { bubbles: true, button: 0, clientX: 10, clientY: 10 }));
  });
  vi.useRealTimers();
}
const ready = (): Data => ({ ...emptyData(), setupDone: true, agreedAt: 1, settings: { ...emptyData().settings, name: 'Declan' } });
const ids = (xs: { name: string }[]) => xs.map((x) => x.name);

describe('the data', () => {
  it('sorts notes: pinned first, then custom, A–Z, Z–A, due, most to do', () => {
    load(ready());
    const b = addList('Bravo');
    const a = addList('alpha');
    const c = addList('Charlie');
    addTodo(c.id, { title: 'soon', due: '2026-01-01' });
    addTodo(a.id, { title: 'one' });
    addTodo(a.id, { title: 'two' });
    const lists = () => todoLists(getData());
    expect(ids(sortLists(lists(), getData()))).toEqual(['Bravo', 'alpha', 'Charlie']);
    setSettings({ listSort: 'az' });
    expect(ids(sortLists(lists(), getData()))).toEqual(['alpha', 'Bravo', 'Charlie']);
    setSettings({ listSort: 'za' });
    expect(ids(sortLists(lists(), getData()))).toEqual(['Charlie', 'Bravo', 'alpha']);
    setSettings({ listSort: 'due' });
    expect(ids(sortLists(lists(), getData()))[0]).toBe('Charlie');
    setSettings({ listSort: 'count' });
    expect(ids(sortLists(lists(), getData()))[0]).toBe('alpha');
    setPinned([b.id], true);
    expect(ids(sortLists(lists(), getData()))[0]).toBe('Bravo');
    setSettings({ listSort: 'custom' });
    arrangeLists([c.id, a.id, b.id]);
    expect(ids(sortLists(lists(), getData()))).toEqual(['Bravo', 'Charlie', 'alpha']);
  });

  it('shopping lists are only shopping; archived ones are in neither, and archiving unpins', () => {
    load(ready());
    const h = addList('House');
    addList('Groceries', 'shopping');
    expect(ids(todoLists(getData()))).toEqual(['House']);
    expect(ids(shoppingLists(getData()))).toEqual(['Groceries']);
    setPinned([h.id], true);
    setArchived([h.id], true);
    expect(todoLists(getData())).toHaveLength(0);
    expect(archivedLists(getData())[0].pinned).toBeUndefined();
    setArchived([h.id], false);
    expect(ids(todoLists(getData()))).toEqual(['House']);
  });

  it('pins, the archive and your own order stay on this phone when another phone sends a list', () => {
    load(ready());
    const h = addList('House');
    setPinned([h.id], true);
    setArchived([h.id], true);
    const mine = getData().lists[0];
    const theirs = { ...mine, name: 'Our house', pinned: undefined, archived: undefined, order: 9, updatedAt: mine.updatedAt + 1000 };
    const { data } = mergeSnapshot(getData(), { deviceId: 'other', lists: [theirs], todos: [] } as never);
    const l = data.lists.find((x) => x.id === h.id)!;
    expect(l.name).toBe('Our house');
    expect(l.archived).toBe(true);
    expect(l.order).toBe(mine.order);
  });

  it('new to-dos go at the top or the bottom', () => {
    load(ready());
    const l = addList('House');
    const a = addTodo(l.id, { title: 'a' });
    const b = addTodo(l.id, { title: 'b' });
    expect(b.order).toBeLessThan(a.order);
    setSettings({ newItemsAt: 'bottom' });
    const c = addTodo(l.id, { title: 'c' });
    expect(c.order).toBeGreaterThan(a.order);
  });

  it('search filters work with and without words, and skip archived lists', () => {
    load(ready());
    const h = addList('House');
    const s = addList('Groceries', 'shopping');
    const old = addList('Old');
    addTodo(h.id, { title: 'Mow lawn', due: '2020-01-01' });
    addTodo(h.id, { title: 'Weed garden' });
    addTodo(s.id, { title: 'Milk' });
    addTodo(old.id, { title: 'Mow the old lawn' });
    setArchived([old.id], true);
    const d = () => getData();
    expect(search(d(), 'mow', []).map((t) => t.title)).toEqual(['Mow lawn']);
    expect(search(d(), '', ['overdue']).map((t) => t.title)).toEqual(['Mow lawn']);
    expect(search(d(), '', ['shopping']).map((t) => t.title)).toEqual(['Milk']);
    toggleDone(getData().todos.find((t) => t.title === 'Weed garden')!.id);
    expect(search(d(), '', ['done']).map((t) => t.title)).toEqual(['Weed garden']);
    expect(search(d(), 'weed', []).map((t) => t.title)).toEqual(['Weed garden']);
    expect(search(d(), 'weed', ['dated'])).toHaveLength(0);
  });
});

describe('the screens', () => {
  it('Lists has no shopping lists, and one shopping list is still a note in Shopping', () => {
    load(ready());
    addList('House');
    addList('Groceries', 'shopping');
    render();
    expect(names()).toEqual(['House']);
    click('Shopping');
    expect(names()).toEqual(['Groceries']);
    expect(el.querySelector('#quick-add')).toBeFalsy();
  });

  it('the pin puts a note at the top, and is a proper toggle', () => {
    load(ready());
    addList('House');
    addList('Emily');
    render();
    expect(names()).toEqual(['House', 'Emily']);
    click('Pin Emily');
    expect(names()).toEqual(['Emily', 'House']);
    const pin = el.querySelector('[aria-label="Unpin Emily"]')!;
    expect(pin.getAttribute('aria-pressed')).toBe('true');
    click('Unpin Emily');
    expect(names()).toEqual(['House', 'Emily']);
  });

  it('the sort button sorts A to Z, then Z to A on a second tap, and switches to list view', () => {
    load(ready());
    addList('Bravo');
    addList('Alpha');
    render();
    click('Sort and view');
    click(/^A to Z/);
    expect(getData().settings.listSort).toBe('az');
    click(/^A to Z/);
    expect(getData().settings.listSort).toBe('za');
    click(/^\s*List\s*$/);
    expect(getData().settings.listView).toBe('list');
    click('Close');
    expect(names()).toEqual(['Bravo', 'Alpha']);
    expect(el.querySelector('.notes.list')).toBeTruthy();
  });

  it('holding a note starts arranging: arrows move it, taps select, and Archive takes them away', () => {
    load(ready());
    addList('House');
    addList('Emily');
    addList('Declan');
    setSettings({ listSort: 'az' });
    render();
    hold(el.querySelector('[data-arrange-id] .note')!);
    expect(text()).toContain('Arrange notes');
    expect(getData().settings.listSort).toBe('custom');
    expect(names()).toEqual(['Declan', 'House', 'Emily']);
    click('Move Emily earlier');
    expect(names()).toEqual(['Declan', 'Emily', 'House']);
    expect(sortLists(todoLists(getData()), getData()).map((l) => l.name)).toEqual(['Declan', 'Emily', 'House']);
    expect(text()).toContain('1 selected');
    click(/House/);
    expect(text()).toContain('2 selected');
    click('Archive the selected notes');
    expect(names()).toEqual(['Emily']);
    expect(archivedLists(getData()).map((l) => l.name).sort()).toEqual(['Declan', 'House']);
    click('Done');
    expect(text()).not.toContain('Arrange notes');
  });

  it('the archive brings a list back', () => {
    load(ready());
    const h = addList('House');
    setArchived([h.id], true);
    render();
    click('Sort and view');
    click(/Archive \(1\)/);
    click('Unarchive House');
    act(() => goTab('lists'));
    expect(names()).toEqual(['House']);
  });

  it('Home Assistant to-dos have no "From Home Assistant" line, but people still show', () => {
    load(ready());
    const l = addList('House');
    addTodo(l.id, { title: 'Mow the lawn', by: 'Home Assistant' });
    addTodo(l.id, { title: 'Take out the bins', by: 'Sam' });
    render();
    click(/^PhoneHouse/);
    expect(text()).toContain('Mow the lawn');
    expect(text()).not.toContain('From Home Assistant');
    expect(text()).toContain('Added by Sam');
  });

  it('holding a to-do switches the list to your own order and the arrows move it', () => {
    load(ready());
    const l = addList('House');
    addTodo(l.id, { title: 'First', due: '2026-01-01' });
    addTodo(l.id, { title: 'Second', due: '2026-02-01' });
    render();
    click(/^PhoneHouse/);
    hold(el.querySelector('.arrange-row .todo-main')!);
    expect(getData().lists[0].itemSort).toBe('custom');
    expect(text()).toContain('Arrange House');
    click('Move Second up');
    const titles = [...el.querySelectorAll('.todo-title')].map((x) => x.textContent);
    expect(titles).toEqual(['Second', 'First']);
    click('Done');
    expect([...el.querySelectorAll('.todo-title')].map((x) => x.textContent)).toEqual(['Second', 'First']);
  });

  it('Today filters find things with no words typed', () => {
    load(ready());
    const l = addList('House');
    addTodo(l.id, { title: 'Overdue thing', due: '2020-01-01' });
    addTodo(l.id, { title: 'Repeating thing', repeat: 'weekly', due: '2099-01-01' });
    render();
    click('Today');
    act(() => (el.querySelector('#search') as HTMLInputElement).focus());
    click(/Repeats/);
    expect(text()).toContain('Repeating thing');
    expect(text()).not.toContain('Overdue thing');
  });

  it('Settings has Lists and to-dos, found by search too', () => {
    load(ready());
    render();
    act(() => openSettings('lists'));
    expect(text()).toContain('New to-dos go');
    click('At the bottom');
    expect(getData().settings.newItemsAt).toBe('bottom');
  });
});
