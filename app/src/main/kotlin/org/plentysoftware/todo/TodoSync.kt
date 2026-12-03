package org.plentysoftware.todo

import android.content.Context
import org.plentysoftware.connect.Connect
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Two-way sync with Plenty Connect: your changes go up, everyone else's (and Home Assistant's) come down.
 * Home Assistant itself is left to the server: it keeps Home Assistant's to-do lists in step every minute,
 * and those lists show here with the Home Assistant badge.
 *
 * If the same to-do changed on the server and here before a sync, the last change wins (0.6 servers keep the
 * copy it replaced). Anything you change while offline goes up next time.
 *
 * The household's own lists (made on the server's web page, or by an admin) come as records of their own
 * (data.kind "list"): they show here with their name, colour and who they're shared with, and their to-dos belong
 * to the household (data.listId says which list), so everyone the list is shared with "can change" can change them.
 */
object TodoSync {
    const val TODO = "todo"
    private const val EVERY = 60 * 1000L
    private val running = AtomicBoolean(false)

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_todo_sync", Context.MODE_PRIVATE)

    /** Home Assistant on the server: connected, and which lists. Saved from the last sync. */
    fun haConnected(c: Context) = prefs(c).getBoolean("ha", false)
    /** Whether you're an admin on the server (admins can change every household list). From the last sync. */
    fun isAdmin(c: Context) = prefs(c).getBoolean("admin", false)
    /** Can you add to and change this list? Not if it's shared view only (unless you're an admin and it's the household's). */
    fun canChange(c: Context, list: TodoList?): Boolean {
        if (list == null || list.local || list.owner == null) return true
        if (list.isHousehold && isAdmin(c)) return true
        return org.plentysoftware.share.Sharing.canEdit(list.share, list.owner, Connect.client(c).personId)
    }

    /** Can you change who this list is shared with (and delete it)? Only its owner (the household's: its admins). */
    fun canShare(c: Context, list: TodoList?) = list == null || list.owner == null || (list.isHousehold && isAdmin(c))

    fun haLists(c: Context): Map<String, String> = prefs(c).getStringSet("ha_lists", emptySet())!!.associate { it.substringBefore('\t') to it.substringAfter('\t') }

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY) || !running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                if (Connect.sends(app, TODO)) syncOnce(app)
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }
    }

    private fun syncOnce(context: Context) {
        val changedLists = HashSet<String>()
        val newLists = HashSet<String>()
        val client = Connect.client(context)
        val store = TodoStore.get(context)

        // 1. Who's there, and Home Assistant's lists
        val hello = client.hello()
        val admin = (hello["you"] as? JsonObject)?.get("person")?.let { it as? JsonObject }?.get("admin")?.jsonPrimitive?.booleanOrNull == true
        prefs(context).edit().putBoolean("admin", admin).apply()
        val ha = hello["homeAssistant"] as? JsonObject
        val connected = ha?.get("connected")?.jsonPrimitive?.booleanOrNull == true
        val haLists = if (connected) {
            ha!!["lists"]?.jsonArray?.associate {
                val o = it.jsonObject
                o["entity"]!!.jsonPrimitive.content to (o["name"]?.jsonPrimitive?.contentOrNull ?: o["entity"]!!.jsonPrimitive.content)
            } ?: emptyMap()
        } else {
            emptyMap()
        }
        prefs(context).edit().putBoolean("ha", connected).putStringSet("ha_lists", haLists.map { "${it.key}\t${it.value}" }.toSet()).apply()

        // 2. Send what changed here: lists first (so their to-dos can name them), then to-dos
        store.ensureListRecords()
        val lists = store.listsToSend()
        if (lists.isNotEmpty()) {
            val body = buildJsonObject {
                put("lastWins", true)
                put("changes", JsonArray(lists.map { l ->
                    buildJsonObject {
                        put("c", TODO)
                        put("id", l.serverId!!)
                        put("base", l.rev)
                        if (l.isHousehold) put("owner", "household")
                        // only the owner says who it's shared with
                        if (canShare(context, l)) put("share", l.share)
                        put("deleted", l.deleted)
                        if (!l.deleted) put("data", listData(l))
                    }
                }))
            }
            val results = client.call("POST", "/api/v1/sync", body).jsonObject["results"]?.jsonArray ?: JsonArray(emptyList())
            val ok = HashMap<String, Long>()
            val refused = HashSet<String>()
            results.forEachIndexed { i, e ->
                val r = e.jsonObject
                val l = lists.getOrNull(i) ?: return@forEachIndexed
                if (r["ok"]?.jsonPrimitive?.booleanOrNull == true) ok[l.serverId!!] = r["rev"]?.jsonPrimitive?.longOrNull ?: 0 else refused.add(l.serverId!!)
            }
            store.markListsSent(ok, refused)
        }
        val byName = store.lists().associateBy { it.name }
        val localOnly = store.localListNames()
        val dirty = store.allRaw().filter { it.dirty && it.list !in localOnly }
        dirty.chunked(500).forEach { batch ->
            val body = buildJsonObject {
                put("lastWins", true)
                put("changes", JsonArray(batch.map { item ->
                    val list = byName[item.list]
                    buildJsonObject {
                        put("c", TODO)
                        put("id", item.id)
                        put("base", item.rev)
                        // on a household list: the household's, shared as the list is
                        if (list?.isHousehold == true) put("owner", "household")
                        // a to-do on a list is shared the way the list is (the server sees to that too)
                        put("share", list?.share ?: item.share)
                        put("deleted", item.deleted)
                        if (!item.deleted) put("data", toData(item, list))
                    }
                }))
            }
            val results = client.call("POST", "/api/v1/sync", body).jsonObject["results"]?.jsonArray ?: JsonArray(emptyList())
            val sent = HashMap<String, Long>()
            val gone = HashSet<String>()
            results.forEachIndexed { i, element ->
                val r = element.jsonObject
                val item = batch.getOrNull(i) ?: return@forEachIndexed
                when {
                    r["ok"]?.jsonPrimitive?.booleanOrNull == true -> sent[item.id] = r["rev"]?.jsonPrimitive?.longOrNull ?: 0
                    r["conflict"]?.jsonPrimitive?.booleanOrNull == true -> {
                        val current = r["current"] as? JsonObject
                        if (current == null || current["deleted"]?.jsonPrimitive?.booleanOrNull == true) {
                            gone.add(item.id)
                        } else {
                            // the server's copy wins
                            store.replaceId(item.id, fromData(item.id, current["data"]!!.jsonObject, current["rev"]?.jsonPrimitive?.longOrNull ?: 0, current["share"]?.jsonPrimitive?.contentOrNull ?: item.share).copy(dirty = false))
                        }
                    }
                    // not yours to change (view-only) or gone: take it back from the server below
                    else -> gone.add(item.id)
                }
            }
            store.markSent(sent, gone)
        }

        // 3. Get everyone else's changes
        var since = store.since
        var more = true
        while (more) {
            val answer = client.call("GET", "/api/v1/sync?c=$TODO&since=$since&limit=500").jsonObject
            val changes = answer["changes"]?.jsonArray ?: JsonArray(emptyList())
            val incoming = ArrayList<TodoItem>()
            val defs = ArrayList<TodoList>()
            val deleted = HashSet<String>()
            changes.forEach { element ->
                val ch = element.jsonObject
                val id = ch["id"]!!.jsonPrimitive.content
                val d = ch["data"] as? JsonObject
                if (ch["deleted"]?.jsonPrimitive?.booleanOrNull == true || d == null) {
                    deleted.add(id)
                } else if (d["kind"]?.jsonPrimitive?.contentOrNull == "list") {
                    defs.add(listFrom(id, d, ch, client.personId))
                } else {
                    incoming.add(fromData(id, d, ch["rev"]?.jsonPrimitive?.longOrNull ?: 0, ch["share"]?.jsonPrimitive?.contentOrNull ?: "private"))
                }
            }
            store.applyListDefs(defs, deleted, client.people.toMap())
            // a to-do on a household list names the list by its id: use its name here (it may have been renamed)
            val names = store.lists().filter { it.serverId != null }.associate { it.serverId to it.name }
            incoming.replaceAll { item -> item.listId?.let { names[it] }?.let { item.copy(list = it) } ?: item }
            val until = answer["until"]?.jsonPrimitive?.longOrNull ?: since
            more = answer["more"]?.jsonPrimitive?.booleanOrNull == true && until > since
            store.applyFromServer(incoming, deleted, until, haLists).let {
                changedLists.addAll(it.changedLists)
                newLists.addAll(it.newLists)
            }
            since = until
        }
        if (store.since == 0L || haLists.isNotEmpty()) store.applyFromServer(emptyList(), emptySet(), since, haLists).let { newLists.addAll(it.newLists) }
        // a quiet notification per changed list (and for new lists), only while the app isn't open
        TodoNotify.afterSync(context, changedLists, newLists)
    }

    private fun listData(l: TodoList) = buildJsonObject {
        put("kind", "list")
        val name = l.name.removeSuffix(l.nameSuffix).removeSuffix(" · Household")
        put("name", name)
        put("list", name)
        if (l.color != 0) put("color", String.format("#%06X", l.color and 0xFFFFFF))
        if (l.isShopping) put("type", "shopping")
    }

    private fun listFrom(id: String, d: JsonObject, ch: JsonObject, me: String?): TodoList {
        val name = d["name"]?.jsonPrimitive?.contentOrNull ?: d["list"]?.jsonPrimitive?.contentOrNull ?: TodoStore.DEFAULT_LIST
        val colour = d["color"]?.jsonPrimitive?.contentOrNull?.let { c -> try { android.graphics.Color.parseColor(c) } catch (_: Exception) { 0 } } ?: 0
        val owner = ch["owner"]?.jsonPrimitive?.contentOrNull
        return TodoList(
            name = name, color = colour, share = ch["share"]?.jsonPrimitive?.contentOrNull ?: "household",
            // your own lists (from your other phones) are just yours
            serverId = id, owner = owner?.takeIf { it != me }, rev = ch["rev"]?.jsonPrimitive?.longOrNull ?: 0,
            kind = d["type"]?.jsonPrimitive?.contentOrNull?.takeIf { it == "shopping" } ?: "todo",
        )
    }

    fun toData(item: TodoItem, list: TodoList? = null) = buildJsonObject {
        put("list", if (list?.serverId != null) item.list.removeSuffix(list.nameSuffix).removeSuffix(" · Household") else item.list)
        (list?.serverId ?: item.listId)?.let { put("listId", it) }
        put("title", item.title)
        put("done", item.done)
        item.due?.let { put("due", it) }
        item.dueDate?.let { put("dueDate", it) }
        item.notes?.let { put("notes", it) }
        put("order", item.order)
        item.ha?.let { put("ha", it) }
        item.haList?.let { put("haList", it) }
    }

    fun fromData(id: String, d: JsonObject, rev: Long, share: String) = TodoItem(
        id = id,
        list = d["list"]?.jsonPrimitive?.contentOrNull ?: TodoStore.DEFAULT_LIST,
        title = d["title"]?.jsonPrimitive?.contentOrNull.orEmpty(),
        done = d["done"]?.jsonPrimitive?.booleanOrNull == true,
        due = (d["due"] as? JsonPrimitive)?.longOrNull,
        dueDate = (d["dueDate"] as? JsonPrimitive)?.contentOrNull,
        notes = (d["notes"] as? JsonPrimitive)?.contentOrNull,
        order = (d["order"] as? JsonPrimitive)?.doubleOrNull ?: 0.0,
        ha = (d["ha"] as? JsonPrimitive)?.contentOrNull,
        haList = (d["haList"] as? JsonPrimitive)?.contentOrNull,
        listId = (d["listId"] as? JsonPrimitive)?.contentOrNull,
        rev = rev,
        dirty = false,
        share = share,
    )
}
