package family.plenty.todo

import android.content.Context
import family.plenty.connect.Connect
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
 * If the same to-do changed on the server and here before a sync, the server's copy wins (it may have come
 * from Home Assistant); your change is dropped. Anything you change while offline goes up next time.
 */
object TodoSync {
    const val TODO = "todo"
    private const val EVERY = 60 * 1000L
    private val running = AtomicBoolean(false)

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_todo_sync", Context.MODE_PRIVATE)

    /** Home Assistant on the server: connected, and which lists. Saved from the last sync. */
    fun haConnected(c: Context) = prefs(c).getBoolean("ha", false)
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
        val hello = client.call("GET", "/api/v1/hello?app=todo&version=" + Connect.appVersion(context)).jsonObject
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

        // 2. Send what changed here
        val dirty = store.allRaw().filter { it.dirty }
        dirty.chunked(500).forEach { batch ->
            val body = buildJsonObject {
                put("changes", JsonArray(batch.map { item ->
                    buildJsonObject {
                        put("c", TODO)
                        put("id", item.id)
                        put("base", item.rev)
                        put("share", item.share)
                        put("deleted", item.deleted)
                        if (!item.deleted) put("data", toData(item))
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
            val deleted = HashSet<String>()
            changes.forEach { element ->
                val ch = element.jsonObject
                val id = ch["id"]!!.jsonPrimitive.content
                if (ch["deleted"]?.jsonPrimitive?.booleanOrNull == true || ch["data"] !is JsonObject) {
                    deleted.add(id)
                } else {
                    incoming.add(fromData(id, ch["data"]!!.jsonObject, ch["rev"]?.jsonPrimitive?.longOrNull ?: 0, ch["share"]?.jsonPrimitive?.contentOrNull ?: "private"))
                }
            }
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

    fun toData(item: TodoItem) = buildJsonObject {
        put("list", item.list)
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
        rev = rev,
        dirty = false,
        share = share,
    )
}
