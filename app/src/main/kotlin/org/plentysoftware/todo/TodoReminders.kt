package org.plentysoftware.todo

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat

/**
 * Reminders: a notification when a to-do with a time is due, with a Done button. Up to [MAX] coming
 * reminders are set with Android at once, and set again whenever to-dos change and when the phone restarts.
 */
object TodoReminders {
    private const val CHANNEL = "due"
    private const val MAX = 40
    const val EXTRA_ID = "id"
    const val ACTION_DUE = "org.plentysoftware.todo.DUE"
    const val ACTION_DONE = "org.plentysoftware.todo.DONE"

    fun on(c: Context) = c.getSharedPreferences("plenty_todo", Context.MODE_PRIVATE).getBoolean("reminders", true)
    fun setOn(c: Context, on: Boolean) {
        c.getSharedPreferences("plenty_todo", Context.MODE_PRIVATE).edit().putBoolean("reminders", on).apply()
        schedule(c)
    }

    private fun alarmIntent(c: Context, id: String, slot: Int): PendingIntent =
        PendingIntent.getBroadcast(
            c, slot,
            Intent(c, TodoReminderReceiver::class.java).setAction(ACTION_DUE).putExtra(EXTRA_ID, id),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

    /** Sets Android's alarms for the next due to-dos (and clears the rest). */
    fun schedule(context: Context) {
        val c = context.applicationContext
        val alarms = c.getSystemService(AlarmManager::class.java) ?: return
        val now = System.currentTimeMillis()
        val prefs = TodoPrefs(c)
        val due = if (on(c)) {
            TodoStore.get(c).items().filter { !it.done && it.remind && it.due != null }
                .mapNotNull { item -> remindAt(item, prefs.dayReminderAt)?.takeIf { it > now }?.let { item to it } }
                .sortedBy { it.second }.take(MAX)
        } else {
            emptyList()
        }
        (0 until MAX).forEach { slot ->
            val entry = due.getOrNull(slot)
            if (entry == null) {
                alarms.cancel(alarmIntent(c, "", slot))
            } else {
                val (item, at) = entry
                val pending = alarmIntent(c, item.id, slot)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && !alarms.canScheduleExactAlarms()) {
                    alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pending)
                } else {
                    alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pending)
                }
            }
        }
    }

    /** When [item] reminds: [TodoItem.remindBefore] minutes before its time, or on its day at [dayAt] (minutes) if it has no time. */
    fun remindAt(item: TodoItem, dayAt: Int): Long? {
        val at = TodoText.dueAt(item) ?: return null
        return if (item.dueDate != null) TodoText.startOfDay(at) + dayAt * 60_000L else at - item.remindBefore * 60_000L
    }

    fun show(context: Context, item: TodoItem) {
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        manager.createNotificationChannel(NotificationChannel(CHANNEL, context.getString(R.string.td_channel), NotificationManager.IMPORTANCE_HIGH))
        val open = PendingIntent.getActivity(
            context, item.id.hashCode(),
            Intent(context, ListActivity::class.java).putExtra(ListActivity.LIST, item.list),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val done = PendingIntent.getBroadcast(
            context, item.id.hashCode() + 1,
            Intent(context, TodoReminderReceiver::class.java).setAction(ACTION_DONE).putExtra(EXTRA_ID, item.id),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(item.title)
            .setContentText(item.list)
            .setContentIntent(open)
            .setAutoCancel(true)
            .addAction(0, context.getString(R.string.td_mark_done), done)
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .build()
        try {
            manager.notify(item.id.hashCode(), notification)
        } catch (_: SecurityException) {
            // notifications are turned off for the app
        }
    }
}

class TodoReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val store = TodoStore.get(context)
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED, AlarmManager.ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED,
            Intent.ACTION_TIMEZONE_CHANGED, Intent.ACTION_TIME_CHANGED ->
                TodoReminders.schedule(context)

            TodoReminders.ACTION_DUE -> {
                val item = store.item(intent.getStringExtra(TodoReminders.EXTRA_ID) ?: return) ?: return
                if (!item.done) TodoReminders.show(context, item)
                TodoReminders.schedule(context)
            }

            TodoReminders.ACTION_DONE -> {
                val id = intent.getStringExtra(TodoReminders.EXTRA_ID) ?: return
                // a view-only list's to-do can't be ticked (the server would say no)
                store.item(id)?.takeIf { TodoSync.canChange(context, store.list(it.list)) }?.let {
                    store.update(it.copy(done = true))
                    TodoReminders.schedule(context)
                }
                context.getSystemService(NotificationManager::class.java)?.cancel(id.hashCode())
                TodoSync.maybeSync(context, force = true)
            }
        }
    }
}
