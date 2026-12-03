package org.plentysoftware.todo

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
    /** "todo", or "shopping": shopping lists show in the Shopping tab, not in Lists. */
    val kind: String = "todo",
    /** Pinned to the top of Lists or Shopping. This phone only. */
    val pinned: Boolean = false,
    /** Tucked away in Archived (still synced). This phone only. */
    val archived: Boolean = false,
    // Plenty Connect 0.6: a list the household owns (made on the server's web page, or by an admin), kept as its own
    // record (data.kind "list"). Every admin can rename, recolour, re-share or delete it; others what its share says.
    val serverId: String? = null,
    /** Who owns it on Plenty Connect: null for you, "household", or another person's id (a list they shared). */
    val owner: String? = null,
    /** 0.7: kept on this phone only (never sent to the server, can't be shared). */
    val local: Boolean = false,
    /** Added to the name on this phone when it clashes with one of yours (" · Household", " · Emily"). */
    val nameSuffix: String = "",
    val rev: Long = 0,
    val dirty: Boolean = false,
    val deleted: Boolean = false,
) {
    val isShopping get() = kind == "shopping"
    val isHousehold get() = owner == "household"
    /** Shared with anyone (the household, or some people). */
    val isShared get() = org.plentysoftware.share.Sharing.isShared(share)
    /** Someone else's list, shared with you. */
    val isTheirs get() = owner != null && owner != "household"
    /** Where it is, for the Share screen. */
    val place get() = when {
        local -> org.plentysoftware.share.ShareSheet.Place.DEVICE
        isShared -> org.plentysoftware.share.ShareSheet.Place.FAMILY
        else -> org.plentysoftware.share.ShareSheet.Place.ACCOUNT
    }
}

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
    /** Remind me this many minutes before the due time (0: at the time). All-day ones remind at the day reminder time. */
    val remindBefore: Int = 0,
    /** "daily", "weekdays", "weekly", "fortnightly", "monthly", "yearly", or null. Ticking it brings the next one. This phone only. */
    val repeat: String? = null,
    /** Who changed it last, when it wasn't this phone (for notifications). */
    val by: String? = null,
    val updated: Long = System.currentTimeMillis(),
    // Plenty Connect
    val rev: Long = 0,
    val dirty: Boolean = true,
    val deleted: Boolean = false,
    val share: String = "private",
    val ha: String? = null,
    val haList: String? = null,
    /** On a household list: that list's record id on the server. */
    val listId: String? = null,
)

/**
 * Plenty To Do's lists and to-dos, kept in one small file on the phone. Everything is read once into memory
 * and written back after each change. Deleted to-dos are kept (marked deleted) until Plenty Connect has heard
 * about them, then dropped.
 */
class TodoStore internal constructor(private val file: File) {
    /** Set by [get]: deleted lists and to-dos go to the recycle bin through this. */
    internal var bin: Context? = null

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
        val live = data.lists.filter { !it.deleted }
        val known = data.lists.map { it.name }.toSet()
        val extra = data.items.filter { !it.deleted && it.list !in known }.map { it.list }.distinct().map { TodoList(it, share = "household") }
        return (live + extra).sortedWith(compareBy<TodoList> { it.order }.thenBy { it.name.lowercase() })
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

    fun updateList(old: String, list0: TodoList) {
        // a household list: the change goes to the server too (an admin's, or anyone's if it's "can change")
        val list = if (list0.serverId != null && !list0.local) list0.copy(dirty = true) else list0
        val lists = (if (data.lists.any { it.name == old }) data.lists.map { if (it.name == old) list else it } else data.lists + list)
        // the list's to-dos follow it (new name, who it's shared with)
        val items = data.items.map {
            if (it.list == old) it.copy(list = list.name, share = list.share, haList = list.haList ?: it.haList, dirty = true, updated = System.currentTimeMillis()) else it
        }
        save(data.copy(lists = lists, items = items))
    }

    fun setListFlags(name: String, pinned: Boolean? = null, archived: Boolean? = null, color: Int? = null, kind: String? = null) {
        val known = data.lists.any { it.name == name }
        val base = data.lists.firstOrNull { it.name == name } ?: list(name) ?: return
        val changed = base.copy(pinned = pinned ?: base.pinned, archived = archived ?: base.archived, color = color ?: base.color, kind = kind ?: base.kind)
        save(data.copy(lists = if (known) data.lists.map { if (it.name == name) changed else it } else data.lists + changed))
    }

    /** Puts lists in this order (Custom sort). Lists not named keep their place after these. */
    fun reorderLists(names: List<String>) {
        val position = names.withIndex().associate { it.value to it.index }
        val all = lists().map { l -> l.copy(order = position[l.name] ?: (names.size + l.order)) }
        save(data.copy(lists = all))
    }

    fun deleteList(name: String) {
        val now = System.currentTimeMillis()
        bin?.let { c ->
            val list = data.lists.firstOrNull { it.name == name } ?: list(name)
            val items = items(name)
            val keep = BinCopy(list = list, items = items)
            org.plentysoftware.bin.PlentyBin.put(c, BIN_LIST, name, c.resources.getQuantityString(R.plurals.td_bin_items, items.size, items.size), json.encodeToString(BinCopy.serializer(), keep))
        }
        // a household list is deleted on the server too (kept here, hidden, until the server knows)
        val lists = data.lists.mapNotNull { if (it.name != name) it else if (it.serverId != null) it.copy(deleted = true, dirty = true) else null }
        save(data.copy(lists = lists, items = data.items.map { if (it.list == name) it.copy(deleted = true, dirty = true, updated = now) else it }))
    }

    /** Adds a to-do at the top of the list (or the bottom, [top] false). */
    fun addItem(list: String, title: String, top: Boolean = true): TodoItem {
        val l = list(list)
        val open = data.items.filter { it.list == list && !it.done && !it.deleted }
        val order = if (top) (open.minOfOrNull { it.order } ?: 0.0) - 1 else (open.maxOfOrNull { it.order } ?: 0.0) + 1
        val item = TodoItem(list = list, title = title.trim(), order = order, share = l?.share ?: "private", haList = l?.haList)
        save(data.copy(items = data.items + item))
        return item
    }

    fun update(item: TodoItem) {
        val before = data.items.firstOrNull { it.id == item.id }
        val changed = item.copy(dirty = true, updated = System.currentTimeMillis(), by = null)
        var items = data.items.map { if (it.id == item.id) changed else it }
        // a repeating to-do, ticked: the next one appears (this one stays ticked)
        if (before != null && !before.done && item.done && item.repeat != null && TodoRepeat.next(item) != null) {
            val next = TodoRepeat.next(item)!!
            items = items.map { if (it.id == item.id) it.copy(repeat = null) else it } + next
        }
        save(data.copy(items = items))
    }

    fun delete(id: String) {
        bin?.let { c ->
            data.items.firstOrNull { it.id == id && !it.deleted }?.let { item ->
                org.plentysoftware.bin.PlentyBin.put(c, BIN_ITEM, item.title, item.list, json.encodeToString(BinCopy.serializer(), BinCopy(items = listOf(item))))
            }
        }
        save(data.copy(items = data.items.map { if (it.id == id) it.copy(deleted = true, dirty = true, updated = System.currentTimeMillis()) else it }))
    }

    /** Puts [ids] (one list's open to-dos) in this order. */
    fun reorder(ids: List<String>) {
        val position = ids.withIndex().associate { it.value to it.index.toDouble() }
        save(data.copy(items = data.items.map { item -> position[item.id]?.let { if (item.order != it) item.copy(order = it, dirty = true) else item } ?: item }))
    }

    fun clearDone(list: String) {
        val now = System.currentTimeMillis()
        bin?.let { c ->
            val done = data.items.filter { it.list == list && it.done && !it.deleted }
            if (done.isNotEmpty()) {
                org.plentysoftware.bin.PlentyBin.put(c, BIN_ITEM, c.resources.getQuantityString(R.plurals.td_bin_done, done.size, done.size), list, json.encodeToString(BinCopy.serializer(), BinCopy(items = done)))
            }
        }
        save(data.copy(items = data.items.map { if (it.list == list && it.done && !it.deleted) it.copy(deleted = true, dirty = true, updated = now) else it }))
    }

    // ------------------------------------------------------------------ for sync

    /** Applies what the server sent. [dirty] local changes win until they're sent. */
    /** What changed from elsewhere in one round of syncing (for notifications). */
    data class Incoming(val changedLists: Set<String>, val newLists: Set<String>)

    fun applyFromServer(incoming: List<TodoItem>, deletedIds: Set<String>, newSince: Long, haLists: Map<String, String>): Incoming {
        val byId = data.items.associateBy { it.id }.toMutableMap()
        val changed = HashSet<String>()
        val knownLists = lists().map { it.name }.toSet()
        incoming.forEach { item ->
            val local = byId[item.id]
            if (local == null || !local.dirty) {
                if (local == null || local.title != item.title || local.done != item.done || local.due != item.due || local.notes != item.notes || local.list != item.list) {
                    changed.add(item.list)
                }
                // reminders and repeats stay on this phone
                byId[item.id] = item.copy(dirty = false, remind = local?.remind ?: true, remindBefore = local?.remindBefore ?: 0, repeat = local?.repeat)
            }
        }
        deletedIds.forEach { id -> byId[id]?.let { if (!it.dirty) { changed.add(it.list); byId.remove(id) } } }
        var lists = data.lists
        val added = HashSet<String>()
        haLists.forEach { (entity, name) ->
            // a Home Assistant list nothing here knows about becomes a new list; one you unlinked stays unlinked
            if (lists.none { it.haList == entity || it.name.equals(name, true) }) {
                val shopping = entity == "todo.shopping_list" || name.contains("shop", true)
                lists = lists + TodoList(name, share = "household", haList = entity, order = (lists.maxOfOrNull { it.order } ?: 0) + 1, kind = if (shopping) "shopping" else "todo")
                added.add(name)
            }
        }
        save(data.copy(items = byId.values.toList(), lists = lists, since = maxOf(data.since, newSince)))
        val newFromItems = byId.values.filter { !it.deleted }.map { it.list }.toSet() - knownLists
        return Incoming(changed - added - newFromItems, added + newFromItems)
    }

    /** Left the server: start from the beginning if this phone joins again; the household's lists stay as your own. */
    fun forgetServer() {
        save(data.copy(
            since = 0,
            // others' lists go with the server; the household's stay as your own
            lists = data.lists.filter { !it.deleted && !it.isTheirs }.map { it.copy(serverId = null, owner = null, rev = 0, dirty = false) },
            items = data.items.map { it.copy(rev = 0, dirty = true, listId = null) },
        ))
    }

    /** The household's lists from the server (records with data.kind "list"), and ones deleted there. */
    fun applyListDefs(defs: List<TodoList>, deletedIds: Set<String>, ownerNames: Map<String, String> = emptyMap()) {
        if (defs.isEmpty() && deletedIds.none { id -> data.lists.any { it.serverId == id } }) return
        var lists = data.lists
        var items = data.items
        for (d in defs) {
            val local = lists.firstOrNull { it.serverId == d.serverId }
            if (local?.dirty == true) continue // a change here goes first
            // lists are known by their names here: one of your own with the same name keeps it, and the household's
            // is called "Name · Household" on this phone
            val clash = lists.any { it.serverId != d.serverId && it.name.equals(d.name, true) }
            val suffix = when (d.owner) {
                null -> ""
                "household" -> " · Household"
                else -> " · " + (ownerNames[d.owner] ?: "Shared")
            }
            val named = if (clash && suffix.isNotEmpty()) d.copy(name = d.name + suffix, nameSuffix = suffix) else d
            if (local == null) {
                lists = lists + named.copy(order = (lists.maxOfOrNull { it.order } ?: 0) + 1)
            } else {
                // a rename on the server: the list's to-dos follow it
                if (local.name != named.name) items = items.map { if (it.list == local.name) it.copy(list = named.name) else it }
                lists = lists.map { if (it === local) named.copy(order = local.order, pinned = local.pinned, archived = local.archived, kind = local.kind, color = if (d.color != 0) d.color else local.color) else it }
            }
        }
        for (id in deletedIds) {
            val gone = lists.firstOrNull { it.serverId == id } ?: continue
            if (gone.dirty && !gone.deleted) continue
            lists = lists.filter { it !== gone }
            items = items.filter { it.list != gone.name || it.dirty }
        }
        save(data.copy(lists = lists, items = items))
    }

    /**
     * 0.7: every list on your account is a record of its own on the server (so it can be shared with some people,
     * and to-dos added by someone it's shared with "can edit" stay yours). Lists only on this phone, and Home
     * Assistant's, aren't. Gives the lists that don't have one yet an id.
     */
    fun ensureListRecords() {
        val need = data.lists.filter { !it.deleted && !it.local && it.serverId == null && it.haList == null && it.owner == null }
        if (need.isEmpty()) return
        val ids = need.associate { it.name to "list_" + UUID.randomUUID().toString().replace("-", "").take(20) }
        save(data.copy(
            lists = data.lists.map { l -> ids[l.name]?.takeIf { !l.deleted && !l.local && l.serverId == null && l.haList == null && l.owner == null }?.let { l.copy(serverId = it, dirty = true) } ?: l },
            // their to-dos go again, naming the list
            items = data.items.map { i -> ids[i.list]?.let { i.copy(listId = it, dirty = true) } ?: i },
        ))
    }

    /** Lists changed here, to send (never ones only on this phone). */
    fun listsToSend() = data.lists.filter { it.dirty && it.serverId != null && !it.local }

    /** The names of lists kept on this phone only (their to-dos aren't sent). */
    fun localListNames() = data.lists.filter { it.local }.map { it.name }.toSet()

    /** After sending lists: the server's revision, or (refused) take the server's copy back on the next full sync. */
    fun markListsSent(results: Map<String, Long>, refused: Set<String>) {
        save(data.copy(
            lists = data.lists.mapNotNull { l ->
                when (l.serverId) {
                    in results -> if (l.deleted) null else l.copy(rev = results[l.serverId]!!, dirty = false)
                    in refused -> if (l.deleted) l.copy(deleted = false, dirty = false) else l.copy(dirty = false)
                    else -> l
                }
            },
            since = if (refused.isNotEmpty()) 0 else data.since,
        ))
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

    /** Puts a deleted list or to-do back (new ids, so Plenty Connect sends them as new). */
    fun restoreFromBin(e: org.plentysoftware.bin.PlentyBin.Entry): Boolean {
        val copy = json.decodeFromString(BinCopy.serializer(), e.data)
        val now = System.currentTimeMillis()
        var lists = data.lists
        copy.list?.let { l -> if (lists.none { it.name == l.name }) lists = lists + l.copy(order = (lists.maxOfOrNull { it.order } ?: 0) + 1) }
        val back = copy.items.map {
            it.copy(id = "t_" + UUID.randomUUID().toString().replace("-", "").take(20), rev = 0, dirty = true, deleted = false, updated = now, ha = null, by = null)
        }
        // a to-do whose list has gone since comes back into a list of the same name
        back.map { it.list }.distinct().filter { n -> lists.none { it.name == n } }.forEach { n -> lists = lists + TodoList(n, order = (lists.maxOfOrNull { it.order } ?: 0) + 1) }
        save(data.copy(lists = lists, items = data.items + back))
        return true
    }

    @Serializable
    private data class BinCopy(val list: TodoList? = null, val items: List<TodoItem> = emptyList())

    companion object {
        const val DEFAULT_LIST = "To do"
        const val BIN_LIST = "todo_list"
        const val BIN_ITEM = "todo"
        @Volatile private var instance: TodoStore? = null
        fun get(context: Context): TodoStore = instance ?: synchronized(this) {
            instance ?: TodoStore(File(context.applicationContext.filesDir, "todo.json")).also {
                it.bin = context.applicationContext
                instance = it
            }
        }
    }
}
