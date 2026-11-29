// Plenty To Do's data. Everything lives on the phone in one file (store.ts); Home Assistant
// (haSync.ts) and other phones on the Wi-Fi (lan.ts) only ever bring changes in and take them out.

/** How a to-do comes back after it's ticked. Kept on this phone (and shared phone to phone), never in Home Assistant. */
export type Repeat = 'daily' | 'weekdays' | 'weekly' | 'fortnightly' | 'monthly' | 'yearly';

export interface TodoList {
  id: string;
  name: string;
  /** local: made on this phone (or shared from another phone). ha: one of Home Assistant's to-do lists. */
  source: 'local' | 'ha';
  /** Home Assistant's entity, "todo.house" (source ha). */
  entityId?: string;
  /** Home Assistant's supported_features for the list (what it can store: due dates, notes). */
  haFeatures?: number;
  /** A shopping list shows in the Shopping tab. */
  kind: 'todo' | 'shopping';
  /** The sticky note's colour on the Lists screen (index into NOTE_COLOURS). */
  colour: number;
  order: number;
  createdAt: number;
  updatedAt: number;
  /** Taken off (kept a while so other phones hear about it). */
  deleted?: boolean;
  /** This list came from another phone's Home Assistant (that phone keeps it in step with Home Assistant). */
  viaPeer?: string;
  /** Pinned to the top of Lists or Shopping. This phone only. */
  pinned?: boolean;
  /** Tucked away in the Archive (still synced). This phone only. */
  archived?: boolean;
  /** Inside the list: by due date (the default) or your own order. This phone only. */
  itemSort?: 'due' | 'custom';
}

export interface Todo {
  id: string;
  listId: string;
  title: string;
  done: boolean;
  doneAt?: number;
  /** "2026-12-01" (a day) or "2026-12-01T19:00" (a day and time), in this phone's time. */
  due?: string;
  notes?: string;
  repeat?: Repeat;
  /**
   * Remind me: minutes before the due time (0 = at the time). For a to-do with only a day, the
   * time is Settings → Notifications → "Reminder time for a day" (9:00 am to start with).
   * Kept on this phone only: never sent to Home Assistant or other phones.
   */
  remind?: number;
  /** Remind me at a set time instead: "18:00", on the due day or `remindDays` before it. This phone only. */
  remindTime?: string;
  remindDays?: number;
  /** Home Assistant's own id for the item, once it's there. */
  haUid?: string;
  /** Who added it ("Home Assistant", "Emily's phone"), when it wasn't this phone. */
  by?: string;
  createdAt: number;
  updatedAt: number;
  deleted?: boolean;
  /** Changed here since Home Assistant last heard about it. */
  dirty?: boolean;
  order: number;
}

export type Look = 'sticky' | 'planner';
export type ListSort = 'custom' | 'az' | 'za' | 'due' | 'count' | 'recent';
export type DarkMode = 'system' | 'light' | 'dark';
export type TextSize = 'normal' | 'large' | 'larger' | 'largest';

export interface Settings {
  name: string;
  look: Look;
  /** The top bar and bottom menu colour. */
  barColour: string;
  /** The sticky note colour: buttons, ticks and the app icon's note. */
  accentColour: string;
  darkMode: DarkMode;
  trueBlack: boolean;
  /** The launcher icon follows the two colours (closest of the built-in icons). */
  iconFollows: boolean;
  textSize: TextSize;
  boldText: boolean;
  reduceMotion: boolean;
  /** Stronger colours and borders. */
  highContrast: boolean;
  /** More space between letters, words and lines (can help with dyslexia). */
  easierReading: boolean;
  underlineLinks: boolean;
  /** Every button and tick box at least 56 px. */
  biggerButtons: boolean;
  /** Messages and their Undo stay three times as long. */
  longerMessages: boolean;
  /** "09:00": when a reminder for a to-do with only a day goes off. */
  dayReminderTime: string;
  /** Turned on by the first reminder; off stops them all. */
  reminders: boolean;
  /** While the app is closed: one quiet notification per list when someone changes it in Home Assistant. */
  notifyChanges: boolean;
  /** While the app is closed: a notification when a new list turns up in Home Assistant. */
  notifyNewLists: boolean;
  /** Keep a copy in Documents/Plenty To Do each day the lists change. */
  autoBackup: boolean;
  backupsKept: number;
  /** A folder picked with Android's folder picker (Google Drive, OneDrive, Dropbox, Nextcloud…). */
  backupFolder?: { uri: string; name: string };
  /** Nextcloud or any WebDAV server, straight from the app (the password is in Android's key store). */
  dav?: { url: string; user: string };
  /** When to next remind about backups (ms); 0 = not yet decided. */
  backupNudgeAt: number;
  /** Shows the Shopping tab even with no shopping list yet. */
  shoppingTab: boolean;
  /** How the notes are ordered on Lists and Shopping (pinned ones always first). */
  listSort: ListSort;
  /** Two columns of notes, or one wide column. */
  listView: 'grid' | 'list';
  /** Where a new to-do goes in a list. */
  newItemsAt: 'top' | 'bottom';
  /** Ticked to-dos drop into a "done" fold at the bottom (or stay where they are, crossed out). */
  tickedToBottom: boolean;
}

export interface HaConfig {
  enabled: boolean;
  /** "http://192.168.1.20:8123". */
  home: string;
  /** "https://ha.example.com" (optional): tried when home doesn't answer. */
  away: string;
  /** Every Home Assistant list comes in, new ones too. */
  syncAll: boolean;
  /** The lists picked when syncAll is off. */
  picked: string[];
}

/** What this phone last saw of one Home Assistant list: uid → fingerprint. */
export interface HaListState {
  known: Record<string, string>;
  /** Home Assistant answered an empty list once while this phone knew items in it. */
  emptyOnce?: boolean;
}

export interface HaStatus {
  okAt?: number;
  error?: string;
  /** The token was refused: rounds stop until it's changed or Try again. */
  auth?: boolean;
  /** Which address answered last ("home" or "away"). */
  via?: 'home' | 'away';
  version?: string;
}

export interface Peer {
  id: string;
  name: string;
  /** The shared secret both phones seal messages with (base64, 32 bytes). */
  key: string;
  host: string;
  port: number;
  /** Lists shared with this phone. */
  lists: string[];
  /** Lists unticked here: never taken from this phone again, even if it sends them. */
  blocked?: string[];
  lastSync?: number;
  lastError?: string;
  pairedAt: number;
}

export interface Data {
  v: 1;
  deviceId: string;
  setupDone: boolean;
  agreedAt?: number;
  lists: TodoList[];
  todos: Todo[];
  settings: Settings;
  ha: HaConfig;
  haLists: Record<string, HaListState>;
  peers: Peer[];
  lastBackupAt?: number;
  /** The last problem with a backup place, in words ("folder", "dav", "documents"). */
  backupErrors?: Partial<Record<'documents' | 'folder' | 'dav', string>>;
  changedAt: number;
}
