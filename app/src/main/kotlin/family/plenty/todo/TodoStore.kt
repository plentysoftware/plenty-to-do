package family.plenty.todo

import android.content.Context
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File
import java.util.UUID

@Serializable
data class TodoList(
    val name: String,
    val color: Int = 0,
    /** "private" (just you) or "household" (everyone on your Plenty Connect server). */
    val share: String = "private",
    /** The Home Assistant to-do list (entity) this list is kept in step with, through Plenty Connect. */
    val haList: String? = null,
    val order: Int = 0,
)

@Serializable
data class TodoItem(
    val id: String = "t_" + UUID.randomUUID().toString().replace("-", "").take(20),
    val list: String,
    val title: String,
    val done: Boolean = false,
    /** When it's due (ms), or null. With [dueDate] set, it's due that day with no time. */
    val due: Long? = null,
    val dueDate: String? = null,
    val notes: String? = null,
    val order: Double = 0.0,
    val remind: Boolean = true,
    val updated: Long = System.currentTimeMillis(),
    // Plenty Connect
    val rev: Long = 0,
    val dirty: Boolean = true,
    val deleted: Boolean = false,
    val share: String = "private",
    val ha: String? = null,
    val haList: String? = null,
)

/**
 * Plenty To Do's lists and to-dos, kept in one small file on the phone. Everything is read once into memory
 * and written back after each change. Deleted to-dos are kept (marked deleted) until Plenty Connect has heard
 * about them, then dropped.
 */
class TodoStore internal constructor(private val file: File) {
    @Serializable
    private data class Data(val lists: List<TodoList> = emptyList(), val items: List<TodoItem> = emptyList(), val since: Long = 0)

    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }
    private var data: Data = load()
    private val listeners = mutableSetOf<() -> Unit>()

    private fun load(): Data = try {
        if (file.exists()) json.decodeFromString(Data.serializer(), file.readText()) else Data(lists = listOf(TodoList(DEFAULT_LIST)))
    } catch (_: Exception) {
        Data(lists = listOf(TodoList(DEFAULT_LIST)))
    }

    @Synchronized
    private fun save(new: Data) {
        data = new
        val tmp = File(file.parentFile, file.name + ".tmp")
        tmp.writeText(json.encodeToString(Data.serializer(), new))
        tmp.renameTo(file)
        listeners.toList().forEach { it() }
    }

    fun onChange(listener: () -> Unit) = listeners.add(listener)
    fun removeListener(listener: () -> Unit) = listeners.remove(listener)

    // ------------------------------------------------------------------ reading

    /** Lists in order, including lists that only exist because to-dos (from the server) are in them. */
    fun lists(): List<TodoList> {
        val known = data.lists.map { it.name }.toSet()
        val extra = data.items.filter { !it.deleted && it.list !in known }.map { it.list }.distinct().map { TodoList(it, share = "household") }
        return (data.lists + extra).sortedWith(compareBy<TodoList> { it.order }.thenBy { it.name.lowercase() })
    }

    fun list(name: String) = lists().firstOrNull { it.name == name }

    fun items(list: String? = null): List<TodoItem> = data.items.filter { !it.deleted && (list == null || it.list == list) }
        .sortedWith(compareBy<TodoItem> { it.done }.thenBy { it.order }.thenBy { it.updated })

    fun item(id: String) = data.items.firstOrNull { it.id == id && !it.deleted }

    fun allRaw() = data.items
    val since get() = data.since

    // ------------------------------------------------------------------ changing

    fun addList(list: TodoList) {
        if (data.lists.any { it.name.equals(list.name, true) }) return
        save(data.copy(lists = data.lists + list.copy(order = (data.lists.maxOfOrNull { it.order } ?: 0) + 1)))
    }

    fun updateList(old: String, list: TodoList) {
        val lists = (if (data.lists.any { it.name == old }) data.lists.map { if (it.name == old) list else it } else data.lists + list)
        // the list's to-dos follow it (new name, who it's shared with)
        val items = data.items.map {
            if (it.list == old) it.copy(list = list.name, share = list.share, haList = list.haList ?: it.haList, dirty = true, updated = System.currentTimeMillis()) else it
        }
        save(data.copy(lists = lists, items = items))
    }

    fun deleteList(name: String) {
        val now = System.currentTimeMillis()
        save(data.copy(lists = data.lists.filter { it.name != name }, items = data.items.map { if (it.list == name) it.copy(deleted = true, dirty = true, updated = now) else it }))
    }

    fun addItem(list: String, title: String): TodoItem {
        val l = list(list)
        val top = data.items.filter { it.list == list && !it.done && !it.deleted }.minOfOrNull { it.order } ?: 0.0
        val item = TodoItem(list = list, title = title.trim(), order = top - 1, share = l?.share ?: "private", haList = l?.haList)
        save(data.copy(items = data.items + item))
        return item
    }

    fun update(item: TodoItem) {
        val changed = item.copy(dirty = true, updated = System.currentTimeMillis())
        save(data.copy(items = data.items.map { if (it.id == item.id) changed else it }))
    }

    fun delete(id: String) {
        save(data.copy(items = data.items.map { if (it.id == id) it.copy(deleted = true, dirty = true, updated = System.currentTimeMillis()) else it }))
    }

    /** Puts [ids] (one list's open to-dos) in this order. */
    fun reorder(ids: List<String>) {
        val position = ids.withIndex().associate { it.value to it.index.toDouble() }
        save(data.copy(items = data.items.map { item -> position[item.id]?.let { if (item.order != it) item.copy(order = it, dirty = true) else item } ?: item }))
    }

    fun clearDone(list: String) {
        val now = System.currentTimeMillis()
        save(data.copy(items = data.items.map { if (it.list == list && it.done && !it.deleted) it.copy(deleted = true, dirty = true, updated = now) else it }))
    }

    // ------------------------------------------------------------------ for sync

    /** Applies what the server sent. [dirty] local changes win until they're sent. */
    fun applyFromServer(incoming: List<TodoItem>, deletedIds: Set<String>, newSince: Long, haLists: Map<String, String>) {
        val byId = data.items.associateBy { it.id }.toMutableMap()
        incoming.forEach { item ->
            val local = byId[item.id]
            if (local == null || !local.dirty) byId[item.id] = item.copy(dirty = false, remind = local?.remind ?: true)
        }
        deletedIds.forEach { id -> byId[id]?.let { if (!it.dirty) byId.remove(id) } }
        var lists = data.lists
        haLists.forEach { (entity, name) ->
            // a Home Assistant list nothing here knows about becomes a new list; one you unlinked stays unlinked
            if (lists.none { it.haList == entity || it.name.equals(name, true) }) {
                lists = lists + TodoList(name, share = "household", haList = entity, order = (lists.maxOfOrNull { it.order } ?: 0) + 1)
            }
        }
        save(data.copy(items = byId.values.toList(), lists = lists, since = maxOf(data.since, newSince)))
    }

    /** After sending: record the server's revision, and drop deleted to-dos the server now knows about. */
    fun markSent(results: Map<String, Long>, gone: Set<String>) {
        save(data.copy(items = data.items.mapNotNull { item ->
            when {
                item.id in gone -> null
                item.id in results -> if (item.deleted) null else item.copy(rev = results[item.id]!!, dirty = false)
                else -> item
            }
        }))
    }

    fun replaceId(old: String, new: TodoItem) {
        save(data.copy(items = data.items.map { if (it.id == old) new else it }))
    }

    /** Everything, for backups. */
    fun exportJson(): String = json.encodeToString(Data.serializer(), data)

    fun importJson(text: String) {
        val imported = json.decodeFromString(Data.serializer(), text)
        val ids = data.items.map { it.id }.toSet()
        save(data.copy(
            lists = (data.lists + imported.lists.filter { l -> data.lists.none { it.name == l.name } }),
            items = data.items + imported.items.filter { it.id !in ids && !it.deleted }.map { it.copy(rev = 0, dirty = true) },
        ))
    }

    companion object {
        const val DEFAULT_LIST = "To do"
        @Volatile private var instance: TodoStore? = null
        fun get(context: Context): TodoStore = instance ?: synchronized(this) {
            instance ?: TodoStore(File(context.applicationContext.filesDir, "todo.json")).also { instance = it }
        }
    }
}
