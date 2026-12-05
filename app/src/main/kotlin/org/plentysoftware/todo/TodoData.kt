package org.plentysoftware.todo

import android.content.Context
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Move your data for Plenty To Do: every list and to-do in one .json file (the same as a backup). Bringing one in
 * adds lists and to-dos you don't have. A list sent with Send once (its QR code holds the list as text,
 * "[ ] milk" lines) comes in as a new list.
 */
object TodoData : PlentyDataSource {
    private const val MAX_LINES = 5000
    private const val MAX_TITLE = 2000
    /** The due date [TodoText.asText] adds at the end of a line: " (Today 5:30 pm)", " (Tomorrow)", " (Mon, 8 Dec)". */
    internal val DUE_SUFFIX = Regex("""\s\((Today|Tomorrow|Yesterday|Mon|Tue|Wed|Thu|Fri|Sat|Sun)\b[^()]*\)$""")

    override val appName = "Plenty To Do"
    override val kind = "lists"

    override fun export(context: Context) = PlentyExport(
        "plenty-to-do-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json",
        "application/json",
        TodoStore.get(context).exportJson().toByteArray(),
    )

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        val text = bytes.toString(Charsets.UTF_8)
        val store = TodoStore.get(context)
        return if (text.trimStart().startsWith("{")) {
            val before = store.items().size
            store.importJson(text)
            TodoReminders.schedule(context)
            TodoSync.maybeSync(context, force = true)
            context.getString(R.string.td_imported, store.items().size - before)
        } else {
            importText(context, text) ?: throw IllegalArgumentException(context.getString(R.string.tb_not_backup))
        }
    }

    /** "House\n[ ] Bins\n[x] Water the garden": the first line is the list's name. */
    override fun importText(context: Context, text: String): String? {
        val lines = text.lines().map { it.trimEnd() }.filter { it.isNotBlank() }
        if (lines.size < 2 || lines.drop(1).none { it.trimStart().startsWith("[") || it.trimStart().startsWith("- ") }) return null
        val store = TodoStore.get(context)
        // a QR code or shared text can hold anything: a sensible name, and never more than a few thousand to-dos
        val first = lines.first().trim().take(MAX_NAME).ifEmpty { return null }
        var name = first
        var n = 2
        while (store.nameTaken(name) || name.startsWith("\u0000")) name = "$first (${n++})"
        if (!store.addList(TodoList(name))) return null
        var added = 0
        lines.drop(1).take(MAX_LINES).reversed().forEach { line ->
            val t = line.trim()
            val done = t.startsWith("[x]", true)
            val title = t.removePrefix("[x]").removePrefix("[X]").removePrefix("[ ]").removePrefix("- ").trim().replace(DUE_SUFFIX, "").trim().take(MAX_TITLE).ifEmpty { return@forEach }
            if (line.startsWith("    ")) return@forEach // a note line
            val item = store.addItem(name, title)
            if (done) store.update(item.copy(done = true))
            added++
        }
        TodoSync.maybeSync(context, force = true)
        return context.getString(R.string.td_imported_list, name, added)
    }
}
