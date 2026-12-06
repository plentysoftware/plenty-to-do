package org.plentysoftware.todo

import android.content.Context
import org.plentysoftware.theme.PlentyTheme

/** Plenty To Do's own settings (the look, how lists are shown, reminders, notifications). */
class TodoPrefs(context: Context) {
    private val p = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    /** "sticky" (sticky notes, the default) or "planner" (calm cards with a progress bar). */
    var look: String
        get() = p.getString("look", STICKY) ?: STICKY
        set(v) = p.edit().putString("look", v).apply()

    /** How notes are ordered on Lists and Shopping: custom (yours), az, za, due. Pinned ones always first. */
    var listSort: String
        get() = p.getString("list_sort", "custom") ?: "custom"
        set(v) = p.edit().putString("list_sort", v).apply()

    var gridView: Boolean
        get() = p.getBoolean("grid", true)
        set(v) = p.edit().putBoolean("grid", v).apply()

    var newAtTop: Boolean
        get() = p.getBoolean("new_at_top", true)
        set(v) = p.edit().putBoolean("new_at_top", v).apply()

    var tickedToBottom: Boolean
        get() = p.getBoolean("ticked_to_bottom", true)
        set(v) = p.edit().putBoolean("ticked_to_bottom", v).apply()

    /** Minutes after midnight that all-day to-dos remind at (9:00 am to start with). */
    var dayReminderAt: Int
        get() = p.getInt("day_reminder_at", 9 * 60)
        set(v) = p.edit().putInt("day_reminder_at", v).apply()

    /** While the app is closed: one quiet notification per list when someone changes it. */
    var notifyChanges: Boolean
        get() = p.getBoolean("notify_changes", true)
        set(v) = p.edit().putBoolean("notify_changes", v).apply()

    var notifyNewLists: Boolean
        get() = p.getBoolean("notify_new_lists", true)
        set(v) = p.edit().putBoolean("notify_new_lists", v).apply()

    /** Shows the Shopping tab even with no shopping list yet. */
    var shoppingTab: Boolean
        get() = p.getBoolean("shopping_tab", false)
        set(v) = p.edit().putBoolean("shopping_tab", v).apply()

    /** Lets other Plenty apps (Plenty Clock's morning read-out) see what's due today. On to start with. */
    var shareToday: Boolean
        get() = p.getBoolean("share_today", true)
        set(v) = p.edit().putBoolean("share_today", v).apply()

    /** The tab the app was left on. */
    var savedTab: String?
        get() = p.getString("tab", null)
        set(v) = p.edit().putString("tab", v).apply()

    var welcomed: Boolean
        get() = p.getBoolean("welcomed", false)
        set(v) = p.edit().putBoolean("welcomed", v).apply()

    companion object {
        const val FILE = "plenty_todo"
        const val STICKY = "sticky"
        const val PLANNER = "planner"
        val LOOKS = setOf(STICKY, PLANNER)
        /** Yours, A to Z, Z to A, soonest due. */
        val SORTS = setOf("custom", "az", "za", "due")

        // Sticky note: charcoal and sticky yellow. Planner: plum and lavender.
        const val STICKY_BAR = 0xFF2A2823.toInt()
        const val STICKY_ACCENT = 0xFFF5C842.toInt()
        const val PLANNER_BAR = 0xFF2F2550.toInt()
        const val PLANNER_ACCENT = 0xFFC9B8FF.toInt()

        /** Picking a look sets its colours (you can still change them in Make it yours). */
        fun pickLook(context: Context, look: String) {
            TodoPrefs(context).look = look
            if (look == PLANNER) {
                PlentyTheme.setBarColor(context, PLANNER_BAR)
                PlentyTheme.setAccentColor(context, PLANNER_ACCENT)
            } else {
                PlentyTheme.resetColours(context)
            }
        }

        /** Sticky note colours for lists (light pages); a note's [TodoList.color] indexes these, 0 = automatic. */
        val NOTE_COLOURS = listOf(0xFFFFF1B8, 0xFFFFD9B8, 0xFFFFC9C1, 0xFFFAD3E6, 0xFFD5F0DB, 0xFFCDEFF0, 0xFFD6E6FB, 0xFFE6DDFF).map { it.toInt() }

        /** The colour a list's note is shown in. */
        fun noteColour(list: TodoList): Int =
            if (list.color != 0) list.color else NOTE_COLOURS[Math.floorMod(list.name.hashCode(), NOTE_COLOURS.size)]
    }
}
