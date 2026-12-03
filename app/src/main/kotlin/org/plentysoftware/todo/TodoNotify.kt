package org.plentysoftware.todo

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat

/**
 * Notifications when someone else changes your lists (through Plenty Connect or Home Assistant), as in Plenty
 * To Do 0.3.1: no buzz for every change, one quiet notification per list, and tapping it opens that list.
 * Only while the app isn't open. Two switches in Settings > Notifications.
 */
object TodoNotify {
    private const val CHANNEL = "changes"
    @Volatile private var visible = 0

    /** Opening the app clears the "someone changed a list" notifications (reminders stay). */
    fun appOpen(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        try {
            manager.activeNotifications.filter { it.notification.channelId == CHANNEL }.forEach { manager.cancel(it.id) }
        } catch (_: Exception) {
        }
    }

    fun shown() { visible++ }
    fun hidden() { visible = (visible - 1).coerceAtLeast(0) }

    fun afterSync(context: Context, changed: Set<String>, added: Set<String>) {
        if (visible > 0) return
        val prefs = TodoPrefs(context)
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        manager.createNotificationChannel(NotificationChannel(CHANNEL, context.getString(R.string.td_channel_changes), NotificationManager.IMPORTANCE_LOW))
        if (prefs.notifyChanges) changed.forEach { post(context, manager, it, context.getString(R.string.td_list_changed, it)) }
        if (prefs.notifyNewLists) added.forEach { post(context, manager, it, context.getString(R.string.td_list_added, it)) }
    }

    private fun post(context: Context, manager: NotificationManager, list: String, words: String) {
        val open = PendingIntent.getActivity(
            context, ("open" + list).hashCode(),
            Intent(context, ListActivity::class.java).putExtra(ListActivity.LIST, list).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val n = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(words)
            .setContentText(context.getString(R.string.td_tap_to_open))
            .setContentIntent(open)
            .setAutoCancel(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .build()
        try {
            manager.notify(("list" + list).hashCode(), n)
        } catch (_: SecurityException) {
        }
    }
}
