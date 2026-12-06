package org.plentysoftware.todo

import android.content.Context
import android.text.format.DateUtils
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Locale

/** Words for due dates, and a list written out as plain text (for sharing). */
object TodoText {
    private val DAY_FORMAT = SimpleDateFormat("yyyy-MM-dd", Locale.US)

    fun endOfToday(): Long = endOfDay(System.currentTimeMillis())

    /** The last moment of [ms]'s day. */
    fun endOfDay(ms: Long): Long = Calendar.getInstance().apply {
        timeInMillis = ms
        set(Calendar.HOUR_OF_DAY, 23); set(Calendar.MINUTE, 59); set(Calendar.SECOND, 59); set(Calendar.MILLISECOND, 999)
    }.timeInMillis

    /** 12- or 24-hour time, as Settings > Format says (from the region to start with). */
    fun use24Hour(context: Context) = org.plentysoftware.theme.PlentyRegion.use24Hour(context)

    /** A time of day, as Settings > Format says: "5:30 pm" or "17:30". */
    fun time(context: Context, ms: Long): String =
        SimpleDateFormat(if (use24Hour(context)) "HH:mm" else "h:mm a", Locale.getDefault()).format(java.util.Date(ms))

    fun startOfDay(ms: Long): Long = Calendar.getInstance().apply {
        timeInMillis = ms
        set(Calendar.HOUR_OF_DAY, 0); set(Calendar.MINUTE, 0); set(Calendar.SECOND, 0); set(Calendar.MILLISECOND, 0)
    }.timeInMillis

    fun dayString(ms: Long): String = synchronized(DAY_FORMAT) { DAY_FORMAT.format(ms) }

    fun parseDay(day: String): Long? = try {
        synchronized(DAY_FORMAT) { DAY_FORMAT.parse(day)?.time }
    } catch (_: Exception) {
        null
    }

    /** When [item] is due as a moment: the time, or the start of its day for all-day ones. */
    fun dueAt(item: TodoItem): Long? = item.dueDate?.let(::parseDay) ?: item.due

    fun isTodayOrLate(item: TodoItem): Boolean = dueAt(item)?.let { it <= endOfToday() } ?: false

    fun isLate(item: TodoItem): Boolean {
        val at = dueAt(item) ?: return false
        return if (item.dueDate != null) at < startOfDay(System.currentTimeMillis()) else at < System.currentTimeMillis()
    }

    /** "Today 5:30 pm", "Tomorrow", "Mon 3 Dec", or null when there's no due date. */
    fun due(context: Context, item: TodoItem): String? {
        val at = dueAt(item) ?: return null
        val today = startOfDay(System.currentTimeMillis())
        val day = startOfDay(at)
        // rounded: a day with a daylight-saving change is 23 or 25 hours long
        val days = Math.round((day - today).toDouble() / DateUtils.DAY_IN_MILLIS).toInt()
        val dayText = when (days) {
            0 -> context.getString(R.string.td_today)
            1 -> context.getString(R.string.td_tomorrow)
            -1 -> context.getString(R.string.td_yesterday)
            else -> DateUtils.formatDateTime(context, at, DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_SHOW_WEEKDAY or DateUtils.FORMAT_ABBREV_ALL or DateUtils.FORMAT_NO_YEAR)
        }
        return if (item.dueDate != null) dayText else dayText + " " + time(context, at)
    }

    /** The list as text: a heading, then "[ ] thing" lines, done ones last as "[x] thing". */
    fun asText(context: Context, title: String, items: List<TodoItem>): String = buildString {
        append(title).append('\n')
        items.sortedBy { it.done }.forEach { item ->
            append(if (item.done) "[x] " else "[ ] ").append(item.title)
            due(context, item)?.let { append(" (").append(it).append(')') }
            append('\n')
            item.notes?.takeIf { it.isNotBlank() }?.lines()?.forEach { append("    ").append(it).append('\n') }
        }
    }.trimEnd()
}
