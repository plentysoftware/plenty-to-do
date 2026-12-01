package family.plenty.todo

import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.content.res.ColorStateList
import android.text.format.DateFormat
import android.view.LayoutInflater
import androidx.appcompat.app.AlertDialog
import family.plenty.todo.databinding.DialogItemBinding
import family.plenty.todo.databinding.DialogListBinding
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.dialogs.RadioGroupDialog
import org.fossify.commons.extensions.beVisibleIf
import org.fossify.commons.extensions.getAlertDialogBuilder
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setupDialogStuff
import org.fossify.commons.extensions.showKeyboard
import org.fossify.commons.extensions.toast
import org.fossify.commons.models.RadioItem
import java.util.Calendar

/** Colours a list can have (its dot on the main screen). 0 is "no colour". */
val LIST_COLORS = listOf(0, 0xFF2FBF71.toInt(), 0xFF4C8DF6.toInt(), 0xFFF2A93B.toInt(), 0xFFE5484D.toInt(), 0xFF9B6BF2.toInt(), 0xFF14B8A6.toInt(), 0xFFEC4899.toInt())

/**
 * Make a new list or change one: its name, colour, whether the household shares it, and which Home
 * Assistant list it's kept in step with (when Plenty Connect is linked to Home Assistant).
 */
class ListDialog(val activity: BaseSimpleActivity, val list: TodoList?, val done: (String) -> Unit) {
    private val store = TodoStore.get(activity)
    private val b = DialogListBinding.inflate(LayoutInflater.from(activity))
    private var color = list?.color ?: LIST_COLORS[1]
    private var haList = list?.haList

    init {
        val connected = family.plenty.connect.Connect.client(activity).isJoined
        b.listName.setText(list?.name.orEmpty())
        b.listShared.isChecked = list?.share == "household"
        b.listShared.beVisibleIf(connected)
        b.listSharedInfo.beVisibleIf(connected)
        val ha = TodoSync.haConnected(activity) && connected
        b.listHa.beVisibleIf(ha)
        drawHa()
        b.listHa.setOnClickListener {
            val lists = TodoSync.haLists(activity)
            val items = arrayListOf(RadioItem(0, activity.getString(R.string.td_ha_none), ""))
            lists.entries.forEachIndexed { i, (entity, name) -> items.add(RadioItem(i + 1, name, entity)) }
            RadioGroupDialog(activity, items, items.firstOrNull { it.value == (haList ?: "") }?.id ?: 0, R.string.td_ha_list) {
                haList = (it as String).ifEmpty { null }
                drawHa()
            }
        }
        b.listColors.removeAllViews()
        LIST_COLORS.forEach { c ->
            val dot = android.widget.ImageView(activity)
            val size = activity.resources.getDimensionPixelSize(org.fossify.commons.R.dimen.normal_icon_size)
            dot.layoutParams = android.widget.LinearLayout.LayoutParams(size, size).apply { marginEnd = size / 3 }
            dot.setBackgroundResource(org.fossify.commons.R.drawable.plenty_round)
            dot.backgroundTintList = ColorStateList.valueOf(if (c == 0) 0xFF8892A3.toInt() else c)
            dot.contentDescription = activity.getString(R.string.td_colour_n, LIST_COLORS.indexOf(c) + 1)
            dot.setOnClickListener {
                color = c
                drawColors()
            }
            b.listColors.addView(dot)
        }
        drawColors()

        val builder = activity.getAlertDialogBuilder()
            .setPositiveButton(org.fossify.commons.R.string.ok, null)
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
        activity.setupDialogStuff(b.root, builder, if (list == null) R.string.td_new_list else R.string.td_edit_list) { dialog ->
            dialog.showKeyboard(b.listName)
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
                val name = b.listName.text.toString().trim()
                when {
                    name.isEmpty() -> activity.toast(R.string.td_name_needed)
                    name.startsWith("\u0000") -> activity.toast(R.string.td_name_needed)
                    name != list?.name && store.list(name) != null -> activity.toast(R.string.td_name_taken)
                    else -> {
                        val share = if (b.listShared.isChecked) "household" else "private"
                        val new = TodoList(name, color, share, haList, list?.order ?: 0)
                        if (list == null) store.addList(new) else store.updateList(list.name, new)
                        TodoSync.maybeSync(activity, force = true)
                        dialog.dismiss()
                        done(name)
                    }
                }
            }
        }
    }

    private fun drawHa() {
        val name = haList?.let { TodoSync.haLists(activity)[it] ?: it }
        b.listHa.text = activity.getString(R.string.td_ha_list) + ": " + (name ?: activity.getString(R.string.td_ha_none))
    }

    private fun drawColors() {
        for (i in 0 until b.listColors.childCount) {
            val v = b.listColors.getChildAt(i)
            val selected = LIST_COLORS[i] == color
            v.alpha = if (selected) 1f else 0.4f
            v.scaleX = if (selected) 1.15f else 1f
            v.scaleY = v.scaleX
            v.isSelected = selected
        }
    }
}

/** Change one to-do: title, due date and time, reminder, notes, which list, or delete it. */
class ItemDialog(val activity: BaseSimpleActivity, item: TodoItem) {
    private val store = TodoStore.get(activity)
    private val b = DialogItemBinding.inflate(LayoutInflater.from(activity))
    private var due = item.due
    private var dueDate = item.dueDate
    private var list = item.list

    init {
        b.itemTitle.setText(item.title)
        b.itemNotes.setText(item.notes.orEmpty())
        b.itemRemind.isChecked = item.remind
        b.itemDone.isChecked = item.done
        listOf(b.itemDue, b.itemClearDue, b.itemList).forEach { it.setTextColor(activity.getProperPrimaryColor()) }
        b.itemRemind.setTextColor(activity.getProperTextColor())
        b.itemDone.setTextColor(activity.getProperTextColor())
        draw(item)
        b.itemDue.setOnClickListener { pickDate(item) }
        b.itemClearDue.setOnClickListener {
            due = null
            dueDate = null
            draw(item)
        }
        b.itemList.setOnClickListener {
            val lists = store.lists()
            val items = ArrayList(lists.mapIndexed { i, l -> RadioItem(i, l.name, l.name) })
            RadioGroupDialog(activity, items, lists.indexOfFirst { it.name == list }, R.string.td_move) {
                list = it as String
                draw(item)
            }
        }

        val builder = activity.getAlertDialogBuilder()
            .setPositiveButton(org.fossify.commons.R.string.ok, null)
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .setNeutralButton(org.fossify.commons.R.string.delete, null)
        activity.setupDialogStuff(b.root, builder, R.string.td_edit) { dialog ->
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
                val title = b.itemTitle.text.toString().trim()
                if (title.isEmpty()) {
                    activity.toast(R.string.td_name_needed)
                    return@setOnClickListener
                }
                val target = store.list(list)
                store.update(
                    item.copy(
                        title = title,
                        notes = b.itemNotes.text.toString().trimEnd().ifEmpty { null },
                        due = due,
                        dueDate = dueDate,
                        remind = b.itemRemind.isChecked,
                        done = b.itemDone.isChecked,
                        list = list,
                        share = if (list != item.list) target?.share ?: item.share else item.share,
                        haList = if (list != item.list) target?.haList else item.haList,
                        ha = if (list != item.list) null else item.ha,
                    )
                )
                TodoReminders.schedule(activity)
                TodoSync.maybeSync(activity, force = true)
                dialog.dismiss()
            }
            dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener {
                ConfirmationDialog(activity, activity.getString(R.string.td_delete_confirm, item.title), 0, org.fossify.commons.R.string.delete, org.fossify.commons.R.string.cancel) {
                    store.delete(item.id)
                    TodoReminders.schedule(activity)
                    TodoSync.maybeSync(activity, force = true)
                    dialog.dismiss()
                }
            }
        }
    }

    private fun draw(item: TodoItem) {
        val preview = item.copy(due = due, dueDate = dueDate)
        b.itemDue.text = activity.getString(R.string.td_due) + ": " + (TodoText.due(activity, preview) ?: activity.getString(R.string.td_no_due))
        b.itemClearDue.beVisibleIf(due != null || dueDate != null)
        b.itemRemind.beVisibleIf(due != null && dueDate == null)
        b.itemList.text = activity.getString(R.string.td_list) + ": " + list
    }

    private fun pickDate(item: TodoItem) {
        val start = Calendar.getInstance().apply { timeInMillis = TodoText.dueAt(item.copy(due = due, dueDate = dueDate)) ?: System.currentTimeMillis() }
        DatePickerDialog(activity, { _, y, m, d ->
            val day = Calendar.getInstance().apply { set(y, m, d, 0, 0, 0); set(Calendar.MILLISECOND, 0) }
            // ask for a time; "All day" keeps it to the date
            AlertDialog.Builder(activity)
                .setMessage(R.string.td_add_time)
                .setPositiveButton(R.string.td_pick_time) { _, _ ->
                    val had = if (due != null && dueDate == null) Calendar.getInstance().apply { timeInMillis = due!! } else null
                    TimePickerDialog(activity, { _, h, min ->
                        day.set(Calendar.HOUR_OF_DAY, h)
                        day.set(Calendar.MINUTE, min)
                        due = day.timeInMillis
                        dueDate = null
                        draw(item)
                    }, had?.get(Calendar.HOUR_OF_DAY) ?: 9, had?.get(Calendar.MINUTE) ?: 0, DateFormat.is24HourFormat(activity)).show()
                }
                .setNegativeButton(R.string.td_all_day) { _, _ ->
                    due = day.timeInMillis
                    dueDate = TodoText.dayString(day.timeInMillis)
                    draw(item)
                }
                .show()
        }, start.get(Calendar.YEAR), start.get(Calendar.MONTH), start.get(Calendar.DAY_OF_MONTH)).show()
    }
}
