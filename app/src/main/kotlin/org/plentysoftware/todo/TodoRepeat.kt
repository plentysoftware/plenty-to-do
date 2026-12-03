package org.plentysoftware.todo

import java.util.Calendar

/** Repeating to-dos: when one is ticked, the next one appears with its due date moved on. */
object TodoRepeat {
    val KINDS = listOf("daily", "weekdays", "weekly", "fortnightly", "monthly", "yearly")

    fun label(kind: String?): Int = when (kind) {
        "daily" -> R.string.td_repeat_daily
        "weekdays" -> R.string.td_repeat_weekdays
        "weekly" -> R.string.td_repeat_weekly
        "fortnightly" -> R.string.td_repeat_fortnightly
        "monthly" -> R.string.td_repeat_monthly
        "yearly" -> R.string.td_repeat_yearly
        else -> R.string.td_repeat_none
    }

    /** The next one: not done, due one step on (from its due date, or from today if it had none). */
    fun next(item: TodoItem): TodoItem? {
        val kind = item.repeat ?: return null
        val from = Calendar.getInstance().apply { timeInMillis = TodoText.dueAt(item) ?: System.currentTimeMillis() }
        step(from, kind)
        // never in the past: keep stepping until it's today or later
        val today = TodoText.startOfDay(System.currentTimeMillis())
        var guard = 0
        while (from.timeInMillis < today && guard++ < 500) step(from, kind)
        val due = from.timeInMillis
        return item.copy(
            id = TodoItem(list = item.list, title = item.title).id,
            done = false,
            due = due,
            dueDate = item.dueDate?.let { TodoText.dayString(due) },
            rev = 0,
            dirty = true,
            ha = null,
            updated = System.currentTimeMillis(),
            order = item.order,
        )
    }

    private fun step(c: Calendar, kind: String) {
        when (kind) {
            "daily" -> c.add(Calendar.DAY_OF_MONTH, 1)
            "weekdays" -> {
                c.add(Calendar.DAY_OF_MONTH, 1)
                while (c.get(Calendar.DAY_OF_WEEK) == Calendar.SATURDAY || c.get(Calendar.DAY_OF_WEEK) == Calendar.SUNDAY) c.add(Calendar.DAY_OF_MONTH, 1)
            }
            "weekly" -> c.add(Calendar.WEEK_OF_YEAR, 1)
            "fortnightly" -> c.add(Calendar.WEEK_OF_YEAR, 2)
            "monthly" -> c.add(Calendar.MONTH, 1)
            "yearly" -> c.add(Calendar.YEAR, 1)
            else -> c.add(Calendar.DAY_OF_MONTH, 1)
        }
    }
}
