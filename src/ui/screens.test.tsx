// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { addList, addTodo, emptyData, getData, load } from '../lib/store';
import type { Data } from '../lib/types';
import { App } from './App';
import { goTab, openSettings, pop, type SettingsPage } from './nav';

// Every screen renders and the main flows work, without a phone (the browser stand-ins answer).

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

const render = () => act(() => root.render(<App />));
const text = () => el.textContent ?? '';
function click(label: string | RegExp) {
  const b = [...el.querySelectorAll('button, a, label')].find((x) => (typeof label === 'string' ? x.textContent?.trim() === label || x.getAttribute('aria-label') === label : label.test(x.textContent ?? '')));
  if (!b) throw new Error(`no button "${label}" in: ${text().slice(0, 300)}`);
  act(() => (b as HTMLElement).click());
}
function type(input: HTMLInputElement | HTMLTextAreaElement, value: string) {
  const set = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value')!.set!;
  act(() => {
    set.call(input, value);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  });
}

const ready = (): Data => ({ ...emptyData(), setupDone: true, agreedAt: 1, settings: { ...emptyData().settings, name: 'Declan' } });

describe('first open', () => {
  it('goes Welcome → agreement → name → look → Home Assistant? → lists', () => {
    load(emptyData());
    render();
    expect(text()).toContain('Welcome to');
    click('Set up');
    expect(text()).toContain('Your lists stay on your phone');
    click('I agree');
    type(el.querySelector('input')!, 'Declan');
    click('Next');
    expect(text()).toContain('Sticky notes');
    click(/^Planner/);
    expect(getData().settings.look).toBe('planner');
    expect(getData().settings.barColour).toBe('#2F2550');
    click(/^Sticky notes/);
    click('Next');
    expect(text()).toContain('Sync with Home Assistant?');
    click('No, start my own lists');
    expect(getData().setupDone).toBe(true);
    expect(text()).toContain('Declan');
    expect(text()).toContain('No lists yet');
  });
  it('Yes, link Home Assistant opens the link screen', () => {
    load(emptyData());
    render();
    click('Set up');
    click('I agree');
    click('Skip');
    click('Next');
    click(/Yes, link Home Assistant/);
    expect(text()).toContain('Long-lived access token');
    click('Connect');
    expect(text()).toContain('Type Home Assistant’s address');
  });
});

describe('lists and to-dos', () => {
  it('makes a list, adds to-dos, ticks one off and undoes it', () => {
    load(ready());
    render();
    click('New list');
    type(el.querySelector('.sheet input')!, 'House');
    click('Make list');
    expect(el.querySelector<HTMLInputElement>('#quick-add')?.placeholder).toBe('Add a to-do to House');
    const quick = el.querySelector<HTMLInputElement>('#quick-add')!;
    type(quick, 'Mow the lawn');
    act(() => quick.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
    expect(text()).toContain('Mow the lawn');
    click('Tick off Mow the lawn');
    expect(getData().todos[0].done).toBe(true);
    click('Undo');
    expect(getData().todos[0].done).toBe(false);
  });

  it('the to-do sheet saves a date, reminder and repeat; ticking a repeat moves it on', () => {
    const d = ready();
    load(d);
    const l = addList('House');
    addTodo(l.id, { title: 'Bins out' });
    render();
    click(/^HA|Phone/); // the sticky note
    click(/^Bins out/);
    expect(text()).toContain('Edit to-do');
    click('Today');
    click('Every week');
    click(/^On the day/);
    click('Save');
    const t = getData().todos[0];
    expect(t.repeat).toBe('weekly');
    expect(t.remind).toBe(0);
    expect(t.due).toBeTruthy();
    click('Tick off Bins out');
    expect(getData().todos[0].done).toBe(false);
    expect(getData().todos[0].due! > t.due!).toBe(true);
  });

  it('shopping lists bring the Shopping tab, and commas add several', () => {
    load(ready());
    addList('Groceries', 'shopping');
    render();
    click('Shopping');
    click(/Groceries/);
    const quick = el.querySelector<HTMLInputElement>('#quick-add')!;
    type(quick, 'milk, bread, eggs');
    act(() => quick.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
    expect(getData().todos.map((t) => t.title).sort()).toEqual(['bread', 'eggs', 'milk']);
  });

  it('Today shows due ones across lists and searches', () => {
    load(ready());
    const a = addList('House');
    const b = addList('Emily');
    const today = new Date();
    const key = `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}-${String(today.getDate()).padStart(2, '0')}`;
    addTodo(a.id, { title: 'Aircon filters', due: key });
    addTodo(b.id, { title: 'Ring Mum' });
    render();
    click('Today');
    expect(text()).toContain('Aircon filters');
    expect(text()).not.toContain('Ring Mum');
    type(el.querySelector<HTMLInputElement>('#search')!, 'mum');
    expect(text()).toContain('Ring Mum');
  });

  it('the Planner look shows cards', () => {
    const d = ready();
    load({ ...d, settings: { ...d.settings, look: 'planner' } });
    addList('Declan');
    render();
    expect(el.querySelector('.pcard')).toBeTruthy();
    expect(el.querySelector('.note')).toBeFalsy();
  });
});

describe('0.2.0', () => {
  it('shopping lists show as notes (even one), and lists have no Change button', () => {
    load(ready());
    addList('Groceries', 'shopping');
    render();
    click('Shopping');
    expect(el.querySelector('#quick-add')).toBeFalsy();
    expect(el.querySelectorAll('.note').length).toBe(1);
    addList('Hardware', 'shopping');
    act(() => goTab('lists'));
    click('Shopping');
    expect(el.querySelectorAll('.note').length).toBe(2);
    click(/^Shopping.*Hardware|Hardware, 0 to do/);
    expect(el.querySelector('#quick-add')?.getAttribute('placeholder')).toBe('Add to Hardware');
    expect(text()).not.toContain('Change');
  });
  it('no yellow line under titles; Today shows the date beside it', () => {
    load(ready());
    render();
    expect(el.querySelector('.banner .sub')).toBeFalsy();
    click('Today');
    expect(el.querySelector('.banner h1')?.textContent).toMatch(/^Today – \w+day \d+ \w+$/);
  });
  it('settings search finds pages by other words', () => {
    load(ready());
    render();
    click('Settings');
    type(el.querySelector<HTMLInputElement>('.search-bar input')!, 'onedrive');
    expect(text()).toContain('Backups');
    expect(text()).not.toContain('Your name');
    expect(el.querySelector('.banner')?.textContent).not.toContain('0.');
  });
  it('the first screen says Accessibility and its sheet has every option', () => {
    load(emptyData());
    render();
    click('Accessibility');
    for (const x of ['Largest', 'Bold text', 'High contrast', 'Easier reading spacing', 'Underline links', 'Bigger buttons', 'Less motion', 'Messages stay longer']) expect(text()).toContain(x);
  });
  it('the agreement link opens the full policy in the app', () => {
    load(emptyData());
    render();
    click('Set up');
    click(/Read the full agreement/);
    expect(text()).toContain('Privacy policy');
    expect(text()).toContain('No warranty');
  });
  it('a to-do can remind at a set time the day before', () => {
    load(ready());
    const l = addList('House');
    addTodo(l.id, { title: 'Bins out' });
    render();
    click(/Phone/);
    click(/^Bins out/);
    click('Tomorrow');
    click('At a set time');
    click('The day before');
    type(el.querySelector<HTMLInputElement>('input[aria-label="Reminder time"]')!, '18:00');
    click('Save');
    expect(getData().todos[0]).toMatchObject({ remindTime: '18:00', remindDays: 1, remind: undefined });
  });
  it('closing a changed to-do asks first', () => {
    load(ready());
    const l = addList('House');
    addTodo(l.id, { title: 'Bins out' });
    render();
    click(/Phone/);
    click(/^Bins out/);
    type(el.querySelector<HTMLInputElement>('#todo-title')!, 'Bins out tonight');
    click('Close');
    expect(text()).toContain('Save your changes?');
    click('Leave without saving');
    expect(getData().todos[0].title).toBe('Bins out');
  });
});

describe('settings', () => {
  it('every page opens', () => {
    load(ready());
    render();
    click('Settings');
    expect(text()).toContain('Home Assistant');
    const pages: SettingsPage[] = ['you', 'look', 'notifications', 'ha-link', 'devices', 'data', 'accessibility', 'privacy', 'help', 'about', 'advanced'];
    for (const p of pages) {
      act(() => openSettings(p));
      expect(el.querySelector('.banner h1')?.textContent).toBeTruthy();
      act(() => pop());
    }
  });
  it('colours change straight away', () => {
    load(ready());
    render();
    click('Settings');
    click(/^Look and colours/);
    click('Lavender');
    expect(getData().settings.accentColour).toBe('#C9B8FF');
    expect(document.documentElement.style.getPropertyValue('--accent')).toBe('#C9B8FF');
    click('Dark');
    expect(document.documentElement.style.getPropertyValue('--ground')).toBe('#000000');
  });
});
