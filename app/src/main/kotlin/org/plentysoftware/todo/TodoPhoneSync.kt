package org.plentysoftware.todo

import android.content.Context
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.plentysoftware.connect.Connect
import org.plentysoftware.sync.PlentySyncSource

/**
 * Sync with your other phone, and Sync through a folder (Settings > Plenty Connect > Other ways to sync): your lists
 * and to-dos, kept in step between your own phones without a server.
 *
 * One collection ("todo"), the same as Plenty Connect's: lists are records with "kind": "list" (by their [TodoList.key]),
 * to-dos name theirs in "listId". A list has the same key and a to-do the same id on both phones, so a list that
 * reached both phones another way is still one list. Reminders and repeats stay each phone's own.
 *
 * Kept in step: your own lists. Not: lists kept on this phone only, Home Assistant's lists, the household's and other
 * people's lists (they come from your Plenty Connect server), and lists Plenty Connect already keeps in step on this
 * phone (both phones get those from the server).
 */
object TodoPhoneSync : PlentySyncSource {
    override val collections = listOf(TodoSync.TODO)

    /** Whether Plenty Connect keeps this phone's lists in step already. */
    private fun connectKeeps(c: Context) = try {
        Connect.client(c).isJoined && Connect.sends(c, TodoSync.TODO)
    } catch (_: Exception) {
        false
    }

    override fun records(context: Context, collection: String) = records(TodoStore.get(context))

    override fun include(context: Context, collection: String, localId: String, data: JsonObject) =
        include(TodoStore.get(context), data, connectKeeps(context))

    // the same id on every phone: a list's key, a to-do's id
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject) = localId

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? =
        write(TodoStore.get(context), localId, data)

    override fun delete(context: Context, collection: String, localId: String) = delete(TodoStore.get(context), localId)

    /** Deleted on the other phone: to the recycle bin, the same as a delete here (a list takes its to-dos with it). */
    fun delete(store: TodoStore, localId: String) {
        if (store.item(localId) != null) store.delete(localId) else store.listByKey(localId)?.let { store.deleteList(it.name) }
    }

    override fun synced(context: Context, changed: Int) {
        if (changed <= 0) return
        TodoReminders.schedule(context)
        // your server hears too, if this phone has one
        TodoSync.maybeSync(context, force = true)
    }

    // ------------------------------------------------------------------ the records (kept apart, so they can be tested)

    /** Every list kept here and the to-dos on them, by key and id. */
    fun records(store: TodoStore): Map<String, JsonObject> {
        val out = LinkedHashMap<String, JsonObject>()
        val lists = store.keptLists().filter { it.key.isNotEmpty() }
        lists.forEach { out[it.key] = listData(it) }
        val byName = lists.associateBy { it.name }
        store.items().forEach { item -> byName[item.list]?.let { out[item.id] = itemData(item, it) } }
        return out
    }

    /** Whether a list is kept in step with your other phone (see the class notes). */
    fun syncs(l: TodoList, connectKeeps: Boolean) =
        !l.deleted && l.key.isNotEmpty() && l.owner == null && !l.local && l.haList == null && !(connectKeeps && l.serverId != null)

    fun include(store: TodoStore, data: JsonObject, connectKeeps: Boolean): Boolean {
        val key = if (isList(data)) str(data, "key") else str(data, "listId")
        val list = key?.let { store.listByKey(it) } ?: return false
        return syncs(list, connectKeeps)
    }

    fun write(store: TodoStore, localId: String?, data: JsonObject): String? {
        if (isList(data)) {
            val key = localId ?: str(data, "key")?.takeIf { it.isNotBlank() && it.length <= 64 } ?: TodoStore.newKey()
            return store.listFromPhone(
                key, str(data, "name") ?: return null,
                color = (data["color"] as? JsonPrimitive)?.intOrNull ?: 0,
                shopping = bool(data, "shopping"), pinned = bool(data, "pinned"), archived = bool(data, "archived"),
            )
        }
        // its list here (a list this phone doesn't keep: not kept either)
        val list = str(data, "listId")?.let { store.listByKey(it) } ?: return null
        val title = str(data, "title")?.take(MAX_TITLE) ?: return null
        val id = localId ?: str(data, "key")?.takeIf { it.isNotBlank() && it.length <= 64 && store.rawItem(it) == null }
            ?: ("t_" + java.util.UUID.randomUUID().toString().replace("-", "").take(20))
        store.itemFromPhone(
            TodoItem(
                id = id, list = list.name, title = title,
                done = bool(data, "done"),
                due = (data["due"] as? JsonPrimitive)?.longOrNull,
                dueDate = str(data, "dueDate")?.takeIf { TodoText.parseDay(it) != null },
                notes = str(data, "notes"),
                order = (data["order"] as? JsonPrimitive)?.doubleOrNull ?: 0.0,
                updated = (data["updated"] as? JsonPrimitive)?.longOrNull ?: System.currentTimeMillis(),
            )
        )
        return id
    }

    fun listData(l: TodoList) = buildJsonObject {
        put("kind", "list")
        put("key", l.key)
        put("name", l.name)
        put("color", l.color)
        put("shopping", l.isShopping)
        put("pinned", l.pinned)
        put("archived", l.archived)
    }

    fun itemData(item: TodoItem, list: TodoList) = buildJsonObject {
        put("key", item.id)
        put("listId", list.key)
        put("title", item.title)
        put("done", item.done)
        item.due?.let { put("due", it) }
        item.dueDate?.let { put("dueDate", it) }
        item.notes?.let { put("notes", it) }
        put("order", item.order)
        put("updated", item.updated)
    }

    private const val MAX_TITLE = 2000
    private fun isList(d: JsonObject) = str(d, "kind") == "list"
    private fun str(d: JsonObject, k: String) = (d[k] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull
    private fun bool(d: JsonObject, k: String) = (d[k] as? JsonPrimitive)?.booleanOrNull == true
}
