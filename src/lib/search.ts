import { bucket } from './dates';
import { hasReminder } from './reminders';
import { liveLists, liveTodos } from './store';
import type { Data, Todo } from './types';

// Search across every list (not archived ones), with filters that work with or without words.

export type Filter = 'overdue' | 'dated' | 'reminder' | 'repeats' | 'shopping' | 'ha' | 'done';
export const FILTERS: { id: Filter; label: string; icon: string }[] = [
  { id: 'overdue', label: 'Overdue', icon: 'alert' },
  { id: 'dated', label: 'Has a date', icon: 'cal' },
  { id: 'reminder', label: 'Reminder', icon: 'bell' },
  { id: 'repeats', label: 'Repeats', icon: 'repeat' },
  { id: 'shopping', label: 'Shopping', icon: 'cart' },
  { id: 'ha', label: 'Home Assistant', icon: 'home' },
  { id: 'done', label: 'Done', icon: 'check' },
];

/** Lists you can see: not deleted and not archived. */
export const visibleLists = (d: Data) => liveLists(d).filter((l) => !l.archived);

export function search(d: Data, q: string, filters: Filter[]): Todo[] {
  const words = q.trim().toLowerCase();
  const lists = new Map(visibleLists(d).map((l) => [l.id, l]));
  const on = new Set(filters);
  const hits = liveTodos(d).filter((t) => {
    const l = lists.get(t.listId);
    if (!l) return false;
    if (words && !(t.title.toLowerCase().includes(words) || t.notes?.toLowerCase().includes(words))) return false;
    // Done shows only ticked ones; any other filter shows only open ones; words alone show both.
    if (on.has('done') ? !t.done : on.size > 0 && t.done) return false;
    if (on.has('overdue') && bucket(t.due) !== 'overdue') return false;
    if (on.has('dated') && !t.due) return false;
    if (on.has('reminder') && !hasReminder(t)) return false;
    if (on.has('repeats') && !t.repeat) return false;
    if (on.has('shopping') && l.kind !== 'shopping') return false;
    if (on.has('ha') && l.source !== 'ha' && !l.viaPeer) return false;
    return true;
  });
  // Open ones first, then by due date, then the newest.
  return hits.sort((a, b) => Number(!!a.done) - Number(!!b.done) || (a.due ?? '9999').localeCompare(b.due ?? '9999') || b.createdAt - a.createdAt);
}
