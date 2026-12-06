package org.plentysoftware.todo

import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import java.io.File
import java.nio.file.Files

/** 0.20.0: Sync with your other phone (and through a folder), and what's due today for Plenty Clock. */
class TodoPhoneSyncTest {
    private lateinit var dir: File
    private fun store(name: String) = TodoStore(File(dir, name))

    @Before
    fun setUp() {
        dir = Files.createTempDirectory("todo").toFile()
    }

    /** Everything [from] has, written into [to] the way the sync engine does it (lists first, then to-dos). */
    private fun copy(from: TodoStore, to: TodoStore) {
        val records = TodoPhoneSync.records(from)
        val (lists, items) = records.entries.partition { (it.value["kind"] as? JsonPrimitive)?.content == "list" }
        (lists + items).forEach { (id, data) ->
            val here = if (to.listByKey(id) != null || to.rawItem(id) != null) id else null
            TodoPhoneSync.write(to, here, data)
        }
    }

    @Test
    fun everyListHasAKeyThatStays() {
        val a = store("a.json")
        val key = a.lists().single().key
        assertTrue(key.startsWith("l_"))
        a.addList(TodoList("House"))
        assertEquals(key, store("a.json").list(TodoStore.DEFAULT_LIST)!!.key)
        assertEquals(2, store("a.json").keptLists().map { it.key }.toSet().size)
    }

    @Test
    fun listsAndToDosGoAcrossAndReadBackTheSame() {
        val a = store("a.json")
        val b = store("b.json")
        a.addList(TodoList("House", color = TodoPrefs.NOTE_COLOURS[2], pinned = true))
        val bins = a.addItem("House", "Bins")
        a.update(a.item(bins.id)!!.copy(notes = "Green one", dueDate = "2026-12-08"))
        copy(a, b)
        val house = b.list("House")!!
        assertEquals(a.list("House")!!.key, house.key)
        assertEquals(TodoPrefs.NOTE_COLOURS[2], house.color)
        assertTrue(house.pinned)
        val got = b.item(bins.id)!!
        assertEquals("Bins", got.title)
        assertEquals("Green one", got.notes)
        assertEquals("2026-12-08", got.dueDate)
        // reading back what was written gives the same records: no echo back to the other phone
        val fromA = TodoPhoneSync.records(a)
        val fromB = TodoPhoneSync.records(b)
        fromA.forEach { (id, data) -> assertEquals(id, data, fromB[id]) }
    }

    @Test
    fun bothPhonesToDoListBecomeOne() {
        // each phone made "To do" on its own: the one coming in takes over the one here, rather than a second
        val a = store("a.json")
        val b = store("b.json")
        b.addItem(TodoStore.DEFAULT_LIST, "Only on B")
        a.addItem(TodoStore.DEFAULT_LIST, "Only on A")
        copy(a, b)
        assertEquals(listOf(TodoStore.DEFAULT_LIST), b.lists().map { it.name })
        assertEquals(a.list(TodoStore.DEFAULT_LIST)!!.key, b.list(TodoStore.DEFAULT_LIST)!!.key)
        assertEquals(setOf("Only on A", "Only on B"), b.items(TodoStore.DEFAULT_LIST).map { it.title }.toSet())
    }

    @Test
    fun aToDoOnAListThisPhoneDoesntHaveIsLeftOut() {
        val b = store("b.json")
        val data = buildJsonObject {
            put("key", "t_x")
            put("listId", "l_nothere")
            put("title", "Lost")
            put("done", false)
            put("order", 0.0)
            put("updated", 5L)
        }
        assertNull(TodoPhoneSync.write(b, null, data))
        assertNull(b.item("t_x"))
    }

    @Test
    fun aNameTakenByAListThatIsntYoursIsNotTakenOver() {
        val b = store("b.json")
        b.applyListDefs(listOf(TodoList("Groceries", serverId = "hh1", owner = "household", share = "household", rev = 1)), emptySet())
        val data = TodoPhoneSync.listData(TodoList("Groceries", key = "l_fromA"))
        assertNull(TodoPhoneSync.write(b, null, data))
        assertEquals("household", b.list("Groceries")!!.owner)
    }

    @Test
    fun whatGoesToTheOtherPhone() {
        val own = TodoList("Mine", key = "l_1")
        assertTrue(TodoPhoneSync.syncs(own, connectKeeps = false))
        assertFalse(TodoPhoneSync.syncs(own.copy(local = true), connectKeeps = false))
        assertFalse(TodoPhoneSync.syncs(own.copy(haList = "todo.shopping_list"), connectKeeps = false))
        assertFalse(TodoPhoneSync.syncs(own.copy(owner = "household"), connectKeeps = false))
        // Plenty Connect keeps it in step already: both phones get it from there
        assertTrue(TodoPhoneSync.syncs(own.copy(serverId = "list_1"), connectKeeps = false))
        assertFalse(TodoPhoneSync.syncs(own.copy(serverId = "list_1"), connectKeeps = true))
    }

    @Test
    fun aRenameAndATickComeAcross() {
        val a = store("a.json")
        val b = store("b.json")
        a.addList(TodoList("House"))
        val bins = a.addItem("House", "Bins")
        copy(a, b)
        a.updateList("House", a.list("House")!!.copy(name = "Home"))
        a.update(a.item(bins.id)!!.copy(done = true))
        copy(a, b)
        assertNull(b.list("House"))
        assertTrue(b.item(bins.id)!!.done)
        assertEquals("Home", b.item(bins.id)!!.list)
    }

    @Test
    fun deletesGoToTheBinPath() {
        val a = store("a.json")
        a.addList(TodoList("House"))
        val bins = a.addItem("House", "Bins")
        val key = a.list("House")!!.key
        TodoPhoneSync.delete(a, bins.id)
        assertNull(a.item(bins.id))
        TodoPhoneSync.delete(a, key)
        assertNull(a.list("House"))
    }

    @Test
    fun dueTodayForPlentyClock() {
        val s = store("s.json")
        s.addList(TodoList("Shop", kind = "shopping"))
        val now = System.currentTimeMillis()
        val today = TodoText.startOfDay(now)
        fun add(list: String, title: String, f: (TodoItem) -> TodoItem) = s.addItem(list, title).let { s.update(f(s.item(it.id)!!)) }
        add(TodoStore.DEFAULT_LIST, "Later today") { it.copy(due = TodoText.endOfDay(now) - 60_000) }
        add(TodoStore.DEFAULT_LIST, "Yesterday") { it.copy(due = today - 3_600_000) }
        add(TodoStore.DEFAULT_LIST, "All day") { it.copy(dueDate = TodoText.dayString(today)) }
        add(TodoStore.DEFAULT_LIST, "Tomorrow") { it.copy(dueDate = TodoText.dayString(today + 36 * 3_600_000L)) }
        add(TodoStore.DEFAULT_LIST, "Done") { it.copy(due = today + 60_000, done = true) }
        add(TodoStore.DEFAULT_LIST, "No date") { it }
        add("Shop", "Milk") { it.copy(due = today + 60_000) }
        val rows = TodoToday.rows(s, now)
        assertEquals(listOf("Yesterday", "All day", "Later today"), rows.map { it.title })
        assertEquals(listOf(true, false, true), rows.map { it.hasTime })
        assertEquals(TodoStore.DEFAULT_LIST, rows.first().list)
        repeat(60) { i -> add(TodoStore.DEFAULT_LIST, "Old $i") { it.copy(due = today - 86_400_000L - i) } }
        assertEquals(TodoToday.MAX, TodoToday.rows(s, now).size)
    }

    @Test
    fun shoppingListsAreMarkedForTheServer() {
        val shop = TodoList("Groceries", kind = "shopping", serverId = "list_g")
        val item = TodoItem(list = "Groceries", title = "Milk")
        assertEquals(true, (TodoSync.toData(item, shop)["shopping"] as? JsonPrimitive)?.booleanOrNull)
        assertNull(TodoSync.toData(item, TodoList("House"))["shopping"])
        // a list made a shopping list on the web page (shopping: true) is one here
        val fromWeb = TodoSync.listFromRecord("list_w", buildJsonObject { put("kind", "list"); put("name", "Weekly shop"); put("shopping", true) }, "household", null)
        assertTrue(fromWeb.isShopping)
        val old = TodoSync.listFromRecord("list_o", buildJsonObject { put("kind", "list"); put("name", "Old"); put("type", "shopping") }, "private", null)
        assertTrue(old.isShopping)
    }

    @Test
    fun aFullServerKeepsTheChangeHere() {
        assertNotNull(TodoSync.waitWords(buildJsonObject { put("error", "full"); put("message", "Your space is full.") }))
        assertEquals("Your space is full.", TodoSync.waitWords(buildJsonObject { put("error", "full"); put("message", "Your space is full.") }))
        assertNull(TodoSync.waitWords(buildJsonObject { put("error", "not-allowed") }))
        assertNull(TodoSync.waitWords(buildJsonObject { put("ok", true) }))
    }

    @Test
    fun theServersReasonIsShownInPlainWords() {
        // its own words when it gave some, plain ones for a code without
        assertEquals("Your space is full.", TodoSync.problemWords(buildJsonObject { put("error", "full"); put("message", "Your space is full.") }, "a"))
        assertEquals(org.plentysoftware.connect.ConnectProblem.wordsFor("view-only"), TodoSync.problemWords(buildJsonObject { put("error", "view-only") }, "a"))
        assertEquals("Not yours.", TodoSync.problemWords(buildJsonObject { put("error", "not-owner"); put("message", "Not yours.") }, "a"))
        // kept, or a conflict (the server's copy is taken): nothing to say
        assertNull(TodoSync.problemWords(buildJsonObject { put("ok", true) }, "a"))
        assertNull(TodoSync.problemWords(buildJsonObject { put("conflict", true) }, "a"))
        // the first reason, and how many more
        assertNull(TodoSync.summary(emptyList()) { "+$it" })
        assertEquals("Full.", TodoSync.summary(listOf("Full.")) { "+$it" })
        assertEquals("Full. +2", TodoSync.summary(listOf("Full.", "Too big.", "Full.")) { "+$it" })
    }
}
