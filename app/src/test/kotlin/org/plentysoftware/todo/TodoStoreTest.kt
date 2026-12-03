package org.plentysoftware.todo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import java.io.File
import java.nio.file.Files

class TodoStoreTest {
    private lateinit var dir: File
    private fun store() = TodoStore(File(dir, "todo.json"))

    @Before
    fun setUp() {
        dir = Files.createTempDirectory("todo").toFile()
    }

    @Test
    fun startsWithOneList() {
        assertEquals(listOf(TodoStore.DEFAULT_LIST), store().lists().map { it.name })
    }

    @Test
    fun addsNewestOnTopAndKeepsAfterReload() {
        val s = store()
        s.addItem(TodoStore.DEFAULT_LIST, "first")
        s.addItem(TodoStore.DEFAULT_LIST, " second ")
        assertEquals(listOf("second", "first"), s.items(TodoStore.DEFAULT_LIST).map { it.title })
        assertEquals(listOf("second", "first"), store().items(TodoStore.DEFAULT_LIST).map { it.title })
    }

    @Test
    fun doneGoesToTheBottom() {
        val s = store()
        val a = s.addItem(TodoStore.DEFAULT_LIST, "a")
        s.addItem(TodoStore.DEFAULT_LIST, "b")
        s.update(a.copy(done = false))
        s.update(s.item(s.items().first().id)!!.copy(done = true))
        assertEquals(listOf("a", "b"), s.items().map { it.title })
        assertTrue(s.items().last().done)
    }

    @Test
    fun reorderAndClearDone() {
        val s = store()
        val a = s.addItem(TodoStore.DEFAULT_LIST, "a")
        val b = s.addItem(TodoStore.DEFAULT_LIST, "b")
        s.reorder(listOf(a.id, b.id))
        assertEquals(listOf("a", "b"), s.items().map { it.title })
        s.update(s.item(a.id)!!.copy(done = true))
        s.clearDone(TodoStore.DEFAULT_LIST)
        assertEquals(listOf("b"), s.items().map { it.title })
        // kept (deleted) until the server knows
        assertTrue(s.allRaw().first { it.id == a.id }.deleted)
        s.markSent(mapOf(a.id to 5L), emptySet())
        assertNull(s.allRaw().firstOrNull { it.id == a.id })
    }

    @Test
    fun renamingAListMovesItsTodos() {
        val s = store()
        s.addItem(TodoStore.DEFAULT_LIST, "a")
        s.updateList(TodoStore.DEFAULT_LIST, TodoList("Home", share = "household"))
        assertEquals(listOf("Home"), s.lists().map { it.name })
        assertEquals("Home", s.items().single().list)
        assertEquals("household", s.items().single().share)
    }

    @Test
    fun deletingAListDeletesItsTodos() {
        val s = store()
        s.addList(TodoList("Shop"))
        s.addItem("Shop", "milk")
        s.addItem(TodoStore.DEFAULT_LIST, "keep")
        s.deleteList("Shop")
        assertEquals(listOf("keep"), s.items().map { it.title })
        assertFalse(s.lists().any { it.name == "Shop" })
    }

    @Test
    fun serverChangesDontOverwriteUnsentOnes() {
        val s = store()
        val mine = s.addItem(TodoStore.DEFAULT_LIST, "mine")
        s.applyFromServer(listOf(mine.copy(title = "theirs"), TodoItem(id = "x", list = "Shop", title = "eggs")), emptySet(), 10, emptyMap())
        assertEquals("mine", s.item(mine.id)!!.title)
        assertEquals("eggs", s.item("x")!!.title)
        assertTrue(s.lists().any { it.name == "Shop" })
        assertEquals(10, s.since)
        s.applyFromServer(emptyList(), setOf("x"), 11, emptyMap())
        assertNull(s.item("x"))
    }

    @Test
    fun homeAssistantListsAppearOnceAndStayUnlinked() {
        val s = store()
        s.applyFromServer(emptyList(), emptySet(), 1, mapOf("todo.shopping_list" to "Shopping list"))
        assertEquals("todo.shopping_list", s.list("Shopping list")!!.haList)
        s.updateList("Shopping list", s.list("Shopping list")!!.copy(haList = null))
        s.applyFromServer(emptyList(), emptySet(), 2, mapOf("todo.shopping_list" to "Shopping list"))
        assertNull(s.list("Shopping list")!!.haList)
        assertEquals(2, s.lists().size)
    }

    @Test
    fun backupRoundTrip() {
        val s = store()
        s.addList(TodoList("Shop", color = 5))
        s.addItem("Shop", "milk")
        val text = s.exportJson()
        val other = TodoStore(File(Files.createTempDirectory("todo2").toFile(), "todo.json"))
        other.importJson(text)
        assertEquals("milk", other.items("Shop").single().title)
        assertEquals(5, other.list("Shop")!!.color)
        other.importJson(text)
        assertEquals(1, other.items("Shop").size)
    }

    @Test
    fun dueWords() {
        val now = System.currentTimeMillis()
        val late = TodoItem(list = "a", title = "x", due = now - 60_000)
        assertTrue(TodoText.isLate(late))
        assertTrue(TodoText.isTodayOrLate(late))
        val today = TodoItem(list = "a", title = "x", due = TodoText.startOfDay(now), dueDate = TodoText.dayString(now))
        assertFalse(TodoText.isLate(today))
        assertTrue(TodoText.isTodayOrLate(today))
        val later = TodoItem(list = "a", title = "x", due = now + 3 * 86_400_000L)
        assertFalse(TodoText.isTodayOrLate(later))
    }

    @Test
    fun homeAssistantShoppingListIsAShoppingList() {
        val s = store()
        s.applyFromServer(emptyList(), emptySet(), 1, mapOf("todo.shopping_list" to "Shopping list", "todo.house" to "House"))
        assertTrue(s.list("Shopping list")!!.isShopping)
        assertFalse(s.list("House")!!.isShopping)
    }

    @Test
    fun whatOthersChangedIsReported() {
        val s = store()
        val mine = s.addItem(TodoStore.DEFAULT_LIST, "mine")
        s.markSent(mapOf(mine.id to 1L), emptySet())
        // my own change coming back unchanged isn't news
        val same = s.applyFromServer(listOf(s.item(mine.id)!!.copy(rev = 1)), emptySet(), 1, emptyMap())
        assertTrue(same.changedLists.isEmpty())
        val other = s.applyFromServer(listOf(s.item(mine.id)!!.copy(title = "changed by Emily", rev = 2), TodoItem(id = "n", list = "Emily", title = "x")), emptySet(), 2, emptyMap())
        assertEquals(setOf(TodoStore.DEFAULT_LIST), other.changedLists)
        assertEquals(setOf("Emily"), other.newLists)
    }

    @Test
    fun tickingARepeatBringsTheNextOne() {
        val s = store()
        val day = TodoText.startOfDay(System.currentTimeMillis())
        val item = s.addItem(TodoStore.DEFAULT_LIST, "Bins")
        s.update(item.copy(due = day, dueDate = TodoText.dayString(day), repeat = "weekly"))
        s.update(s.item(item.id)!!.copy(done = true))
        val open = s.items().filter { !it.done }
        assertEquals(1, open.size)
        assertEquals("Bins", open[0].title)
        assertEquals("weekly", open[0].repeat)
        assertTrue(open[0].due!! >= day + 6 * 86_400_000L)
        assertEquals(TodoText.dayString(open[0].due!!), open[0].dueDate)
        // and the ticked one doesn't repeat again
        assertNull(s.item(item.id)!!.repeat)
    }

    @Test
    fun repeatsSkipWeekendsAndNeverLandInThePast() {
        val c = java.util.Calendar.getInstance().apply { set(2026, 10, 27, 0, 0, 0); set(java.util.Calendar.MILLISECOND, 0) } // a Friday, in the past
        val next = TodoRepeat.next(TodoItem(list = "a", title = "x", due = c.timeInMillis, dueDate = TodoText.dayString(c.timeInMillis), repeat = "weekdays"))!!
        val n = java.util.Calendar.getInstance().apply { timeInMillis = next.due!! }
        assertTrue(n.get(java.util.Calendar.DAY_OF_WEEK) != java.util.Calendar.SATURDAY && n.get(java.util.Calendar.DAY_OF_WEEK) != java.util.Calendar.SUNDAY)
        assertTrue(next.due!! >= TodoText.startOfDay(System.currentTimeMillis()))
    }

    @Test
    fun newToDosCanGoAtTheBottom() {
        val s = store()
        s.addItem(TodoStore.DEFAULT_LIST, "first", top = false)
        s.addItem(TodoStore.DEFAULT_LIST, "second", top = false)
        assertEquals(listOf("first", "second"), s.items().map { it.title })
    }

    @Test
    fun pinArchiveAndReorderLists() {
        val s = store()
        s.addList(TodoList("A"))
        s.addList(TodoList("B"))
        s.setListFlags("B", pinned = true)
        s.setListFlags("A", archived = true)
        assertTrue(s.list("B")!!.pinned)
        assertTrue(s.list("A")!!.archived)
        s.reorderLists(listOf("B", "A", TodoStore.DEFAULT_LIST))
        assertEquals(listOf("B", "A", TodoStore.DEFAULT_LIST), s.lists().map { it.name })
    }

    @Test
    fun remindersAtTheirTime() {
        val day = TodoText.startOfDay(System.currentTimeMillis() + 3 * 86_400_000L)
        val allDay = TodoItem(list = "a", title = "x", due = day, dueDate = TodoText.dayString(day))
        assertEquals(day + 9 * 3_600_000L, TodoReminders.remindAt(allDay, 9 * 60))
        val timed = TodoItem(list = "a", title = "x", due = day + 18 * 3_600_000L, remindBefore = 60)
        assertEquals(day + 17 * 3_600_000L, TodoReminders.remindAt(timed, 9 * 60))
    }
}
