import type { Repeat } from './types';

// Due dates are kept as this phone's own local time: "2026-12-01" for a day, "2026-12-01T19:00"
// for a day and a time. No time zones in the data; Home Assistant's are turned into local time on
// the way in (haSync.ts).

const pad = (n: number) => String(n).padStart(2, '0');

export const dayKey = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
export const todayKey = (now = new Date()) => dayKey(now);

export function addDays(day: string, n: number): string {
  const d = parseDay(day);
  d.setDate(d.getDate() + n);
  return dayKey(d);
}

/** "2026-12-01" → that day at midnight, local time. */
export function parseDay(day: string): Date {
  const [y, m, d] = day.slice(0, 10).split('-').map(Number);
  return new Date(y, (m || 1) - 1, d || 1);
}

export const hasTime = (due?: string) => !!due && due.length > 10;
export const dueDay = (due: string) => due.slice(0, 10);
export const dueTime = (due?: string) => (hasTime(due) ? due!.slice(11, 16) : undefined);

/** A due as a Date: the day at its time, or at `dayTime` ("09:00") when it has only a day. */
export function dueAt(due: string, dayTime = '00:00'): Date {
  const d = parseDay(due);
  const [h, m] = (dueTime(due) ?? dayTime).split(':').map(Number);
  d.setHours(h || 0, m || 0, 0, 0);
  return d;
}

export const isDay = (s: unknown): boolean => typeof s === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(s) && !Number.isNaN(parseDay(s).getTime());
export function isDue(s: unknown): s is string {
  if (typeof s !== 'string') return false;
  if (isDay(s)) return true;
  return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(s) && isDay(s.slice(0, 10)) && Number(s.slice(11, 13)) < 24 && Number(s.slice(14, 16)) < 60;
}

export const withTime = (day: string, time?: string) => (time ? `${dueDay(day)}T${time}` : dueDay(day));

export type Bucket = 'overdue' | 'today' | 'upcoming' | 'someday';

export function bucket(due: string | undefined, now = new Date()): Bucket {
  if (!due) return 'someday';
  const today = todayKey(now);
  const day = dueDay(due);
  if (day < today) return 'overdue';
  if (day > today) return 'upcoming';
  // Today, but its time has gone: overdue.
  if (hasTime(due) && dueAt(due).getTime() < now.getTime()) return 'overdue';
  return 'today';
}

const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** "7:00 pm" from "19:00". */
export function timeWords(t: string): string {
  const [h, m] = t.split(':').map(Number);
  const ap = h >= 12 ? 'pm' : 'am';
  const h12 = h % 12 === 0 ? 12 : h % 12;
  return `${h12}:${pad(m)} ${ap}`;
}

/** "Sat 30 Nov" (and the year when it isn't this year). */
export function dayWords(day: string, now = new Date()): string {
  const d = parseDay(day);
  const s = `${DAYS[d.getDay()]} ${d.getDate()} ${MONTHS[d.getMonth()]}`;
  return d.getFullYear() === now.getFullYear() ? s : `${s} ${d.getFullYear()}`;
}

/** "Today", "Tonight 7:00 pm", "Tomorrow 9:00 am", "Yesterday", "Sat 30 Nov". */
export function dueWords(due: string, now = new Date()): string {
  const day = dueDay(due);
  const t = dueTime(due);
  const today = todayKey(now);
  let d: string;
  if (day === today) d = t && Number(t.slice(0, 2)) >= 17 ? 'Tonight' : 'Today';
  else if (day === addDays(today, 1)) d = 'Tomorrow';
  else if (day === addDays(today, -1)) d = 'Yesterday';
  else d = dayWords(day, now);
  return t ? `${d} ${timeWords(t)}` : d;
}

export const REPEATS: { id: Repeat; label: string }[] = [
  { id: 'daily', label: 'Every day' },
  { id: 'weekdays', label: 'Every weekday' },
  { id: 'weekly', label: 'Every week' },
  { id: 'fortnightly', label: 'Every fortnight' },
  { id: 'monthly', label: 'Every month' },
  { id: 'yearly', label: 'Every year' },
];

/** "Every Tuesday", "Every month on the 3rd" and so on, for a to-do's row. */
export function repeatWords(r: Repeat, due?: string): string {
  if (!due) return REPEATS.find((x) => x.id === r)?.label ?? '';
  const d = parseDay(due);
  const long = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'][d.getDay()];
  switch (r) {
    case 'weekly':
      return `Every ${long}`;
    case 'fortnightly':
      return `Every 2nd ${long}`;
    case 'monthly':
      return `Monthly on the ${ordinal(d.getDate())}`;
    case 'yearly':
      return `Every ${d.getDate()} ${MONTHS[d.getMonth()]}`;
    default:
      return REPEATS.find((x) => x.id === r)?.label ?? '';
  }
}

export function ordinal(n: number): string {
  const s = n % 100 >= 11 && n % 100 <= 13 ? 'th' : (['th', 'st', 'nd', 'rd'][n % 10] ?? 'th');
  return `${n}${s}`;
}

function step(day: string, r: Repeat, base: number): string {
  const d = parseDay(day);
  switch (r) {
    case 'daily':
      d.setDate(d.getDate() + 1);
      break;
    case 'weekdays':
      do d.setDate(d.getDate() + 1);
      while (d.getDay() === 0 || d.getDay() === 6);
      break;
    case 'weekly':
      d.setDate(d.getDate() + 7);
      break;
    case 'fortnightly':
      d.setDate(d.getDate() + 14);
      break;
    case 'monthly': {
      // The 31st comes back on the last day of shorter months, then the 31st again.
      const m = d.getMonth() + 1;
      const last = new Date(d.getFullYear(), m + 1, 0).getDate();
      d.setDate(1);
      d.setMonth(m);
      d.setDate(Math.min(base, last));
      break;
    }
    case 'yearly': {
      const y = d.getFullYear() + 1;
      const last = new Date(y, d.getMonth() + 1, 0).getDate();
      d.setDate(1);
      d.setFullYear(y);
      d.setDate(Math.min(base, last));
      break;
    }
  }
  return dayKey(d);
}

/**
 * When a repeating to-do is ticked, it comes back on its next day after today (so one ticked
 * late doesn't come back already overdue). Keeps the time of day. No due: from today.
 */
export function nextDue(due: string | undefined, r: Repeat, now = new Date()): string {
  const today = todayKey(now);
  const start = due ? dueDay(due) : today;
  const base = parseDay(start).getDate();
  let day = step(start, r, base);
  for (let i = 0; day <= today && i < 4000; i++) day = step(day, r, base);
  return withTime(day, dueTime(due));
}

/** "Good morning" / "Good afternoon" / "Good evening". */
export function greeting(now = new Date()): string {
  const h = now.getHours();
  return h < 12 ? 'Good morning' : h < 17 ? 'Good afternoon' : 'Good evening';
}
