package org.plentysoftware.todo

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri

/**
 * What's due today, for other Plenty apps (Plenty Clock reads it aloud in its morning read-out): one row per to-do
 * that isn't done and is due today or overdue, soonest first, at most [TodoToday.MAX]. Shopping lists and archived
 * lists are left out, and so is everything when "Share what's due today" is off (Settings > Privacy and security).
 *
 * Read only. Only apps signed with the Plenty Apps key can read it: the manifest guards it with
 * org.plentysoftware.permission.SHARE_TODAY (protection level signature).
 */
class TodoTodayProvider : ContentProvider() {
    override fun onCreate() = true

    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, selectionArgs: Array<out String>?, sortOrder: String?): Cursor? {
        if (uri.pathSegments != listOf(TodoToday.PATH)) return null
        val c = context ?: return null
        val cursor = MatrixCursor(TodoToday.COLUMNS)
        if (!TodoToday.sharing(c)) return cursor
        TodoToday.rows(TodoStore.get(c), System.currentTimeMillis()).forEach { r ->
            cursor.addRow(arrayOf<Any>(r.title, r.list, r.due, if (r.hasTime) 1 else 0))
        }
        return cursor
    }

    override fun getType(uri: Uri) = "vnd.android.cursor.dir/vnd.org.plentysoftware.todo.due"
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?) = 0
}

/** The rows [TodoTodayProvider] gives (kept apart, so they can be tested). */
object TodoToday {
    const val PATH = "due"
    const val MAX = 50
    val COLUMNS = arrayOf("title", "list", "due", "has_time")

    class Row(val title: String, val list: String, val due: Long, val hasTime: Boolean)

    /** Settings > Privacy and security > Share what's due today (on to start with). */
    fun sharing(c: android.content.Context) = TodoPrefs(c).shareToday

    fun rows(store: TodoStore, now: Long): List<Row> {
        val end = TodoText.endOfDay(now)
        val lists = store.lists().associateBy { it.name }
        return store.items()
            .filter { !it.done }
            .filter { lists[it.list]?.let { l -> !l.isShopping && !l.archived } ?: true }
            .mapNotNull { item -> TodoText.dueAt(item)?.takeIf { it <= end }?.let { item to it } }
            .sortedBy { it.second }
            .take(MAX)
            .map { (item, at) -> Row(item.title, item.list.removeSuffix(lists[item.list]?.nameSuffix.orEmpty()), at, item.dueDate == null) }
    }
}
