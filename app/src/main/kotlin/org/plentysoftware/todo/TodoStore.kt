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
    /** Pinned to the top of Lists or Shopping. Your own lists keep it on Plenty Connect (0.9), others' on this phone. */
    val pinned: Boolean = false,
    /** Tucked away in Archived (still synced). Your own lists keep it on Plenty Connect (0.9), others' on this phone. */
    val archived: Boolean = false,
    // Plenty Connect 0.6: a list the household owns (made on the server's web page, or by an admin), kept as its own
    // record (data.kind "list"). Every admin can rename, recolour, re-share or delete it; others what its share says.
    val serverId: String? = null,
    /** Who owns it on Plenty Connect: null for you, "household", or another person's id (a list they shared). */
    val owner: String? = null,
    /** 0.7: kept on this phone only (never sent to the server, can't be shared). */
    val local: Boolean = false,
    /** Added to the name on this phone when it clashes with one of yours (" · Household", " · Sarah"). */
    val nameSuffix: String = "",
    val rev: Long = 0,
    val dirty: Boolean = false,
    val deleted: Boolean = false,
    /** 0.9: after leaving Plenty Connect, the list's record id there (joining the same server again takes it back). */
    val was: String? = null,
    /** Set on a list read from the server when its record says whether it's pinned and archived (never saved). */
    @kotlinx.serialization.Transient val flagsFromServer: Boolean = false,
    /**
     * 0.20: the list's own id on this phone, the same on your other phones (Sync with your other phone, Sync through a
     * folder). Lists are still known by their names everywhere else; [TodoStore] gives every list one when it's saved.
     */
    val key: String = "",
    /** Set on a list read from a 0.20.0 server's record that says whether it's a shopping list (never saved). */
    @kotlinx.serialization.Transient val kindFromServer: Boolean = false,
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
    private data class Data(
        val lists: List<TodoList> = emptyList(),
        val items: List<TodoItem> = emptyList(),
        val since: Long = 0,
        /** 0.9: when this phone last left Plenty Connect (to-dos changed before then take the server's copy on joining again). */
        val leftAt: Long = 0,
    )

    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }
    private var data: Data = load()
    private val listeners = mutableSetOf<() -> Unit>()

    /** The last change couldn't be written (the phone is full): it's in memory until the next one is. */
    @Volatile var unsaved = false
        private set

    init {
        // before 0.20 lists had no key: give them one now, kept, so they're the same lists on every sync from here on
        if (data.lists.any { it.key.isEmpty() && !it.deleted }) save(data)
    }

    private fun load(): Data = try {
        if (file.exists()) json.decodeFromString(Data.serializer(), file.readText()) else Data(lists = listOf(TodoList(DEFAULT_LIST)))
    } catch (_: Exception) {
        // a file that can't be read is kept beside the new one (never written over), so nothing is lost for good
        try {
            if (file.exists()) file.copyTo(File(file.parentFile, file.name + ".unreadable-" + System.currentTimeMillis()), overwrite = false)
        } catch (_: Exception) {
        }
        Data(lists = listOf(TodoList(DEFAULT_LIST)))
    }

    @Synchronized
    private fun save(new0: Data) {
        val new = withKeys(new0)
        data = new
        val tmp = File(file.parentFile, file.name + ".tmp")
        // a full phone: the change is kept in memory and written with the next one that fits (the file on the
        // phone stays as it was, whole), rather than the app closing
        try {
            tmp.writeText(json.encodeToString(Data.serializer(), new))
            if (!tmp.renameTo(file)) {
                tmp.copyTo(file, overwrite = true)
                tmp.delete()
            }
            unsaved = false
        } catch (_: java.io.IOException) {
            unsaved = true
            tmp.delete()
        }
        listeners.toList().forEach { it() }
    }

    /** Every list has a key of its own (lists that don't yet, or that share one with another list, get a new one). */
    private fun withKeys(d: Data): Data {
        val seen = HashSet<String>()
        var changed = false
        val lists = d.lists.map { l ->
            // a deleted list waiting for the server keeps its key, but never takes it from a live one
            if (l.key.isNotEmpty() && (l.deleted || seen.add(l.key))) l else {
                changed = true
                l.copy(key = newKey()).also { seen.add(it.key) }
            }
        }
        return if (changed) d.copy(lists = lists) else d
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

    /** Adds a list, unless one of that name (in any case) is already here. Returns whether it was added. */
    @Synchronized
    fun addList(list: TodoList): Boolean {
        if (lists().any { it.name.equals(list.name, true) }) return false
        save(data.copy(lists = data.lists + list.copy(order = (data.lists.maxOfOrNull { it.order } ?: 0) + 1)))
        return true
    }

    /** A list of this name in any case ("groceries" and "Groceries" are the same list here), other than [except]. */
    fun nameTaken(name: String, except: String? = null) = lists().any { it.name.equals(name, true) && it.name != except }

    @Synchronized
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

    @Synchronized
    fun setListFlags(name: String, pinned: Boolean? = null, archived: Boolean? = null, color: Int? = null, kind: String? = null) {
        val known = data.lists.any { it.name == name && !it.deleted }
        val base = data.lists.firstOrNull { it.name == name && !it.deleted } ?: list(name) ?: return
        var changed = base.copy(pinned = pinned ?: base.pinned, archived = archived ?: base.archived, color = color ?: base.color, kind = kind ?: base.kind)
        if (changed == base) return
        // your own lists keep these on Plenty Connect (your other phones, and after a reinstall); the colour and
        // kind of a list you can change go too (they used to stay here and the server's put them back)
        if (sendsFlags(changed) || (changed.serverId != null && !changed.local && (changed.color != base.color || changed.kind != base.kind))) changed = changed.copy(dirty = true)
        save(data.copy(lists = if (known) data.lists.map { if (it.name == name && !it.deleted) changed else it } else data.lists + changed))
    }

    /** Your own list on Plenty Connect: its pin and Archived go with it. Others' lists keep them on this phone. */
    internal fun sendsFlags(l: TodoList) = l.serverId != null && !l.local && l.owner == null && l.haList == null

    /** Puts lists in this order (Custom sort). Lists not named keep their place after these. */
    @Synchronized
    fun reorderLists(names: List<String>) {
        val position = names.withIndex().associate { it.value to it.index }
        // lists waiting for the server to hear they're deleted stay as they are (they'd never be deleted there)
        val known = data.lists.map { it.name }.toSet()
        val extra = lists().filter { it.name !in known }
        val all = (data.lists + extra).map { l -> if (l.deleted) l else l.copy(order = position[l.name] ?: (names.size + l.order)) }
        save(data.copy(lists = all))
    }

    @Synchronized
    fun deleteList(name: String) {
        val now = System.currentTimeMillis()
        bin?.let { c ->
            val list = data.lists.firstOrNull { it.name == name } ?: list(name)
            val items = items(name)
            val keep = BinCopy(list = list, items = items)
            org.plentysoftware.bin.PlentyBin.put(c, BIN_LIST, name, c.resources.getQuantityString(R.plurals.td_bin_items, items.size, items.size), json.encodeToString(BinCopy.serializer(), keep))
        }
        // a household list is deleted on the server too (kept here, hidden, until the server knows)
        // (with a name no list can have, so a new list can take the name straight away)
        val lists = data.lists.mapNotNull { if (it.name != name || it.deleted) it else if (it.serverId != null && !it.local) it.copy(name = GONE + it.serverId, deleted = true, dirty = true) else null }
        save(data.copy(lists = lists, items = data.items.map { if (it.list == name) it.copy(deleted = true, dirty = true, updated = now) else it }))
    }

    /** Adds a to-do at the top of the list (or the bottom, [top] false). */
    @Synchronized
    fun addItem(list: String, title: String, top: Boolean = true): TodoItem {
        val l = list(list)
        val open = data.items.filter { it.list == list && !it.done && !it.deleted }
        val order = if (top) (open.minOfOrNull { it.order } ?: 0.0) - 1 else (open.maxOfOrNull { it.order } ?: 0.0) + 1
        val item = TodoItem(list = list, title = title.trim(), order = order, share = l?.share ?: "private", haList = l?.haList)
        save(data.copy(items = data.items + item))
        return item
    }

    @Synchronized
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

    @Synchronized
    fun delete(id: String) {
        bin?.let { c ->
            data.items.firstOrNull { it.id == id && !it.deleted }?.let { item ->
                org.plentysoftware.bin.PlentyBin.put(c, BIN_ITEM, item.title, item.list, json.encodeToString(BinCopy.serializer(), BinCopy(items = listOf(item))))
            }
        }
        save(data.copy(items = data.items.map { if (it.id == id) it.copy(deleted = true, dirty = true, updated = System.currentTimeMillis()) else it }))
    }

    /** Puts [ids] (one list's open to-dos) in this order. */
    @Synchronized
    fun reorder(ids: List<String>) {
        val position = ids.withIndex().associate { it.value to it.index.toDouble() }
        save(data.copy(items = data.items.map { item -> position[item.id]?.let { if (item.order != it) item.copy(order = it, dirty = true) else item } ?: item }))
    }

    @Synchronized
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

    @Synchronized
    fun applyFromServer(incoming: List<TodoItem>, deletedIds: Set<String>, newSince: Long, haLists: Map<String, String>): Incoming {
        val byId = data.items.associateBy { it.id }.toMutableMap()
        val changed = HashSet<String>()
        val knownLists = lists().map { it.name }.toSet()
        incoming.forEach { item ->
            val local = byId[item.id]
            // joining again after leaving: a to-do the server already has, that wasn't changed here since leaving,
            // takes the server's copy (others may have changed it meanwhile), rather than writing over it
            val stale = local != null && local.dirty && !local.deleted && local.rev == 0L && data.leftAt > 0 && local.updated <= data.leftAt
            if (local == null || !local.dirty || stale) {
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
                // Plenty Recipes' shopping items name their list too (ids "<phone>.shop<16 letters>")
                val shopping = entity == "todo.shopping_list" || name.contains("shop", true) || incoming.any { it.haList == entity && SHOP_ID.containsMatchIn(it.id) }
                lists = lists + TodoList(name, share = "household", haList = entity, order = (lists.maxOfOrNull { it.order } ?: 0) + 1, kind = if (shopping) "shopping" else "todo")
                added.add(name)
            }
        }
        save(data.copy(items = byId.values.toList(), lists = lists, since = maxOf(data.since, newSince)))
        val newFromItems = byId.values.filter { !it.deleted }.map { it.list }.toSet() - knownLists
        return Incoming(changed - added - newFromItems, added + newFromItems)
    }

    /**
     * Left the server: start from the beginning if this phone joins again. Your lists and the household's stay here
     * as your own; each remembers its record there ([TodoList.was]), so joining the same server again takes it back
     * (no second copy). Lists others shared with you go with the server, and so do their to-dos.
     */
    @Synchronized
    fun forgetServer() {
        val theirs = data.lists.filter { it.isTheirs }.map { it.name }.toSet()
        save(data.copy(
            since = 0,
            leftAt = System.currentTimeMillis(),
            lists = data.lists.filter { !it.deleted && !it.isTheirs }.map { it.copy(was = it.serverId ?: it.was, serverId = null, owner = null, rev = 0, dirty = false) },
            items = data.items.filter { it.list !in theirs }.map { it.copy(rev = 0, dirty = true, listId = null) },
        ))
    }

    /** The household's lists from the server (records with data.kind "list"), and ones deleted there. */
    @Synchronized
    fun applyListDefs(defs: List<TodoList>, deletedIds: Set<String>, ownerNames: Map<String, String> = emptyMap()) {
        if (defs.isEmpty() && deletedIds.none { id -> data.lists.any { it.serverId == id } }) return
        var lists = data.lists
        var items = data.items
        for (d in defs) {
            var local = lists.firstOrNull { it.serverId == d.serverId }
            // joining (again, or after a reinstall): a list here that was never on this server takes the server's
            // record back instead of making a second copy: the one it had before leaving, or one of yours by name
            if (local == null) {
                val back = lists.firstOrNull { !it.deleted && !it.local && it.haList == null && it.serverId == null && it.was == d.serverId }
                    ?: if (d.owner == null) lists.firstOrNull { !it.deleted && !it.local && it.haList == null && it.owner == null && (it.serverId == null || it.rev == 0L) && it.name.equals(d.name, true) && lists.none { o -> o.serverId == d.serverId } } else null
                if (back != null) {
                    val old = back.serverId
                    val adopted = back.copy(serverId = d.serverId, owner = d.owner, share = d.share, rev = d.rev, was = null, dirty = false)
                    lists = lists.map { if (it === back) adopted else it }
                    items = items.map { if (it.list == back.name && (old == null || it.listId == null || it.listId == old)) it.copy(listId = d.serverId) else it }
                    local = adopted
                }
            } else if (local.dirty) {
                continue // a change here goes first
            }
            // lists are known by their names here: one of your own with the same name keeps it, and the household's
            // is called "Name · Household" on this phone
            val clash = lists.any { it.serverId != d.serverId && it.name.equals(d.name, true) }
            val suffix = when (d.owner) {
                // two lists of yours with one name (an earlier reinstall made a second): "To do (2)" here
                null -> {
                    var n = 2
                    while (lists.any { it.serverId != d.serverId && !it.deleted && it.name.equals("${d.name} ($n)", true) }) n++
                    " ($n)"
                }
                "household" -> " · Household"
                else -> " · " + (ownerNames[d.owner] ?: "Shared")
            }
            // a list keeps the name it has here while it still clashes (no renaming back and forth)
            val keep = local?.takeIf { it.nameSuffix.isNotEmpty() && it.name.removeSuffix(it.nameSuffix).equals(d.name, true) }
            val named = when {
                !clash -> d
                keep != null -> d.copy(name = d.name + keep.nameSuffix, nameSuffix = keep.nameSuffix)
                else -> d.copy(name = d.name + suffix, nameSuffix = suffix)
            }
            if (local == null) {
                // someone else's list doesn't come in pinned or archived because its owner has it that way
                val own = d.owner == null
                lists = lists + named.copy(
                    order = (lists.maxOfOrNull { it.order } ?: 0) + 1, flagsFromServer = false, kindFromServer = false,
                    pinned = own && d.pinned, archived = own && d.archived,
                )
            } else {
                // a rename on the server: the list's to-dos follow it
                if (local.name != named.name) items = items.map { if (it.list == local.name) it.copy(list = named.name) else it }
                // your own lists' pin and Archived come from the server when it has them (0.9); others' stay this phone's
                val flags = d.flagsFromServer && d.owner == null
                lists = lists.map {
                    if (it === local) named.copy(
                        key = local.key, order = local.order, pinned = if (flags) d.pinned else local.pinned, archived = if (flags) d.archived else local.archived,
                        // the web page can make a list a shopping list (or not) since 0.20.0
                        kind = if (d.kindFromServer) d.kind else local.kind, kindFromServer = false, color = if (d.color != 0) d.color else local.color, flagsFromServer = false,
                    ) else it
                }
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
    @Synchronized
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

    /** 0.9: your own lists that are pinned or archived go to the server once, so the server has those too. */
    @Synchronized
    fun flagsToServer() {
        if (data.lists.none { sendsFlags(it) && (it.pinned || it.archived) && !it.deleted }) return
        save(data.copy(lists = data.lists.map { if (sendsFlags(it) && (it.pinned || it.archived) && !it.deleted) it.copy(dirty = true) else it }))
    }

    /** Lists changed here, to send (never ones only on this phone). */
    fun listsToSend() = data.lists.filter { it.dirty && it.serverId != null && !it.local }

    /** The names of lists kept on this phone only (their to-dos aren't sent). */
    fun localListNames() = data.lists.filter { it.local }.map { it.name }.toSet()

    /** After sending lists: the server's revision, or (refused) take the server's copy back on the next full sync. */
    @Synchronized
    fun markListsSent(results: Map<String, Long>, refused: Set<String>) {
        save(data.copy(
            lists = data.lists.mapNotNull { l ->
                when (l.serverId) {
                    in results -> if (l.deleted) null else l.copy(rev = results[l.serverId]!!, dirty = false)
                    // a deletion the server said no to: the list comes back from the server (since goes back to 0)
                    in refused -> if (l.deleted) null else l.copy(dirty = false)
                    else -> l
                }
            },
            since = if (refused.isNotEmpty()) 0 else data.since,
        ))
    }

    /**
     * After sending: record the server's revision, and drop deleted to-dos the server now knows about. [refused]
     * ones (a view-only list, or gone there) are dropped here and come back from the server: syncing starts from the
     * beginning, so they're not lost until a full sync.
     */
    @Synchronized
    fun markSent(results: Map<String, Long>, gone: Set<String>, refused: Set<String> = emptySet()) {
        save(data.copy(
            items = data.items.mapNotNull { item ->
                when {
                    item.id in gone || item.id in refused -> null
                    item.id in results -> if (item.deleted) null else item.copy(rev = results[item.id]!!, dirty = false)
                    else -> item
                }
            },
            since = if (refused.any { id -> data.items.any { it.id == id && !it.deleted } }) 0 else data.since,
        ))
    }

    @Synchronized
    fun replaceId(old: String, new: TodoItem) {
        save(data.copy(items = data.items.map { if (it.id == old) new else it }))
    }

    /** Everything, for backups. */
    @Synchronized
    fun exportJson(): String = json.encodeToString(Data.serializer(), data)

    /**
     * Brings in a backup or an export: lists and to-dos you don't have are added, and a list you do have takes the
     * backup's pin and Archived. Lists that were on Plenty Connect remember their record there ([TodoList.was]) and
     * the next sync starts from the beginning, so joined to the same server they take it back (no second copy), and
     * a to-do the server has keeps the server's copy (it may be newer than the backup).
     */
    @Synchronized
    fun importJson(text: String) {
        val imported = json.decodeFromString(Data.serializer(), text)
        val ids = data.items.map { it.id }.toSet()
        var lists = data.lists
        var anyFromServer = false
        // never a name this app keeps for itself (a deleted list waiting, Today, Upcoming), from a file that's been tampered with
        imported.lists.filter { !it.deleted && !it.name.startsWith("\u0000") && it.name.isNotBlank() }.forEach { l ->
            val here = lists.firstOrNull { !it.deleted && it.name.equals(l.name, true) }
            if (here != null) {
                if ((l.pinned && !here.pinned) || (l.archived && !here.archived)) {
                    val flagged = here.copy(pinned = here.pinned || l.pinned, archived = here.archived || l.archived)
                    lists = lists.map { if (it === here) flagged.copy(dirty = flagged.dirty || sendsFlags(flagged)) else it }
                }
            } else {
                val from = l.serverId ?: l.was
                if (from != null && !l.local) anyFromServer = true
                // others' lists come in as your own (the server's copy is theirs); Home Assistant's stay linked
                lists = lists + l.copy(
                    name = if (l.nameSuffix.isNotEmpty() && lists.none { it.name.equals(l.name.removeSuffix(l.nameSuffix), true) }) l.name.removeSuffix(l.nameSuffix) else l.name,
                    nameSuffix = if (lists.none { it.name.equals(l.name.removeSuffix(l.nameSuffix), true) }) "" else l.nameSuffix,
                    serverId = null, owner = null, rev = 0, dirty = false, was = if (l.local) null else from,
                    share = if (l.isTheirs) "private" else l.share,
                    order = (lists.maxOfOrNull { it.order } ?: 0) + 1,
                )
            }
        }
        val names = lists.filter { !it.deleted }.associateBy { it.name.lowercase() }
        val items = imported.items.filter { it.id !in ids && !it.deleted && !it.list.startsWith("\u0000") && it.list.isNotBlank() }.map { i ->
            // into the list here of that name (whatever its case)
            val into = names[i.list.lowercase()]?.name ?: i.list
            i.copy(list = into, listId = null, rev = 0, dirty = true)
        }
        save(data.copy(
            lists = lists,
            items = data.items + items,
            since = if (anyFromServer || items.isNotEmpty()) 0 else data.since,
            leftAt = if (anyFromServer || items.isNotEmpty()) System.currentTimeMillis() else data.leftAt,
        ))
    }

    /** Puts a deleted list or to-do back (new ids, so Plenty Connect sends them as new). */
    @Synchronized
    fun restoreFromBin(e: org.plentysoftware.bin.PlentyBin.Entry): Boolean {
        val copy = json.decodeFromString(BinCopy.serializer(), e.data)
        val now = System.currentTimeMillis()
        var lists = data.lists
        // a list comes back as a new list of yours (its old record on the server is deleted)
        var listName: String? = null
        copy.list?.let { l ->
            val plain = l.name.removeSuffix(l.nameSuffix)
            val name = if (!nameTaken(plain)) plain else if (!nameTaken(l.name)) l.name else null
            if (name != null) {
                listName = name
                lists = lists + l.copy(
                    name = name, nameSuffix = "", serverId = null, owner = null, rev = 0, dirty = false, deleted = false, was = null, key = newKey(),
                    share = if (l.isTheirs) "private" else l.share, order = (lists.maxOfOrNull { it.order } ?: 0) + 1,
                )
            }
        }
        val back = copy.items.map {
            it.copy(
                id = "t_" + UUID.randomUUID().toString().replace("-", "").take(20), rev = 0, dirty = true, deleted = false, updated = now, ha = null, by = null,
                list = if (copy.list != null && it.list == copy.list.name && listName != null) listName!! else it.list,
                listId = if (copy.list != null) null else it.listId,
            )
        }
        // a to-do whose list has gone since comes back into a list of the same name
        back.map { it.list }.distinct().filter { n -> lists.none { it.name == n } }.forEach { n -> lists = lists + TodoList(n, order = (lists.maxOfOrNull { it.order } ?: 0) + 1) }
        save(data.copy(lists = lists, items = data.items + back))
        return true
    }

    // ------------------------------------------------------------------ your other phone (PlentySync)

    /** The lists kept here (not ones that only exist because to-dos from the server name them), deleted ones left out. */
    fun keptLists() = data.lists.filter { !it.deleted && !it.name.startsWith(GONE) }

    /** The list with this key. */
    fun listByKey(key: String) = data.lists.firstOrNull { it.key == key && !it.deleted }

    /** A to-do by id, even one deleted here and waiting for the server to hear. */
    fun rawItem(id: String) = data.items.firstOrNull { it.id == id }

    /**
     * A list from your other phone: a new one, or changes to one here ([key]). A list of yours here with the same name
     * that isn't the same list yet becomes it (both phones made "To do" on their own), rather than a second copy.
     * Returns the list's key here, or null when it can't be kept (its name is taken by a list that isn't yours).
     */
    @Synchronized
    fun listFromPhone(key: String, name0: String, color: Int, shopping: Boolean, pinned: Boolean, archived: Boolean): String? {
        val name = name0.trim().take(MAX_NAME).ifEmpty { return null }
        if (name.startsWith("\u0000")) return null
        val kind = if (shopping) "shopping" else "todo"
        val here = listByKey(key)
        val clash = data.lists.firstOrNull { !it.deleted && it.key != key && it.name.equals(name, true) }
        if (here == null) {
            if (clash != null) {
                // yours, on this phone, not this phone only and not Home Assistant's: the same list
                if (clash.owner == null && !clash.local && clash.haList == null) {
                    save(data.copy(lists = data.lists.map { if (it === clash) it.copy(key = key, color = color, kind = kind, pinned = pinned, archived = archived, dirty = it.dirty || sendsFlags(it)) else it }))
                    return key
                }
                return null
            }
            save(data.copy(lists = data.lists + TodoList(name, color = color, kind = kind, pinned = pinned, archived = archived, key = key, order = (data.lists.maxOfOrNull { it.order } ?: 0) + 1)))
            return key
        }
        // a name taken here by another list: the change waits (it comes again with the list's next change)
        if (clash != null && here.name != name) return null
        val changed = here.copy(name = name, color = color, kind = kind, pinned = pinned, archived = archived)
        if (changed == here) return key
        if (here.name != name) {
            updateList(here.name, changed)
        } else {
            val send = here.serverId != null && !here.local
            save(data.copy(lists = data.lists.map { if (it === here) changed.copy(dirty = send || here.dirty) else it }))
        }
        return key
    }

    /**
     * A to-do from your other phone, as it is there: kept with its own id and its time of change (so reading it back
     * isn't a change). Reminders and repeats stay this phone's own.
     */
    @Synchronized
    fun itemFromPhone(incoming: TodoItem) {
        val here = data.items.firstOrNull { it.id == incoming.id }
        val list = list(incoming.list)
        val item = incoming.copy(
            remind = here?.remind ?: true, remindBefore = here?.remindBefore ?: 0,
            // ticked on the other phone: the repeat there brings the next one
            repeat = if (incoming.done && here?.done == false) null else here?.repeat,
            rev = here?.rev ?: 0, dirty = true, deleted = false, by = null,
            share = list?.share ?: here?.share ?: "private", haList = list?.haList ?: here?.haList, ha = here?.ha,
            listId = list?.serverId ?: here?.listId,
        )
        save(data.copy(items = if (here != null) data.items.map { if (it === here) item else it } else data.items + item))
    }

    // ------------------------------------------------------------------ taking things back (ConnectRestore)

    /** A list here with this record id on the server, or a to-do with this id. */
    fun hasRecord(id: String) = data.lists.any { it.serverId == id && !it.deleted } || data.items.any { it.id == id && !it.deleted }

    /**
     * An old install's (or old phone's) list, moving to [newId]: one here already (pulled under its old id, or the
     * same list of yours by name that was never on the server) takes the new id, or it's made here. Never deletes.
     */
    @Synchronized
    fun restoreList(oldId: String, newId: String, def: TodoList) {
        if (data.lists.any { it.serverId == newId }) return
        var lists = data.lists
        var items = data.items
        val here = lists.firstOrNull { it.serverId == oldId && !it.deleted }
            ?: lists.firstOrNull { !it.deleted && !it.local && it.haList == null && it.owner == null && (it.serverId == null || it.rev == 0L) && it.name.equals(def.name, true) }
        if (here != null) {
            val old = here.serverId
            lists = lists.map { if (it === here) it.copy(serverId = newId, rev = maxOf(it.rev, def.rev), dirty = false, was = null) else it }
            items = items.map { if (it.list == here.name && (old == null || it.listId == null || it.listId == old)) it.copy(listId = newId) else it }
        } else {
            // two lists of yours with the same name: this one is shown as "Name (2)" here (its name stays on the server)
            var name = def.name
            var n = 2
            while (lists.any { !it.deleted && it.name.equals(name, true) }) name = "${def.name} (${n++})"
            lists = lists + def.copy(name = name, nameSuffix = name.removePrefix(def.name), serverId = newId, owner = null, dirty = false, order = (lists.maxOfOrNull { it.order } ?: 0) + 1, flagsFromServer = false)
        }
        save(data.copy(lists = lists, items = items))
    }

    /** An old install's to-do, moving to [item]'s id: the one here (pulled under [oldId]) takes it, or it's made here. */
    @Synchronized
    fun restoreItem(oldId: String, item: TodoItem) {
        if (data.items.any { it.id == item.id }) return
        val list = item.listId?.let { id -> data.lists.firstOrNull { it.serverId == id && !it.deleted } }
        val placed = if (list != null) item.copy(list = list.name) else item
        val here = data.items.firstOrNull { it.id == oldId }
        save(data.copy(items = if (here != null) data.items.map { if (it === here) here.copy(id = item.id, listId = placed.listId, list = placed.list) else it } else data.items + placed))
    }

    /** The server said no to taking it (another phone took it first): what [restoreList] or [restoreItem] made goes. */
    @Synchronized
    fun dropRecord(id: String) {
        val list = data.lists.firstOrNull { it.serverId == id }
        save(data.copy(
            lists = data.lists.filter { it.serverId != id },
            items = data.items.filter { it.id != id }.map { if (list != null && it.listId == id) it.copy(listId = null) else it },
        ))
    }

    @Serializable
    private data class BinCopy(val list: TodoList? = null, val items: List<TodoItem> = emptyList())

    companion object {
        const val DEFAULT_LIST = "To do"
        const val BIN_LIST = "todo_list"
        const val BIN_ITEM = "todo"
        /** The name a deleted list waits under until the server knows (no list can be called this). */
        const val GONE = "\u0000gone:"
        /** Plenty Recipes' shopping items: "<phone>.shop" and 16 letters and numbers. */
        val SHOP_ID = Regex("""\.shop[0-9a-f]{16}$""")
        /** A new list key ("l_" and 20 letters and numbers). */
        fun newKey() = "l_" + UUID.randomUUID().toString().replace("-", "").take(20)
        @Volatile private var instance: TodoStore? = null
        fun get(context: Context): TodoStore = instance ?: synchronized(this) {
            instance ?: TodoStore(File(context.applicationContext.filesDir, "todo.json")).also {
                it.bin = context.applicationContext
                instance = it
            }
        }
    }
}
