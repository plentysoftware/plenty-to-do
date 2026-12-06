package org.plentysoftware.todo

import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty

import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.content.res.ColorStateList
import android.graphics.Color
import android.text.InputType
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import com.google.android.material.bottomsheet.BottomSheetBehavior
import com.google.android.material.bottomsheet.BottomSheetDialog
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.todo.databinding.DialogListBinding
import org.plentysoftware.ui.PlentyUi
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.beVisibleIf
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setupDialogStuff
import org.fossify.commons.extensions.showKeyboard
import org.fossify.commons.extensions.toast
import java.util.Calendar

/** The longest a list's name can be. */
const val MAX_NAME = 200

/** Colours a list's note can have. 0 is "automatic" (a colour picked from the name). */
val LIST_COLORS = listOf(0) + TodoPrefs.NOTE_COLOURS

/**
 * Make a new list or change one: its name, colour, whether it's a shopping list, whether the household shares
 * it, and which Home Assistant list it's kept in step with (when Plenty Connect is linked to Home Assistant).
 */
class ListDialog(val activity: BaseSimpleActivity, val list: TodoList?, private val shopping: Boolean = false, val done: (String) -> Unit) {
    private val store = TodoStore.get(activity)
    private val b = DialogListBinding.inflate(LayoutInflater.from(activity))
    private var color = list?.color ?: 0
    private var haList = list?.haList
    // where it's kept and who sees it: new lists go on your account
    private var share = list?.share ?: "private"
    private var place = list?.place ?: org.plentysoftware.share.ShareSheet.Place.ACCOUNT

    init {
        val connected = org.plentysoftware.connect.Connect.client(activity).isJoined
        b.listName.setText(list?.name.orEmpty())
        b.listShopping.isChecked = list?.isShopping ?: shopping
        // only the owner says where it's kept and who it's shared with; others see who shared it
        val mine = TodoSync.canShare(activity, list)
        b.listShared.beVisibleIf(mine)
        drawShare()
        b.listShared.setOnClickListener {
            org.plentysoftware.share.ShareSheet.show(
                activity, activity.getString(org.fossify.commons.R.string.plenty_share_title), share, place,
                // a list already on your account stays there (this phone only is for new lists, or ones already here)
                allowDevice = list == null || list.local,
            ) { s, p ->
                share = s
                place = p
                drawShare()
            }
        }
        if (!mine && list != null) {
            b.listSharedInfo.text = activity.getString(R.string.td_shared_by, ownerName(list), org.plentysoftware.share.Sharing.label(activity, list.share))
        }
        val ha = TodoSync.haConnected(activity) && connected
        b.listHa.beVisibleIf(ha)
        drawHa()
        b.listHa.setOnClickListener {
            // the shared picker: one row each, a tick on the one it's linked to now
            val options = listOf<Pair<String?, String>>(null to activity.getString(R.string.td_ha_none)) + TodoSync.haLists(activity).entries.map { it.key to it.value }
            org.plentysoftware.ui.PlentyDialogs.choose(
                activity, activity.getString(R.string.td_ha_list), null,
                options.map { (entity, name) ->
                    org.plentysoftware.ui.PlentyChoice(name) {
                        haList = entity
                        drawHa()
                    }
                },
                picked = options.indexOfFirst { it.first == haList },
            )
        }
        b.listColors.removeAllViews()
        LIST_COLORS.forEachIndexed { index, c ->
            val dot = TextView(activity)
            val size = PlentyUi.dp(activity, 44)
            dot.layoutParams = LinearLayout.LayoutParams(size, size).apply { marginEnd = PlentyUi.dp(activity, 8) }
            dot.background = PlentyUi.rounded(activity, if (c == 0) PlentyUi.cardColor(activity) else c, 22, stroke = PlentyTheme.mix(activity.getProperTextColor(), activity.getProperBackgroundColor(), 0.6f))
            dot.gravity = Gravity.CENTER
            dot.text = if (c == 0) "A" else ""
            dot.setTextColor(activity.getProperTextColor())
            dot.contentDescription = if (c == 0) activity.getString(R.string.td_colour_auto) else activity.getString(R.string.td_colour_n, index)
            dot.setOnClickListener {
                color = c
                drawColors()
            }
            b.listColors.addView(dot)
        }
        drawColors()

        val builder = org.plentysoftware.ui.PlentyAlertBuilder(activity)
            .setPositiveButton(org.fossify.commons.R.string.ok, null)
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
        activity.setupDialogStuff(b.root, builder, if (list == null) (if (shopping) R.string.td_new_shopping_list else R.string.td_new_list) else R.string.td_edit_list) { dialog ->
            dialog.showKeyboard(b.listName)
            // after the dialog's colours are set: a hint that reads at 4.5:1 on the dialog
            PlentyUi.readableHint(b.listName)
            // the keyboard's Done is the same as OK
            b.listName.setOnEditorActionListener { _, action, _ ->
                if (action == android.view.inputmethod.EditorInfo.IME_ACTION_DONE) {
                    dialog.getButton(AlertDialog.BUTTON_POSITIVE).performClick()
                    true
                } else false
            }
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
                val name = b.listName.text.toString().trim()
                when {
                    name.isEmpty() || name.startsWith("\u0000") -> activity.toast(R.string.td_name_needed)
                    // "groceries" and "Groceries" would be the same list here
                    store.nameTaken(name, except = list?.name) -> activity.toast(R.string.td_name_taken)
                    name.length > MAX_NAME -> activity.toast(R.string.td_name_too_long)
                    else -> {
                        val kind = if (b.listShopping.isChecked) "shopping" else "todo"
                        val local = place == org.plentysoftware.share.ShareSheet.Place.DEVICE
                        val new = (list ?: TodoList(name)).copy(name = name, color = color, share = if (local) "private" else share, haList = haList, kind = kind, local = local,
                            // from this phone only to your account: it gets a record on the server next sync
                            serverId = if (local) null else list?.serverId)
                        if (list == null) store.addList(new) else store.updateList(list.name, new)
                        TodoSync.changed(activity)
                        dialog.dismiss()
                        done(name)
                    }
                }
            }
        }
    }

    private fun ownerName(l: TodoList) = if (l.isHousehold) activity.getString(R.string.td_household)
        else org.plentysoftware.connect.Connect.client(activity).people.toMap()[l.owner] ?: activity.getString(org.fossify.commons.R.string.plenty_share_someone)

    private fun drawShare() {
        val where = when (place) {
            org.plentysoftware.share.ShareSheet.Place.DEVICE -> activity.getString(org.fossify.commons.R.string.plenty_place_device)
            org.plentysoftware.share.ShareSheet.Place.FAMILY -> org.plentysoftware.share.Sharing.label(activity, share)
            else -> activity.getString(org.fossify.commons.R.string.plenty_place_account)
        }
        b.listShared.text = activity.getString(R.string.td_where_kept, where)
        b.listSharedInfo.text = activity.getString(when (place) {
            org.plentysoftware.share.ShareSheet.Place.DEVICE -> R.string.td_on_phone_only
            org.plentysoftware.share.ShareSheet.Place.FAMILY -> org.fossify.commons.R.string.plenty_place_family_info
            else -> org.fossify.commons.R.string.plenty_place_account_info
        })
    }

    private fun drawHa() {
        val name = haList?.let { TodoSync.haLists(activity)[it] ?: it }
        b.listHa.text = activity.getString(R.string.td_ha_list) + ": " + (name ?: activity.getString(R.string.td_ha_none))
    }

    private fun drawColors() {
        for (i in 0 until b.listColors.childCount) {
            val v = b.listColors.getChildAt(i)
            val selected = LIST_COLORS[i] == color
            v.alpha = if (selected) 1f else 0.55f
            v.scaleX = if (selected) 1.12f else 1f
            v.scaleY = v.scaleX
            (v as TextView).text = when {
                selected -> "✓"
                LIST_COLORS[i] == 0 -> "A"
                else -> ""
            }
            ViewCompat.setAccessibilityDelegate(v, object : androidx.core.view.AccessibilityDelegateCompat() {
                override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                    super.onInitializeAccessibilityNodeInfo(host, info)
                    info.className = "android.widget.RadioButton"
                    info.isCheckable = true
                    info.isChecked = selected
                }
            })
        }
    }
}

/**
 * New to-do, or changing one, as a sheet from the bottom (like Plenty To Do 0.3): the words, when (quick
 * picks or a date, and a time), Remind me, Repeat, which list, and notes. Asks before throwing away changes.
 */
class TodoSheet(
    private val activity: BaseSimpleActivity,
    private val item: TodoItem?,
    startList: String,
    private val defaultDue: Long? = null,
) {
    private val store = TodoStore.get(activity)
    private val prefs = TodoPrefs(activity)
    private val dialog = object : BottomSheetDialog(activity) {
        // tapping outside, swiping it down or Back: asks first when something typed would be lost
        override fun cancel() {
            if (unsaved()) {
                behavior.state = BottomSheetBehavior.STATE_EXPANDED
                closeAsking()
            } else {
                super.cancel()
            }
        }
    }
    private val ink = activity.getProperTextColor()
    private val accent = activity.getProperPrimaryColor()

    private var list = item?.list ?: startList
    private var day: Long? = item?.let { TodoText.dueAt(it)?.let(TodoText::startOfDay) } ?: defaultDue?.let(TodoText::startOfDay)
    private var minutes: Int? = item?.takeIf { it.due != null && it.dueDate == null }?.due?.let {
        Calendar.getInstance().apply { timeInMillis = it }.let { c -> c.get(Calendar.HOUR_OF_DAY) * 60 + c.get(Calendar.MINUTE) }
    }
    private var remind: Boolean = item?.remind ?: true
    private var remindBefore: Int = item?.remindBefore ?: 0
    private var repeat: String? = item?.repeat

    private val root = LinearLayout(activity).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(PlentyUi.dp(activity, 20), PlentyUi.dp(activity, 12), PlentyUi.dp(activity, 20), PlentyUi.dp(activity, 20))
    }
    private val title = EditText(activity)
    private val notes = EditText(activity)
    private val body = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }

    init {
        root.background = PlentyUi.rounded(activity, activity.getProperBackgroundColor(), 28, bottom = false)
        // the handle
        root.addView(View(activity).apply { background = PlentyUi.rounded(activity, PlentyTheme.mix(ink, activity.getProperBackgroundColor(), 0.7f), 3) }, LinearLayout.LayoutParams(PlentyUi.dp(activity, 40), PlentyUi.dp(activity, 5)).apply { gravity = Gravity.CENTER_HORIZONTAL; bottomMargin = PlentyUi.dp(activity, 12) })
        val head = LinearLayout(activity).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        head.addView(PlentyUi.text(activity, activity.getString(if (item == null) R.string.td_new_todo else R.string.td_edit), 1.2f, bold = true).apply { ViewCompat.setAccessibilityHeading(this, true) },
            LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        // Share with someone: once, by QR code over Wi-Fi, Bluetooth or another app (it comes in as a list there)
        if (item != null) head.addView(PlentyUi.iconButton(activity, org.fossify.commons.R.drawable.ic_share_vector, activity.getString(R.string.td_share_todo), ink) {
            val shown = title.text.toString().trim().ifEmpty { item.title }
            org.plentysoftware.share.SendOnce(activity, shown, TodoText.asText(activity, item.list, listOf(item.copy(title = shown))))
        })
        root.addView(head)
        title.apply {
            setText(item?.title.orEmpty())
            hint = activity.getString(if (store.list(list)?.isShopping == true) R.string.td_title_shopping else R.string.td_title)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_MULTI_LINE
            setTextColor(ink)
            PlentyUi.readableHint(this, activity.getProperBackgroundColor())
            textSize = 18f
            minHeight = PlentyUi.dp(activity, 56)
            contentDescription = hint
        }
        root.addView(title)
        val scroll = ScrollView(activity).apply { addView(body) }
        root.addView(scroll, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f))
        notes.apply {
            setText(item?.notes.orEmpty())
            hint = activity.getString(R.string.td_notes)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_MULTI_LINE
            setTextColor(ink)
            PlentyUi.readableHint(this, activity.getProperBackgroundColor())
            minHeight = PlentyUi.dp(activity, 72)
            gravity = Gravity.TOP
            contentDescription = hint
        }
        root.addView(buttons())
        draw()
        dialog.setContentView(root)
        (root.parent as? View)?.setBackgroundColor(Color.TRANSPARENT)
        dialog.behavior.state = BottomSheetBehavior.STATE_EXPANDED
        dialog.behavior.skipCollapsed = true
        dialog.setCanceledOnTouchOutside(true)
        if (item == null) {
            dialog.window?.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_VISIBLE or WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
            title.requestFocus()
        } else {
            dialog.window?.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
        }
        dialog.show()
    }

    private fun label(id: Int) = PlentyUi.text(activity, activity.getString(id).uppercase(), 0.72f, bold = true).apply {
        alpha = 0.75f
        letterSpacing = 0.06f
        setPadding(0, PlentyUi.dp(activity, 16), 0, PlentyUi.dp(activity, 6))
        contentDescription = activity.getString(id)
        ViewCompat.setAccessibilityHeading(this, true)
    }

    private fun chip(words: String, on: Boolean, onTap: () -> Unit) = PlentyUi.text(activity, words, 0.9f, color = if (on) PlentyTheme.onColor(accent) else ink, bold = on).apply {
        gravity = Gravity.CENTER
        minHeight = PlentyUi.dp(activity, if (PlentyTheme.bigTouch(activity)) 52 else 44)
        setPadding(PlentyUi.dp(activity, 16), 0, PlentyUi.dp(activity, 16), 0)
        background = PlentyUi.rounded(activity, if (on) accent else PlentyUi.cardColor(activity), 22, stroke = if (on) 0 else PlentyTheme.mix(ink, activity.getProperBackgroundColor(), 0.75f))
        contentDescription = words
        ViewCompat.setAccessibilityDelegate(this, object : androidx.core.view.AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = "android.widget.RadioButton"
                info.isCheckable = true
                info.isChecked = on
            }
        })
        setOnClickListener { onTap() }
    }

    private fun row(chips: List<View>): View {
        val scroll = HorizontalScrollView(activity).apply { isHorizontalScrollBarEnabled = false }
        val line = LinearLayout(activity).apply { orientation = LinearLayout.HORIZONTAL }
        chips.forEach { line.addView(it, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = PlentyUi.dp(activity, 8) }) }
        scroll.addView(line)
        return scroll
    }

    private fun draw() {
        body.removeAllViews()
        val today = TodoText.startOfDay(System.currentTimeMillis())
        val tomorrow = TodoText.startOfDay(today + 36 * 3600_000L)
        val weekend = Calendar.getInstance().apply {
            timeInMillis = today
            val wd = get(Calendar.DAY_OF_WEEK)
            if (wd != Calendar.SATURDAY && wd != Calendar.SUNDAY) add(Calendar.DAY_OF_MONTH, Calendar.SATURDAY - wd)
        }.timeInMillis
        val quick = listOf(null to R.string.td_no_date, today to R.string.td_today, tomorrow to R.string.td_tomorrow) +
            (if (weekend != today && weekend != tomorrow) listOf(weekend to R.string.td_this_weekend) else emptyList())
        body.addView(label(R.string.td_when))
        val picked = day != null && quick.none { it.first == day }
        body.addView(row(quick.map { (d, words) ->
            chip(activity.getString(words), day == d && !(d == null && picked)) {
                day = d
                if (d == null) {
                    minutes = null
                    repeat = null
                }
                draw()
            }
        } + chip(if (picked) TodoText.due(activity, TodoItem(list = "", title = "", due = day, dueDate = TodoText.dayString(day!!)))!! else activity.getString(R.string.td_pick_date), picked) { pickDate() }))
        if (day != null) {
            val time = minutes
            body.addView(row(listOf(
                chip(if (time == null) activity.getString(R.string.td_add_time) else TodoText.time(activity, atMinutes(day!!, time).time), time != null) { pickTime() },
            ) + if (time != null) listOf(chip(activity.getString(R.string.td_all_day), false) { minutes = null; draw() }) else emptyList()).apply { setPadding(0, PlentyUi.dp(activity, 8), 0, 0) })

            body.addView(label(R.string.td_remind))
            val dayAt = TodoText.time(activity, atMinutes(today, prefs.dayReminderAt).time)
            val options = if (time != null) {
                listOf(-1 to activity.getString(R.string.td_remind_off), 0 to activity.getString(R.string.td_remind_at), 10 to activity.getString(R.string.td_remind_10), 60 to activity.getString(R.string.td_remind_60))
            } else {
                listOf(-1 to activity.getString(R.string.td_remind_off), 0 to activity.getString(R.string.td_remind_day, dayAt))
            }
            body.addView(row(options.map { (m, words) ->
                chip(words, if (m == -1) !remind else remind && (time == null || remindBefore == m)) {
                    remind = m != -1
                    if (m >= 0) remindBefore = m
                    draw()
                }
            }))

            body.addView(label(R.string.td_repeat))
            body.addView(row((listOf<String?>(null) + TodoRepeat.KINDS).map { kind ->
                chip(activity.getString(TodoRepeat.label(kind)), repeat == kind) {
                    repeat = kind
                    draw()
                }
            }))
        }

        body.addView(label(R.string.td_list))
        val lists = store.lists().filter { (!it.archived && TodoSync.canChange(activity, it)) || it.name == list }
        body.addView(row(lists.map { l -> chip(l.name, l.name == list) { list = l.name; draw() } }))

        body.addView(label(R.string.td_notes))
        (notes.parent as? ViewGroup)?.removeView(notes)
        body.addView(notes)
    }

    private fun atMinutes(day: Long, minutes: Int) = java.util.Date(day + minutes * 60_000L)

    private fun pickDate() {
        val start = Calendar.getInstance().apply { timeInMillis = day ?: System.currentTimeMillis() }
        DatePickerDialog(activity, { _, y, m, d ->
            day = Calendar.getInstance().apply { set(y, m, d, 0, 0, 0); set(Calendar.MILLISECOND, 0) }.timeInMillis
            draw()
        }, start.get(Calendar.YEAR), start.get(Calendar.MONTH), start.get(Calendar.DAY_OF_MONTH)).apply {
            // weeks start on the day Settings > Format says
            datePicker.firstDayOfWeek = org.plentysoftware.theme.PlentyRegion.firstDayOfWeek(activity)
        }.show()
    }

    private fun pickTime() {
        val now = minutes ?: 9 * 60
        TimePickerDialog(activity, { _, h, m ->
            minutes = h * 60 + m
            draw()
        }, now / 60, now % 60, TodoText.use24Hour(activity)).show()
    }

    private fun buttons(): View {
        val line = LinearLayout(activity).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, PlentyUi.dp(activity, 12), 0, 0)
        }
        fun button(words: String, filled: Boolean, danger: Boolean = false, onTap: () -> Unit) = PlentyUi.text(activity, words, 0.95f, color = if (filled) PlentyTheme.onColor(PlentyTheme.buttonColor(activity)) else if (danger) PlentyTheme.readableAccent(0xFFD32F2F.toInt(), activity.getProperBackgroundColor(), true) else ink, bold = true).apply {
            gravity = Gravity.CENTER
            minHeight = PlentyUi.dp(activity, 52)
            setPadding(PlentyUi.dp(activity, 18), 0, PlentyUi.dp(activity, 18), 0)
            background = if (filled) PlentyUi.rounded(activity, PlentyTheme.buttonColor(activity), 26) else null
            setOnClickListener { onTap() }
        }
        if (item != null) {
            line.addView(button(activity.getString(org.fossify.commons.R.string.delete), false, danger = true) {
                org.plentysoftware.ui.PlentyDialogs.show(
                    activity, activity.getString(org.fossify.commons.R.string.delete), activity.getString(R.string.td_delete_confirm, item.title),
                    activity.getString(org.fossify.commons.R.string.delete), {
                        store.delete(item.id)
                        after()
                        dialog.dismiss()
                        org.plentysoftware.bin.PlentyBin.tellIfPending(activity)
                    },
                    activity.getString(org.fossify.commons.R.string.cancel),
                )
            })
        }
        line.addView(View(activity), LinearLayout.LayoutParams(0, 1, 1f))
        line.addView(button(activity.getString(org.fossify.commons.R.string.cancel), false) { closeAsking() })
        line.addView(button(if (item == null) activity.getString(R.string.td_add_to, list) else activity.getString(R.string.td_save), true) { save() })
        return line
    }

    private fun dueNow(): Pair<Long?, String?> {
        val d = day ?: return null to null
        return if (minutes == null) d to TodoText.dayString(d) else (d + minutes!! * 60_000L) to null
    }

    private fun changed(): Boolean {
        val (due, dueDate) = dueNow()
        return title.text.toString().trim() != (item?.title ?: "") || notes.text.toString().trim() != (item?.notes ?: "") ||
            list != (item?.list ?: list) || due != item?.due || dueDate != item?.dueDate || repeat != item?.repeat ||
            (item != null && (remind != item.remind || remindBefore != item.remindBefore))
    }

    /** Something typed or changed that closing would throw away. */
    private fun unsaved() = changed() && (item != null || title.text.toString().isNotBlank() || notes.text.toString().isNotBlank())

    private fun closeAsking() {
        if (unsaved()) {
            org.plentysoftware.ui.PlentyAlertBuilder(activity)
                .setMessage(R.string.td_discard)
                .setPositiveButton(R.string.td_discard_yes) { _, _ -> dialog.dismiss() }
                .setNegativeButton(R.string.td_keep_editing, null)
                .showPlenty(activity)
        } else {
            dialog.dismiss()
        }
    }

    private fun save() {
        val words = title.text.toString().trim()
        if (words.isEmpty()) {
            title.error = activity.getString(R.string.td_name_needed)
            title.requestFocus()
            return
        }
        val (due, dueDate) = dueNow()
        if (store.list(list) == null) store.addList(TodoList(list))
        val target = store.list(list)
        val base = item ?: store.addItem(list, words, top = prefs.newAtTop)
        store.update(
            base.copy(
                title = words,
                notes = notes.text.toString().trimEnd().ifEmpty { null },
                due = due,
                dueDate = dueDate,
                remind = remind,
                remindBefore = remindBefore,
                repeat = if (due == null) null else repeat,
                list = list,
                share = if (list != base.list) target?.share ?: base.share else base.share,
                haList = if (list != base.list) target?.haList else base.haList,
                ha = if (list != base.list) null else base.ha,
            )
        )
        if (item != null && list != item.list) activity.toast(activity.getString(R.string.td_moved_to, list))
        if (due != null && remind) (activity as? TodoBaseActivity)?.askForNotifications()
        after()
        dialog.dismiss()
    }

    private fun after() {
        TodoReminders.schedule(activity)
        TodoSync.changed(activity)
    }
}
