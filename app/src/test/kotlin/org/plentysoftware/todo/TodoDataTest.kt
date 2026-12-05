package org.plentysoftware.todo

import org.junit.Assert.assertEquals
import org.junit.Test

/** A list sent as text ("[ ] Milk (Tomorrow)") loses only the due date asText added, never the to-do's own brackets. */
class TodoDataTest {
    private fun clean(line: String) = line.replace(TodoData.DUE_SUFFIX, "").trim()

    @Test
    fun takesOffDueDates() {
        assertEquals("Bins", clean("Bins (Tomorrow)"))
        assertEquals("Pay rent", clean("Pay rent (Today 5:30 pm)"))
        assertEquals("Dentist", clean("Dentist (Mon, 8 Dec 9:00 am)"))
        assertEquals("Call the bank", clean("Call the bank (Yesterday)"))
    }

    @Test
    fun keepsTheToDosOwnBrackets() {
        assertEquals("Milk (2 L)", clean("Milk (2 L)"))
        assertEquals("Eggs (free range)", clean("Eggs (free range)"))
        assertEquals("Milk (2 L)", clean("Milk (2 L) (Tomorrow)"))
    }
}
