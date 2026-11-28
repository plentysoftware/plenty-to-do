import { LocalNotifications, type ActionPerformed } from '@capacitor/local-notifications';
import { dueAt, dueDay, dueWords } from './dates';
import { isNative } from './native';
import { getData, listById, onChange, toggleDone } from './store';
import type { Todo } from './types';

// Reminders are this phone's own: Android's alarms, set again whenever to-dos change. They work
// with the app closed and the phone offline. Each reminder has Done and "In 1 hour" buttons.

const MAX = 60;
const SNOOZE_MS = 3_600_000;

/** A to-do's notification id: a whole number from its id (the same every time). */
export function noteId(todoId: string, extra = 0): number {
  let h = 7;
  for (let i = 0; i < todoId.length; i++) h = (h * 31 + todoId.charCodeAt(i)) | 0;
  return ((Math.abs(h) % 1_000_000_000) + extra) | 0 || 1;
}

/** When a to-do's reminder goes off, or undefined. */
export function remindAt(t: Todo, dayTime: string): Date | undefined {
  if (!t.due || t.done || t.deleted) return undefined;
  if (t.remindTime) {
    // At a set time: on the due day, or a day or more before it.
    const at = dueAt(dueDay(t.due), t.remindTime);
    at.setDate(at.getDate() - (t.remindDays ?? 0));
    return at;
  }
  if (t.remind === undefined) return undefined;
  return new Date(dueAt(t.due, dayTime).getTime() - t.remind * 60_000);
}

export const hasReminder = (t: Todo) => !!t.due && (t.remind !== undefined || !!t.remindTime);

export function upcoming(todos: Todo[], dayTime: string, now = Date.now()): { t: Todo; at: Date }[] {
  return todos
    .map((t) => ({ t, at: remindAt(t, dayTime) }))
    .filter((x): x is { t: Todo; at: Date } => !!x.at && x.at.getTime() > now)
    .sort((a, b) => a.at.getTime() - b.at.getTime())
    .slice(0, MAX);
}

let scheduled = new Set<number>();
let busy: Promise<void> = Promise.resolve();
let openList: (listId: string) => void = () => {};

export function setReminderOpener(fn: (listId: string) => void) {
  openList = fn;
}

async function reschedule() {
  if (!isNative()) return;
  const d = getData();
  const perm = await LocalNotifications.checkPermissions().catch(() => ({ display: 'denied' }));
  const want = d.settings.reminders && perm.display === 'granted' ? upcoming(d.todos, d.settings.dayReminderTime) : [];
  const pending = await LocalNotifications.getPending().catch(() => ({ notifications: [] as { id: number; extra?: { snooze?: boolean } }[] }));
  const keep = new Set(want.map((x) => noteId(x.t.id)));
  // Snoozed ones stay (they're one-offs).
  const cancel = pending.notifications.filter((n) => !keep.has(n.id) && !n.extra?.snooze).map((n) => ({ id: n.id }));
  if (cancel.length) await LocalNotifications.cancel({ notifications: cancel }).catch(() => undefined);
  if (!want.length) {
    scheduled = new Set();
    return;
  }
  await LocalNotifications.schedule({
    notifications: want.map(({ t, at }) => ({
      id: noteId(t.id),
      title: t.title,
      body: [listById(t.listId)?.name, t.due ? dueWords(t.due) : ''].filter(Boolean).join(' · '),
      schedule: { at, allowWhileIdle: true },
      actionTypeId: 'todo',
      extra: { todoId: t.id, listId: t.listId },
      smallIcon: 'ic_stat_todo',
    })),
  }).catch((e) => console.error('reminders', e));
  scheduled = keep;
}

export function refreshReminders() {
  busy = busy.then(reschedule, reschedule);
  return busy;
}

/** Asks for notifications the first time they're needed. Answers whether they're allowed. */
export async function askForNotifications(): Promise<boolean> {
  if (!isNative()) return true;
  let p = await LocalNotifications.checkPermissions();
  if (p.display === 'prompt' || p.display === 'prompt-with-rationale') p = await LocalNotifications.requestPermissions();
  void refreshReminders();
  return p.display === 'granted';
}

export async function notificationsAllowed(): Promise<boolean> {
  if (!isNative()) return true;
  return (await LocalNotifications.checkPermissions()).display === 'granted';
}

/** Android 12+: are reminders right on time (Alarms and reminders allowed)? */
export async function exactAllowed(): Promise<boolean> {
  if (!isNative()) return true;
  try {
    return (await LocalNotifications.checkExactNotificationSetting()).exact_alarm === 'granted';
  } catch {
    return true;
  }
}
export async function openExactSetting() {
  await LocalNotifications.changeExactNotificationSetting().catch(() => undefined);
}

async function onAction(a: ActionPerformed) {
  const extra = (a.notification.extra ?? {}) as { todoId?: string; listId?: string };
  const t = extra.todoId ? getData().todos.find((x) => x.id === extra.todoId && !x.deleted) : undefined;
  if (a.actionId === 'done' && t && !t.done) {
    toggleDone(t.id);
    return;
  }
  if (a.actionId === 'later' && t) {
    await LocalNotifications.schedule({
      notifications: [
        {
          id: noteId(t.id, 7),
          title: t.title,
          body: listById(t.listId)?.name ?? '',
          schedule: { at: new Date(Date.now() + SNOOZE_MS), allowWhileIdle: true },
          actionTypeId: 'todo',
          extra: { todoId: t.id, listId: t.listId, snooze: true },
          smallIcon: 'ic_stat_todo',
        },
      ],
    }).catch(() => undefined);
    return;
  }
  if (extra.listId) openList(extra.listId);
}

export async function startReminders() {
  if (!isNative()) return;
  await LocalNotifications.registerActionTypes({
    types: [
      {
        id: 'todo',
        actions: [
          { id: 'done', title: 'Done' },
          { id: 'later', title: 'In 1 hour' },
        ],
      },
    ],
  }).catch(() => undefined);
  await LocalNotifications.addListener('localNotificationActionPerformed', (a) => void onAction(a)).catch(() => undefined);
  let t: ReturnType<typeof setTimeout> | undefined;
  onChange((kind) => {
    if (kind === 'lists' || kind === 'todos' || kind === 'sync' || kind === 'settings' || kind === 'load') {
      if (t) clearTimeout(t);
      t = setTimeout(() => void refreshReminders(), 600);
    }
  });
  void refreshReminders();
}

export const scheduledCount = () => scheduled.size;
