package org.plentysoftware.todo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import java.io.File
import java.nio.file.Files

/** 0.9: archived and pinned with your lists, no second copies after a reinstall or rejoining, nothing lost. */
class TodoSyncStoreTest {
    private lateinit var dir: File
    private fun store(name: String = "todo.json") = TodoStore(File(dir, name))

    @Before
    fun setUp() {
        dir = Files.createTempDirectory("todo").toFile()
    }

    /** A list of yours that the server knows. */
    private fun synced(s: TodoStore, name: String, id: String): TodoList {
        s.addList(TodoList(name))
        s.ensureListRecords()
        val l = s.list(name)!!
        val withId = if (l.serverId == id) l else l.copy(serverId = id)
        s.updateList(name, withId)
        s.markListsSent(mapOf(id to 3L), emptySet())
        return s.list(name)!!
    }

    @Test
    fun archivingYourOwnListGoesToTheServer() {
        val s = store()
        synced(s, "House", "list_house")
        assertFalse(s.list("House")!!.dirty)
        s.setListFlags("House", archived = true)
        assertTrue(s.list("House")!!.archived)
        assertTrue(s.listsToSend().any { it.serverId == "list_house" && it.archived })
    }

    @Test
    fun archivedStaysWhenTheServerSaysNothingAboutIt() {
        val s = store()
        synced(s, "House", "list_house")
        s.setListFlags("House", archived = true)
        s.markListsSent(mapOf("list_house" to 4L), emptySet())
        // an older record (before 0.9) has no flags: the phone's stay
        s.applyListDefs(listOf(TodoList("House", serverId = "list_house", rev = 5)), emptySet())
        assertTrue(s.list("House")!!.archived)
        // a record that says: it wins (another phone of yours took it out of Archived)
        s.applyListDefs(listOf(TodoList("House", serverId = "list_house", rev = 6, archived = false, pinned = true, flagsFromServer = true)), emptySet())
        assertFalse(s.list("House")!!.archived)
        assertTrue(s.list("House")!!.pinned)
    }

    @Test
    fun othersListsKeepArchivedOnThisPhone() {
        val s = store()
        s.applyListDefs(listOf(TodoList("Groceries", serverId = "hh1", owner = "household", share = "household", rev = 1)), emptySet())
        s.setListFlags("Groceries", archived = true)
        assertTrue(s.listsToSend().none { it.serverId == "hh1" })
        s.applyListDefs(listOf(TodoList("Groceries", serverId = "hh1", owner = "household", share = "household", rev = 2, flagsFromServer = true)), emptySet())
        assertTrue(s.list("Groceries")!!.archived)
    }

    @Test
    fun recolouringAListYouCanChangeIsSent() {
        val s = store()
        synced(s, "House", "list_house")
        s.setListFlags("House", color = 0xFFD5F0DB.toInt())
        assertTrue(s.list("House")!!.dirty)
    }

    @Test
    fun aReinstallTakesTheServersListBackInsteadOfMakingASecond() {
        // a new install starts with "To do", never sent
        val s = store()
        s.applyListDefs(listOf(TodoList("To do", serverId = "list_old", rev = 7)), emptySet())
        assertEquals(1, s.lists().count { it.name.equals("To do", true) })
        assertEquals("list_old", s.list("To do")!!.serverId)
        s.ensureListRecords()
        assertTrue(s.listsToSend().isEmpty())
    }

    @Test
    fun leavingAndJoiningAgainMakesNoCopies() {
        val s = store()
        synced(s, "House", "list_house")
        s.applyListDefs(listOf(TodoList("Groceries", serverId = "hh1", owner = "household", share = "household", rev = 1)), emptySet())
        s.applyListDefs(listOf(TodoList("Camping gear", serverId = "sam.l1", owner = "sam", share = "people:me=edit", rev = 1)), emptySet())
        s.applyFromServer(listOf(TodoItem(id = "sam.t1", list = "Camping gear", title = "Tent pegs", listId = "sam.l1", dirty = false, rev = 1)), emptySet(), 10, emptyMap())
        s.applyFromServer(listOf(TodoItem(id = "hh.t1", list = "Groceries", title = "Milk", listId = "hh1", dirty = false, rev = 1)), emptySet(), 11, emptyMap())

        s.forgetServer()
        // Sam's list and its to-dos went with the server; yours and the household's stayed
        assertNull(s.list("Camping gear"))
        assertNull(s.item("sam.t1"))
        assertNotNull(s.list("Groceries"))
        assertEquals(0, s.since)

        // joining again: the server's lists come first, and the ones here take their records back
        s.applyListDefs(listOf(TodoList("House", serverId = "list_house", rev = 3), TodoList("Groceries", serverId = "hh1", owner = "household", share = "household", rev = 1)), emptySet())
        // the household's milk wasn't changed here since leaving: the server's copy (Sam ticked it) wins
        s.applyFromServer(listOf(TodoItem(id = "hh.t1", list = "Groceries", title = "Milk", done = true, listId = "hh1", dirty = false, rev = 2)), emptySet(), 12, emptyMap())
        s.ensureListRecords()
        assertEquals(listOf("Groceries", "House", TodoStore.DEFAULT_LIST).sorted(), s.lists().map { it.name }.sorted())
        assertEquals("hh1", s.list("Groceries")!!.serverId)
        assertEquals("household", s.list("Groceries")!!.owner)
        assertEquals("list_house", s.list("House")!!.serverId)
        assertTrue(s.item("hh.t1")!!.done)
        assertFalse(s.item("hh.t1")!!.dirty)
        // nothing new goes up for them
        assertTrue(s.listsToSend().none { it.name == "House" || it.name == "Groceries" })
    }

    @Test
    fun aChangeMadeAfterLeavingStillGoesUp() {
        val s = store()
        s.applyFromServer(listOf(TodoItem(id = "x1", list = TodoStore.DEFAULT_LIST, title = "Bins", dirty = false, rev = 1, updated = 1000)), emptySet(), 5, emptyMap())
        s.forgetServer()
        Thread.sleep(5)
        s.update(s.item("x1")!!.copy(title = "Bins out"))
        s.applyFromServer(listOf(TodoItem(id = "x1", list = TodoStore.DEFAULT_LIST, title = "Bins", dirty = false, rev = 2)), emptySet(), 6, emptyMap())
        assertEquals("Bins out", s.item("x1")!!.title)
        assertTrue(s.item("x1")!!.dirty)
    }

    @Test
    fun aRefusedChangeComesBackFromTheServer() {
        val s = store()
        val item = s.addItem(TodoStore.DEFAULT_LIST, "view only")
        s.applyFromServer(emptyList(), emptySet(), 20, emptyMap())
        s.markSent(emptyMap(), emptySet(), refused = setOf(item.id))
        assertNull(s.item(item.id))
        // the next pull starts from the beginning, so it's back straight away
        assertEquals(0, s.since)
    }

    @Test
    fun aDeletedListWaitsForTheServerAndItsNameIsFreeAgain() {
        val s = store()
        synced(s, "Shop", "list_shop")
        s.deleteList("Shop")
        assertNull(s.list("Shop"))
        assertTrue(s.listsToSend().any { it.serverId == "list_shop" && it.deleted })
        // arranging lists keeps it waiting to be sent
        s.reorderLists(listOf(TodoStore.DEFAULT_LIST))
        assertTrue(s.listsToSend().any { it.serverId == "list_shop" && it.deleted })
        assertTrue(s.addList(TodoList("Shop")))
        assertEquals(1, s.lists().count { it.name == "Shop" })
        s.markListsSent(mapOf("list_shop" to 4L), emptySet())
        assertTrue(s.listsToSend().none { it.serverId == "list_shop" })
        assertNotNull(s.list("Shop"))
    }

    @Test
    fun namesAreTheSameWhateverTheCase() {
        val s = store()
        s.addList(TodoList("Groceries"))
        assertTrue(s.nameTaken("groceries"))
        assertFalse(s.nameTaken("groceries", except = "Groceries"))
        assertFalse(s.addList(TodoList("GROCERIES")))
        assertEquals(1, s.lists().count { it.name.equals("groceries", true) })
    }

    @Test
    fun importBringsArchivedAndPinsForListsYouHave() {
        val old = store("old.json")
        old.addList(TodoList("House"))
        old.setListFlags("House", archived = true)
        old.setListFlags(TodoStore.DEFAULT_LIST, pinned = true)
        val text = old.exportJson()
        val s = store()
        s.addList(TodoList("house"))
        s.importJson(text)
        assertTrue(s.list("house")!!.archived)
        assertTrue(s.list(TodoStore.DEFAULT_LIST)!!.pinned)
        assertEquals(1, s.lists().count { it.name.equals("house", true) })
    }

    @Test
    fun importedListsRememberTheirServerRecord() {
        val old = store("old.json")
        synced(old, "House", "list_house")
        old.addItem("House", "Mow")
        val s = store()
        s.applyFromServer(emptyList(), emptySet(), 30, emptyMap())
        s.importJson(old.exportJson())
        assertEquals("list_house", s.list("House")!!.was)
        assertNull(s.list("House")!!.serverId)
        assertEquals(0, s.since)
        // joined to that server: the record is taken back, not made again
        s.applyListDefs(listOf(TodoList("House", serverId = "list_house", rev = 3)), emptySet())
        assertEquals("list_house", s.list("House")!!.serverId)
        assertEquals("list_house", s.items("House").single().listId)
    }

    @Test
    fun anUnreadableFileIsKept() {
        val f = File(dir, "todo.json")
        f.writeText("{ not json")
        val s = TodoStore(f)
        assertEquals(listOf(TodoStore.DEFAULT_LIST), s.lists().map { it.name })
        assertTrue(dir.listFiles()!!.any { it.name.startsWith("todo.json.unreadable-") && it.readText() == "{ not json" })
    }

    @Test
    fun anOldInstallsThingsComeBackOnceUnderThisInstallsName() {
        val s = store()
        val def = TodoList("From your old phone (list)", share = "private", rev = 4)
        s.restoreList("old.l1", "me.old_l1", def)
        s.restoreItem("old.t1", TodoItem(id = "me.old_t1", list = "From your old phone (list)", title = "From your old phone (to-do)", listId = "me.old_l1", dirty = false, rev = 4))
        assertEquals("me.old_l1", s.list("From your old phone (list)")!!.serverId)
        assertEquals("From your old phone (list)", s.item("me.old_t1")!!.list)
        assertTrue(s.hasRecord("me.old_l1"))
        assertTrue(s.hasRecord("me.old_t1"))
        // again (a sync that stopped half way): nothing doubled
        s.restoreList("old.l1", "me.old_l1", def)
        s.restoreItem("old.t1", TodoItem(id = "me.old_t1", list = "x", title = "y", listId = "me.old_l1"))
        assertEquals(1, s.lists().count { it.name.startsWith("From your old phone") })
        assertEquals(1, s.items().count { it.title.startsWith("From your old phone") })
        assertTrue(s.listsToSend().isEmpty())
        // the server said no: it goes, quietly
        s.dropRecord("me.old_t1")
        assertNull(s.item("me.old_t1"))
    }

    @Test
    fun anOldInstallsListAlreadyPulledTakesTheNewName() {
        val s = store()
        s.applyListDefs(listOf(TodoList("Old", serverId = "old.l1", rev = 2)), emptySet())
        s.applyFromServer(listOf(TodoItem(id = "old.t1", list = "Old", title = "a", listId = "old.l1", dirty = false, rev = 2)), emptySet(), 3, emptyMap())
        s.restoreList("old.l1", "me.old_l1", TodoList("Old", rev = 2))
        s.restoreItem("old.t1", TodoItem(id = "me.old_t1", list = "Old", title = "a", listId = "me.old_l1", dirty = false, rev = 2))
        assertEquals(1, s.lists().count { it.name == "Old" })
        assertEquals("me.old_l1", s.list("Old")!!.serverId)
        assertNull(s.item("old.t1"))
        assertEquals("me.old_l1", s.item("me.old_t1")!!.listId)
    }

    @Test
    fun aSecondListOfYoursWithTheSameNameShowsApart() {
        val s = store()
        synced(s, "Shop", "list_a")
        s.addItem("Shop", "milk")
        s.applyListDefs(listOf(TodoList("Shop", serverId = "list_b", rev = 2)), emptySet())
        assertEquals("list_a", s.list("Shop")!!.serverId)
        assertEquals("list_b", s.list("Shop (2)")!!.serverId)
        // the next change to it keeps the name it has here
        s.applyListDefs(listOf(TodoList("Shop", serverId = "list_b", rev = 3, color = 5)), emptySet())
        assertEquals(5, s.list("Shop (2)")!!.color)
        assertEquals(listOf("milk"), s.items("Shop").map { it.title })
        assertTrue(s.items("Shop (2)").isEmpty())
    }
}
