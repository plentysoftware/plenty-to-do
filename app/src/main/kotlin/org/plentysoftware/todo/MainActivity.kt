package org.plentysoftware.todo

import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty

import android.animation.ObjectAnimator
import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Paint
import android.os.Bundle
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.recyclerview.widget.GridLayoutManager
import androidx.recyclerview.widget.ItemTouchHelper
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.todo.databinding.ActivityMainBinding
import org.plentysoftware.todo.databinding.ItemHeaderBinding
import org.plentysoftware.todo.databinding.ItemTodoBinding
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.toast
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.viewBinding
import org.fossify.commons.helpers.PERMISSION_POST_NOTIFICATIONS
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Plenty To Do's main screen, as designed: Today (overdue, today, coming up), Lists and Shopping as sticky
 * notes (or Planner cards), and Settings, along the bottom. The top bar holds the title (and today's date),
 * search, sort and view, and on Lists the All / Pinned / Shared / Archived chips.
 *
 * Hold a note to arrange: the notes jiggle, drag them where you want, tap to select several (then pin,
 * recolour or archive them together), and tap Done.
 */
class MainActivity : TodoBaseActivity() {
    private val binding by viewBinding(ActivityMainBinding::inflate)
    private val store by lazy { TodoStore.get(this) }
    private val prefs by lazy { TodoPrefs(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var bottom: PlentyBottomBar
    private var tab = TODAY
    private var chip = ALL
    private var query = ""
    private var arranging = false
    private val selected = LinkedHashSet<String>()
    private val noteAdapter = NoteAdapter()
    private val todayAdapter = TodayAdapter()
    private val changed = { runOnUiThread { draw() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        tab = (savedInstanceState?.getString("tab") ?: intent.getStringExtra(EXTRA_TAB) ?: prefs.savedTab ?: TODAY).takeIf { it in TABS } ?: TODAY
        top = PlentyTopBar(this)
        binding.mainTop.addView(top)
        top.enableSearch(getString(R.string.td_search)) {
            query = it
            draw()
        }
        bottom = PlentyBottomBar(this)
        binding.mainBottom.addView(bottom)
        bottom.onSelect = { id -> open(id) }
        bottom.onReselect = { binding.mainList.smoothScrollToPosition(0) }
        PlentyUi.placeFab(binding.mainNew, bottom)
        binding.mainNew.setOnClickListener { add() }
        touch.attachToRecyclerView(binding.mainList)
        store.onChange(changed)
        // first open: the shared welcome, privacy, backup and server screens, then pick a look
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
        if (!prefs.welcomed) {
            prefs.welcomed = true
            WelcomeDialog(this)
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", tab)
    }

    override fun onDestroy() {
        super.onDestroy()
        store.removeListener(changed)
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        binding.root.setBackgroundColor(getProperBackgroundColor())
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        binding.mainNew.backgroundTintList = ColorStateList.valueOf(org.plentysoftware.theme.PlentyTheme.buttonColor(this))
        binding.mainNew.imageTintList = ColorStateList.valueOf(org.plentysoftware.theme.PlentyTheme.onColor(org.plentysoftware.theme.PlentyTheme.buttonColor(this)))
        setTabs()
        draw()
        TodoReminders.schedule(this)
        TodoSync.maybeSync(this) { runOnUiThread { draw() } }
        TodoBackup.maybeDaily(this)
        org.plentysoftware.connect.ConnectSync.schedule(this)
        TodoNotify.appOpen(this)
        if (store.unsaved) toast(R.string.td_phone_full)
        // after the first delete: where it went, for how long, and Empty bin (once)
        org.plentysoftware.bin.PlentyBin.tellIfPending(this)
    }

    override fun onPause() {
        super.onPause()
        prefs.savedTab = tab
    }

    override fun onBackPressedCompat(): Boolean = when {
        arranging -> {
            stopArranging()
            true
        }
        top.isSearching -> {
            top.clearSearch()
            true
        }
        chip != ALL -> {
            chip = ALL
            draw()
            true
        }
        else -> false
    }

    private fun showShopping() = prefs.shoppingTab || store.lists().any { it.isShopping }

    private fun setTabs() {
        val tabs = listOfNotNull(
            PlentyBottomBar.Tab(TODAY, R.drawable.td_ic_today, getString(R.string.td_today)),
            PlentyBottomBar.Tab(LISTS, R.drawable.td_ic_lists, getString(R.string.td_lists)),
            if (showShopping()) PlentyBottomBar.Tab(SHOPPING, R.drawable.td_ic_cart, getString(R.string.td_shopping)) else null,
        )
        if (tab == SHOPPING && !showShopping()) tab = LISTS
        bottom.setTabs(tabs, tab)
        bottom.colour()
    }

    private fun open(id: String) {
        if (arranging) stopArranging()
        tab = id
        chip = ALL
        if (top.isSearching) top.clearSearch()
        draw()
        binding.mainList.scrollToPosition(0)
    }

    // ------------------------------------------------------------------ drawing

    private fun draw() {
        if (isDestroyed) return
        if (tab == SHOPPING && !showShopping()) tab = LISTS
        top.clearActions()
        // the settings cog sits at the top right, the same in every Plenty app (added after the page's own buttons)
        val cog = { top.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.td_settings)) { startActivity(Intent(this, TodoSettingsActivity::class.java)) } }
        when (tab) {
            TODAY -> {
                top.setTitle(getString(R.string.td_today))
                top.setSubtitle(SimpleDateFormat("EEEE d MMMM", Locale.getDefault()).format(Date()))
                top.slot.removeAllViews()
                top.searchField?.hint = getString(R.string.td_search)
                binding.mainList.layoutManager = LinearLayoutManager(this)
                binding.mainList.adapter = todayAdapter
                todayAdapter.submit(todayRows())
                binding.mainNew.contentDescription = getString(R.string.td_new_todo)
                binding.mainEmpty.visibility = View.GONE
                cog()
            }
            else -> {
                val shopping = tab == SHOPPING
                top.setTitle(if (arranging) getString(R.string.td_arranging, selected.size) else getString(if (shopping) R.string.td_shopping else R.string.td_lists))
                top.setSubtitle(if (arranging) getString(R.string.td_arranging_hint) else null)
                top.searchField?.hint = getString(if (shopping) R.string.td_search_shopping else R.string.td_search_lists)
                if (arranging) {
                    arrangeActions()
                    top.slot.removeAllViews()
                } else {
                    top.addAction(org.fossify.commons.R.drawable.ic_sort_vector, getString(R.string.td_sort)) { sortMenu(it) }
                    top.addAction(if (prefs.gridView) R.drawable.td_ic_rows else R.drawable.td_ic_grid, getString(if (prefs.gridView) R.string.td_view_list else R.string.td_view_grid)) {
                        prefs.gridView = !prefs.gridView
                        draw()
                    }
                    val chips = listOf(ALL to getString(R.string.td_chip_all), PINNED to getString(R.string.td_chip_pinned)) +
                        (if (shopping) emptyList() else listOf(SHARED to getString(R.string.td_chip_shared))) +
                        listOf(ARCHIVED to getString(R.string.td_chip_archived))
                    top.setChips(chips, chip) {
                        chip = it
                        draw()
                    }
                    cog()
                }
                val grid = prefs.gridView
                val lm = binding.mainList.layoutManager
                if (grid && (lm !is GridLayoutManager)) binding.mainList.layoutManager = GridLayoutManager(this, 2)
                if (!grid && (lm == null || lm is GridLayoutManager)) binding.mainList.layoutManager = LinearLayoutManager(this)
                if (binding.mainList.adapter != noteAdapter) binding.mainList.adapter = noteAdapter
                val shown = notes(shopping)
                noteAdapter.submit(shown)
                // an empty Pinned, Shared or Archived (or a search with nothing found) says what it's for
                val empty = when {
                    shown.isNotEmpty() || arranging -> null
                    query.isNotBlank() -> R.string.td_empty_search
                    chip == ARCHIVED -> R.string.td_empty_archived
                    chip == PINNED -> R.string.td_empty_pinned
                    chip == SHARED -> R.string.td_empty_shared
                    else -> null
                }
                binding.mainEmpty.visibility = if (empty == null) View.GONE else View.VISIBLE
                if (empty != null) {
                    binding.mainEmpty.text = getString(empty)
                    binding.mainEmpty.setTextColor(getProperTextColor())
                    binding.mainEmpty.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSize())
                    binding.mainEmpty.alpha = 0.75f
                }
                binding.mainNew.contentDescription = getString(if (shopping) R.string.td_new_shopping_list else R.string.td_new_list)
            }
        }
        binding.mainNew.visibility = if (arranging) View.GONE else View.VISIBLE
        top.colour()
    }

    private fun matches(item: TodoItem) = query.isBlank() || item.title.contains(query, true) || item.notes.orEmpty().contains(query, true)

    private fun todayRows(): List<Row> {
        val all = store.items().filter { store.list(it.list)?.archived != true && matches(it) }
        val today = TodoText.startOfDay(System.currentTimeMillis())
        val endToday = TodoText.endOfToday()
        val week = today + 8 * 86_400_000L
        val overdue = all.filter { !it.done && TodoText.isLate(it) && (TodoText.dueAt(it) ?: 0) < today }.sortedBy { TodoText.dueAt(it) }
        val dueToday = all.filter { (TodoText.dueAt(it) ?: -1) in today..endToday && (!it.done || it.updated >= today) && it !in overdue }
            .sortedWith(compareBy<TodoItem> { it.done }.thenBy { TodoText.dueAt(it) })
        val coming = all.filter { !it.done && (TodoText.dueAt(it) ?: -1) in (endToday + 1) until week }.sortedBy { TodoText.dueAt(it) }
        val rows = ArrayList<Row>()
        if (overdue.isNotEmpty()) {
            rows.add(Row.Label(getString(R.string.td_overdue)))
            overdue.forEach { rows.add(Row.Todo(it)) }
        }
        rows.add(Row.Label(getString(R.string.td_today)))
        if (dueToday.isEmpty()) rows.add(Row.Empty(getString(if (query.isBlank()) R.string.td_nothing_today else R.string.td_nothing_found)))
        dueToday.forEach { rows.add(Row.Todo(it)) }
        if (coming.isNotEmpty()) {
            rows.add(Row.Label(getString(R.string.td_coming_up)))
            coming.forEach { rows.add(Row.Todo(it)) }
        }
        return rows
    }

    private fun notes(shopping: Boolean): List<TodoList> {
        val q = query.trim()
        var lists = store.lists().filter { it.isShopping == shopping }
        lists = when (chip) {
            PINNED -> lists.filter { it.pinned && !it.archived }
            SHARED -> lists.filter { (it.isShared || it.haList != null) && !it.archived }
            ARCHIVED -> lists.filter { it.archived }
            else -> lists.filter { !it.archived }
        }
        if (q.isNotEmpty()) lists = lists.filter { l -> l.name.contains(q, true) || store.items(l.name).any { matches(it) } }
        val sorted = when (prefs.listSort) {
            "az" -> lists.sortedBy { it.name.lowercase() }
            "za" -> lists.sortedByDescending { it.name.lowercase() }
            "due" -> lists.sortedBy { l -> store.items(l.name).filter { !it.done }.mapNotNull { TodoText.dueAt(it) }.minOrNull() ?: Long.MAX_VALUE }
            else -> lists
        }
        return sorted.sortedByDescending { it.pinned }
    }

    private fun add() {
        when (tab) {
            TODAY -> {
                // the first list you can add to (not a list someone shared with you to look at only)
                val first = store.lists().firstOrNull { !it.archived && !it.isShopping && TodoSync.canChange(this, it) }?.name
                    ?: store.lists().firstOrNull { !it.archived && TodoSync.canChange(this, it) }?.name ?: TodoStore.DEFAULT_LIST
                TodoSheet(this, null, first, defaultDue = System.currentTimeMillis())
            }
            SHOPPING -> ListDialog(this, null, shopping = true) { openList(it) }
            else -> ListDialog(this, null) { openList(it) }
        }
    }

    private fun openList(name: String) = startActivity(Intent(this, ListActivity::class.java).putExtra(ListActivity.LIST, name))

    /** Sort: the shared menu card, a tick on the order it's in now. */
    private fun sortMenu(anchor: View) {
        val now = prefs.listSort
        fun pick(to: String) = { prefs.listSort = to; draw() }
        org.plentysoftware.ui.PlentyMenu.show(anchor, listOf(
            org.plentysoftware.ui.PlentyListItem(getString(R.string.td_sort_custom), picked = now == "custom", onPick = pick("custom")),
            // tapping A–Z again flips it to Z–A
            org.plentysoftware.ui.PlentyListItem(getString(if (now == "az") R.string.td_sort_za else R.string.td_sort_az), picked = now == "az" || now == "za", onPick = pick(if (now == "az") "za" else "az")),
            org.plentysoftware.ui.PlentyListItem(getString(R.string.td_sort_due), picked = now == "due", onPick = pick("due")),
        ))
    }

    // ------------------------------------------------------------------ arranging (hold a note)

    private fun startArranging(first: TodoList) {
        if (prefs.listSort != "custom") {
            org.plentysoftware.ui.PlentyAlertBuilder(this)
                .setMessage(R.string.td_switch_to_custom)
                .setPositiveButton(R.string.td_switch_yes) { _, _ ->
                    prefs.listSort = "custom"
                    startArranging(first)
                }
                .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                .showPlenty(this)
            return
        }
        arranging = true
        selected.clear()
        selected.add(first.name)
        draw()
        announce(getString(R.string.td_arranging_hint))
    }

    private fun stopArranging() {
        arranging = false
        selected.clear()
        draw()
    }

    private fun announce(text: String) = binding.mainList.announceForAccessibility(text)

    private fun arrangeActions() {
        val names = selected.toList()
        val lists = names.mapNotNull { store.list(it) }
        val allPinned = lists.isNotEmpty() && lists.all { it.pinned }
        val allArchived = lists.isNotEmpty() && lists.all { it.archived }
        if (names.isNotEmpty()) {
            top.addAction(if (allPinned) R.drawable.td_ic_pin else R.drawable.td_ic_pin_outline, getString(if (allPinned) R.string.td_unpin else R.string.td_pin)) {
                names.forEach { store.setListFlags(it, pinned = !allPinned) }
            }
            top.addAction(R.drawable.td_ic_palette, getString(R.string.td_colour)) {
                // the shared picker, each colour with its name (a tick when every picked list has it)
                val now = lists.map { it.color }.distinct().singleOrNull()
                org.plentysoftware.ui.PlentyDialogs.choose(
                    this, getString(R.string.td_colour), null,
                    LIST_COLORS.mapIndexed { i, c ->
                        org.plentysoftware.ui.PlentyChoice(if (i == 0) getString(R.string.td_colour_auto) else getString(R.string.td_colour_n, i)) {
                            names.forEach { n -> store.setListFlags(n, color = c) }
                        }
                    },
                    picked = if (now == null) -1 else LIST_COLORS.indexOf(now),
                )
            }
            top.addAction(R.drawable.td_ic_archive, getString(if (allArchived) R.string.td_unarchive else R.string.td_archive)) {
                names.forEach { store.setListFlags(it, archived = !allArchived) }
                announce(getString(if (allArchived) R.string.td_unarchived else R.string.td_archived, names.size))
                stopArranging()
            }
        }
        top.addAction(R.drawable.td_ic_done, getString(R.string.td_done_arranging)) { stopArranging() }
    }

    private fun move(from: Int, to: Int) {
        noteAdapter.move(from, to)
    }

    private val touch = ItemTouchHelper(object : ItemTouchHelper.Callback() {
        override fun getMovementFlags(recyclerView: RecyclerView, viewHolder: RecyclerView.ViewHolder): Int {
            if (!arranging || tab == TODAY) return 0
            val dirs = ItemTouchHelper.UP or ItemTouchHelper.DOWN or ItemTouchHelper.LEFT or ItemTouchHelper.RIGHT
            return makeMovementFlags(dirs, 0)
        }

        override fun isLongPressDragEnabled() = arranging

        override fun onMove(recyclerView: RecyclerView, from: RecyclerView.ViewHolder, to: RecyclerView.ViewHolder): Boolean {
            move(from.bindingAdapterPosition, to.bindingAdapterPosition)
            return true
        }

        override fun onSwiped(viewHolder: RecyclerView.ViewHolder, direction: Int) {}

        override fun clearView(recyclerView: RecyclerView, viewHolder: RecyclerView.ViewHolder) {
            super.clearView(recyclerView, viewHolder)
            // the whole order (all kinds of list), with the moved ones where they now are
            val shown = noteAdapter.lists.map { it.name }
            store.reorderLists(shown + store.lists().map { it.name }.filter { it !in shown })
        }
    })

    // ------------------------------------------------------------------ notes

    private inner class NoteAdapter : RecyclerView.Adapter<NoteAdapter.Holder>() {
        var lists = mutableListOf<TodoList>()

        @SuppressLint("NotifyDataSetChanged")
        fun submit(list: List<TodoList>) {
            lists = list.toMutableList()
            notifyDataSetChanged()
        }

        fun move(from: Int, to: Int) {
            if (from < 0 || to < 0 || from >= lists.size || to >= lists.size) return
            lists.add(to, lists.removeAt(from))
            notifyItemMoved(from, to)
        }

        // the "New list" note only on All (on Pinned, Shared, Archived or a search it sat on top of the empty words)
        override fun getItemCount() = lists.size + if (arranging || chip != ALL || query.isNotBlank()) 0 else 1
        override fun getItemViewType(position: Int) = if (position < lists.size) 0 else 1
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int) = Holder(NoteView(parent.context, viewType == 1))
        override fun onBindViewHolder(holder: Holder, position: Int) {
            val v = holder.itemView as NoteView
            if (position >= lists.size) v.bindNew(tab == SHOPPING) { add() } else v.bind(lists[position])
        }

        inner class Holder(view: View) : RecyclerView.ViewHolder(view)
    }

    /** One list as a sticky note (or a Planner card): name, how many left, a few to-dos, its badges and pin. */
    @SuppressLint("ViewConstructor")
    private inner class NoteView(context: android.content.Context, val isNew: Boolean) : FrameLayout(context) {
        private val body = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        private val title = PlentyUi.text(context, "", 1.05f, bold = true).apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.END }
        private val count = PlentyUi.text(context, "", 0.8f).apply { alpha = 0.8f }
        private val badges = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        private val lines = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        private val progress = ProgressBar(context, null, android.R.attr.progressBarStyleHorizontal).apply { max = 100; importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO }
        private val pin = ImageView(context).apply { setPadding(PlentyUi.dp(context, 12), PlentyUi.dp(context, 12), PlentyUi.dp(context, 12), PlentyUi.dp(context, 12)) }
        private val tick = ImageView(context).apply { setImageResource(R.drawable.td_ic_done); visibility = GONE; importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO }
        private var wobble: ValueAnimator? = null

        init {
            val m = PlentyUi.dp(context, 6)
            layoutParams = RecyclerView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(m, m, m, m) }
            minimumHeight = PlentyUi.dp(context, if (isNew) 72 else 132)
            body.setPadding(PlentyUi.dp(context, 14), PlentyUi.dp(context, 12), PlentyUi.dp(context, 14), PlentyUi.dp(context, 12))
            val head = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
            head.addView(title, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = PlentyUi.dp(context, 36) })
            body.addView(head)
            val sub = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
            // on a narrow note the count gives way (…) and the badge stays whole, never broken over two lines
            count.maxLines = 1
            count.ellipsize = android.text.TextUtils.TruncateAt.END
            sub.addView(count, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            sub.addView(badges)
            body.addView(sub)
            body.addView(progress, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, PlentyUi.dp(context, 6)).apply { topMargin = PlentyUi.dp(context, 8) })
            body.addView(lines)
            addView(body, LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            addView(pin, LayoutParams(PlentyUi.dp(context, 48), PlentyUi.dp(context, 48), Gravity.TOP or Gravity.END))
            addView(tick, LayoutParams(PlentyUi.dp(context, 28), PlentyUi.dp(context, 28), Gravity.BOTTOM or Gravity.END).apply { setMargins(0, 0, PlentyUi.dp(context, 10), PlentyUi.dp(context, 10)) })
            isClickable = true
            isFocusable = true
        }

        fun bindNew(shopping: Boolean, onTap: () -> Unit) {
            val text = context.getProperTextColor()
            title.text = "+  " + context.getString(if (shopping) R.string.td_new_shopping_list else R.string.td_new_list)
            title.setTextColor(text)
            title.gravity = Gravity.CENTER
            count.visibility = GONE
            badges.removeAllViews()
            lines.removeAllViews()
            progress.visibility = GONE
            pin.visibility = GONE
            body.gravity = Gravity.CENTER
            // dashed only for adding, like Restock
            background = android.graphics.drawable.GradientDrawable().apply {
                cornerRadius = PlentyTheme.corner(context, 18)
                setStroke(PlentyUi.dp(context, 2), PlentyTheme.mix(text, context.getProperBackgroundColor(), 0.5f), PlentyUi.dp(context, 8).toFloat(), PlentyUi.dp(context, 6).toFloat())
            }
            contentDescription = title.text.toString().removePrefix("+  ")
            setOnClickListener { onTap() }
            setOnLongClickListener(null)
        }

        fun bind(list: TodoList) {
            val planner = prefs.look == TodoPrefs.PLANNER
            val items = store.items(list.name)
            val open = items.filter { !it.done }
            val noteColour = TodoPrefs.noteColour(list)
            val colour = if (planner) PlentyUi.cardColor(context) else noteColour
            val ink = if (planner) context.getProperTextColor() else PlentyTheme.onColor(noteColour)
            val isSelected = arranging && list.name in selected
            background = PlentyUi.rounded(context, colour, if (planner) 20 else 6, stroke = when {
                isSelected -> context.getProperPrimaryColor()
                planner || PlentyTheme.highContrast(context) -> PlentyTheme.mix(ink, colour, 0.75f)
                else -> 0
            })
            if (isSelected) (background as android.graphics.drawable.GradientDrawable).setStroke(PlentyUi.dp(context, 3), context.getProperPrimaryColor())
            elevation = if (planner || PlentyTheme.isSimple(context)) 0f else PlentyUi.dp(context, 2).toFloat()
            body.gravity = Gravity.NO_GRAVITY
            title.gravity = Gravity.START
            title.text = list.name
            title.setTextColor(ink)
            count.visibility = VISIBLE
            // a list with nothing on it yet isn't "All done": nothing was ever done on it
            count.text = when {
                items.isEmpty() -> context.getString(R.string.td_list_empty)
                open.isEmpty() -> context.getString(R.string.td_all_done)
                else -> context.resources.getQuantityString(R.plurals.td_to_do_count, open.size, open.size)
            }
            count.setTextColor(ink)
            badges.removeAllViews()
            fun badge(words: String, fill: Int = ink) = badges.addView(PlentyUi.text(context, words, 0.65f, color = PlentyTheme.onColor(fill), bold = true).apply {
                maxLines = 1
                background = PlentyUi.rounded(context, fill, 8)
                setPadding(PlentyUi.dp(context, 6), PlentyUi.dp(context, 1), PlentyUi.dp(context, 6), PlentyUi.dp(context, 1))
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = PlentyUi.dp(context, 6) })
            // Home Assistant lists wear the Home Assistant colour (Settings > Make it yours)
            if (list.haList != null) badge(context.getString(R.string.td_ha_short), PlentyTheme.haColour(context)) else if (list.isHousehold) badge(context.getString(R.string.td_household)) else if (list.isShared) badge(context.getString(R.string.td_shared))
            progress.visibility = if (planner && items.isNotEmpty()) VISIBLE else GONE
            progress.progress = if (items.isEmpty()) 0 else (100 * (items.size - open.size) / items.size)
            progress.progressTintList = ColorStateList.valueOf(context.getProperPrimaryColor())
            lines.removeAllViews()
            val showing = if (prefs.gridView) 3 else 2
            open.take(showing).forEach { item ->
                lines.addView(PlentyUi.text(context, "•  " + item.title, 0.85f, color = ink).apply {
                    maxLines = 1
                    ellipsize = android.text.TextUtils.TruncateAt.END
                    setPadding(0, PlentyUi.dp(context, 4), 0, 0)
                    importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
                })
            }
            if (open.size > showing) lines.addView(PlentyUi.text(context, context.getString(R.string.td_and_more, open.size - showing), 0.75f, color = ink).apply { alpha = 0.7f; setPadding(0, PlentyUi.dp(context, 4), 0, 0) })
            pin.visibility = VISIBLE
            pin.setImageResource(if (list.pinned) R.drawable.td_ic_pin else R.drawable.td_ic_pin_outline)
            pin.imageTintList = ColorStateList.valueOf(ink)
            pin.alpha = if (list.pinned) 1f else 0.45f
            pin.contentDescription = context.getString(if (list.pinned) R.string.td_unpin_named else R.string.td_pin_named, list.name)
            pin.setOnClickListener { store.setListFlags(list.name, pinned = !list.pinned) }
            tick.visibility = if (isSelected) VISIBLE else GONE
            tick.imageTintList = ColorStateList.valueOf(context.getProperPrimaryColor())
            contentDescription = listOfNotNull(
                list.name,
                if (list.pinned) context.getString(R.string.td_pinned) else null,
                if (list.haList != null) context.getString(R.string.td_ha_badge) else if (list.isHousehold) context.getString(R.string.td_household) else if (list.isShared) context.getString(R.string.td_shared) else null,
                count.text,
                if (isSelected) context.getString(R.string.td_selected) else null,
            ).joinToString(", ")
            setOnClickListener {
                if (arranging) {
                    if (!selected.add(list.name)) selected.remove(list.name)
                    draw()
                } else {
                    openList(list.name)
                }
            }
            setOnLongClickListener {
                if (!arranging) startArranging(list)
                true
            }
            // the gentle jiggle while arranging (not with Less motion)
            wobble?.cancel()
            rotation = 0f
            if (arranging && !PlentyTheme.reduceMotion(context)) {
                wobble = ObjectAnimator.ofFloat(this, "rotation", -1.2f, 1.2f).apply {
                    duration = 140L + (list.name.hashCode() and 0x3F)
                    repeatMode = ValueAnimator.REVERSE
                    repeatCount = ValueAnimator.INFINITE
                    start()
                }
            }
            ViewCompat.replaceAccessibilityAction(this, androidx.core.view.accessibility.AccessibilityNodeInfoCompat.AccessibilityActionCompat.ACTION_LONG_CLICK, context.getString(R.string.td_arrange), null)
            // moving without dragging (WCAG 2.5.7): move earlier / later
            if (arranging) {
                ViewCompat.addAccessibilityAction(this, context.getString(R.string.td_move_earlier)) { _, _ ->
                    val i = noteAdapter.lists.indexOfFirst { it.name == list.name }
                    if (i > 0) {
                        noteAdapter.move(i, i - 1)
                        store.reorderLists(noteAdapter.lists.map { it.name })
                    }
                    true
                }
                ViewCompat.addAccessibilityAction(this, context.getString(R.string.td_move_later)) { _, _ ->
                    val i = noteAdapter.lists.indexOfFirst { it.name == list.name }
                    if (i in 0 until noteAdapter.lists.lastIndex) {
                        noteAdapter.move(i, i + 1)
                        store.reorderLists(noteAdapter.lists.map { it.name })
                    }
                    true
                }
            }
        }

        override fun onDetachedFromWindow() {
            super.onDetachedFromWindow()
            wobble?.cancel()
        }
    }

    // ------------------------------------------------------------------ Today

    sealed class Row {
        data class Label(val text: String) : Row()
        data class Todo(val item: TodoItem) : Row()
        data class Empty(val text: String) : Row()
    }

    private inner class TodayAdapter : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
        private var rows = listOf<Row>()

        @SuppressLint("NotifyDataSetChanged")
        fun submit(list: List<Row>) {
            rows = list
            notifyDataSetChanged()
        }

        override fun getItemCount() = rows.size
        override fun getItemViewType(position: Int) = if (rows[position] is Row.Todo) 0 else 1
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): RecyclerView.ViewHolder {
            val inflater = LayoutInflater.from(parent.context)
            return if (viewType == 0) object : RecyclerView.ViewHolder(ItemTodoBinding.inflate(inflater, parent, false).root) {}
            else object : RecyclerView.ViewHolder(ItemHeaderBinding.inflate(inflater, parent, false).root) {}
        }

        override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
            when (val row = rows[position]) {
                is Row.Todo -> TodoRows.bind(this@MainActivity, ItemTodoBinding.bind(holder.itemView), row.item, showList = true, card = true) { TodoSheet(this@MainActivity, it, it.list) }
                is Row.Label -> ItemHeaderBinding.bind(holder.itemView).header.apply {
                    // a heading again (this row may have been a quiet line before)
                    isAllCaps = true
                    alpha = 0.75f
                    letterSpacing = 0.06f
                    setTypeface(android.graphics.Typeface.create(typeface, android.graphics.Typeface.BOLD), android.graphics.Typeface.BOLD)
                    text = row.text
                    setTextColor(if (row.text == getString(R.string.td_overdue)) PlentyLate.color(this@MainActivity) else getProperTextColor())
                    isClickable = false
                }
                is Row.Empty -> ItemHeaderBinding.bind(holder.itemView).header.apply {
                    text = row.text
                    isAllCaps = false
                    setTextColor(getProperTextColor())
                    alpha = 0.7f
                    isClickable = false
                    letterSpacing = 0f
                    setTypeface(android.graphics.Typeface.create(typeface, android.graphics.Typeface.NORMAL), android.graphics.Typeface.NORMAL)
                }
            }
        }
    }

    companion object {
        const val EXTRA_TAB = "tab"
        const val TODAY = "today"
        const val LISTS = "lists"
        const val SHOPPING = "shopping"
        private val TABS = setOf(TODAY, LISTS, SHOPPING)
        private const val ALL = "all"
        private const val PINNED = "pinned"
        private const val SHARED = "shared"
        private const val ARCHIVED = "archived"
    }
}

/** Binds one to-do row (Today and inside a list): tick, title, when and which list, HA badge. */
object TodoRows {
    fun bind(activity: BaseSimpleActivity, b: ItemTodoBinding, item: TodoItem, showList: Boolean, card: Boolean, onTap: (TodoItem) -> Unit) {
        val store = TodoStore.get(activity)
        val text = activity.getProperTextColor()
        if (card) {
            b.root.background = PlentyUi.rounded(activity, PlentyUi.cardColor(activity), 14)
            (b.root.layoutParams as? RecyclerView.LayoutParams)?.setMargins(0, PlentyUi.dp(activity, 3), 0, PlentyUi.dp(activity, 3))
        }
        b.todoTitle.text = item.title
        b.todoTitle.setTextColor(text)
        b.todoTitle.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, activity.getTextSize())
        b.todoDetail.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, activity.getTextSize() * 0.8f)
        b.todoTitle.alpha = if (item.done) 0.55f else 1f
        b.todoTitle.paintFlags = if (item.done) b.todoTitle.paintFlags or Paint.STRIKE_THRU_TEXT_FLAG else b.todoTitle.paintFlags and Paint.STRIKE_THRU_TEXT_FLAG.inv()
        val due = TodoText.due(activity, item)
        val repeat = item.repeat?.let { activity.getString(TodoRepeat.label(it)) }
        val detail = listOfNotNull(if (showList) item.list else null, if (item.done && showList) activity.getString(R.string.td_done) else due, repeat, item.notes?.lineSequence()?.firstOrNull()?.ifEmpty { null }).joinToString(" · ")
        b.todoDetail.text = detail
        b.todoDetail.visibility = if (detail.isEmpty()) View.GONE else View.VISIBLE
        b.todoDetail.setTextColor(if (!item.done && TodoText.isLate(item)) PlentyLate.color(activity) else text)
        val ha = item.haList != null || store.list(item.list)?.haList != null
        b.todoBadge.visibility = if (ha) View.VISIBLE else View.GONE
        b.todoBadge.text = activity.getString(R.string.td_ha_short)
        b.todoBadge.background = PlentyUi.rounded(activity, PlentyTheme.haColour(activity), 8)
        b.todoBadge.setTextColor(PlentyTheme.onColor(PlentyTheme.haColour(activity)))
        b.todoCheck.setOnCheckedChangeListener(null)
        b.todoCheck.isChecked = item.done
        b.todoCheck.buttonTintList = ColorStateList.valueOf(activity.getProperPrimaryColor())
        b.todoCheck.contentDescription = activity.getString(if (item.done) R.string.td_mark_not_done else R.string.td_mark_done) + ": " + item.title
        val canChange = TodoSync.canChange(activity, store.list(item.list))
        b.todoCheck.isEnabled = canChange
        b.todoCheck.setOnCheckedChangeListener { _, checked ->
            store.update(item.copy(done = checked))
            TodoReminders.schedule(activity)
            TodoSync.changed(activity)
            if (checked && item.repeat != null) activity.toast(R.string.td_next_one_added)
        }
        b.todoRow.contentDescription = listOf(item.title, detail).filter { it.isNotEmpty() }.joinToString(", ")
        b.todoRow.setOnClickListener { if (canChange) onTap(item) else activity.toast(R.string.td_view_only) }
        ViewCompat.replaceAccessibilityAction(b.todoRow, androidx.core.view.accessibility.AccessibilityNodeInfoCompat.AccessibilityActionCompat.ACTION_CLICK, activity.getString(R.string.td_edit), null)
    }
}

/** Every Plenty To Do screen: Fossify's base screen with Plenty To Do's name and icon. */
abstract class TodoBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null

    override fun onResume() {
        super.onResume()
        TodoNotify.shown()
    }

    override fun onPause() {
        super.onPause()
        TodoNotify.hidden()
    }

    /** Reminders need notifications: asked the first time one is set, not when the app opens. */
    fun askForNotifications() {
        handlePermission(PERMISSION_POST_NOTIFICATIONS) { granted ->
            if (!granted) toast(R.string.td_needs_notifications)
        }
    }
}

/** The colour for late to-dos, readable on the page. */
object PlentyLate {
    fun color(context: android.content.Context) =
        PlentyTheme.readableAccent(0xFFD32F2F.toInt(), context.getProperBackgroundColor(), true)
}
