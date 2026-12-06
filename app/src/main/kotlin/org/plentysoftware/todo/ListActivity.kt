package org.plentysoftware.todo

import android.annotation.SuppressLint
import android.content.Intent
import android.graphics.Paint
import android.os.Bundle
import android.util.TypedValue
import android.view.LayoutInflater
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import androidx.core.view.ViewCompat
import androidx.recyclerview.widget.ItemTouchHelper
import androidx.recyclerview.widget.RecyclerView
import org.plentysoftware.share.SendOnce
import org.fossify.commons.extensions.applyColorFilter
import org.fossify.commons.extensions.beVisibleIf
import org.fossify.commons.extensions.getBottomNavigationBackgroundColor
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.toast
import org.fossify.commons.extensions.viewBinding
import org.fossify.commons.helpers.NavigationIcon
import org.plentysoftware.todo.databinding.ActivityListBinding
import org.plentysoftware.todo.databinding.ItemHeaderBinding
import org.plentysoftware.todo.databinding.ItemTodoBinding

/**
 * One list (or Today / Upcoming, which gather to-dos from every list). Type at the bottom and press enter
 * to add; tick to finish; tap a to-do to change its title, due date, reminder, notes or list; hold and drag
 * to reorder. Finished ones gather under "Done" at the bottom.
 */
class ListActivity : TodoBaseActivity() {
    private val binding by viewBinding(ActivityListBinding::inflate)
    private val store by lazy { TodoStore.get(this) }
    private lateinit var listName: String
    private val adapter = ItemsAdapter()
    private var showDone = true
    private val changed = { runOnUiThread { draw() } }

    private val isSmart get() = listName == TODAY || listName == UPCOMING

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        listName = intent.getStringExtra(LIST) ?: TodoStore.DEFAULT_LIST
        // a notification or shortcut for a list that has since been deleted (or renamed elsewhere): to the lists
        // instead of an empty page that would make a stray list
        if (!isSmart && store.list(listName) == null) {
            toast(R.string.td_list_gone)
            finish()
            return
        }
        setupEdgeToEdge(padBottomImeAndSystem = listOf(binding.listHolder))
        binding.listItems.adapter = adapter
        touchHelper.attachToRecyclerView(binding.listItems)
        binding.listAddText.setOnEditorActionListener { _, action, _ ->
            if (action == EditorInfo.IME_ACTION_DONE) {
                add()
                true
            } else false
        }
        binding.listAddButton.setOnClickListener { add() }
        binding.listAddBar.beVisibleIf(!isSmart)
        binding.listToolbar.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                R.id.list_edit -> ListDialog(this, store.list(listName)) { name ->
                    listName = name
                    draw()
                }
                R.id.list_send_once -> SendOnce(this, title(), TodoText.asText(this, title(), items()))
                R.id.list_share -> startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, TodoText.asText(this, title(), items())), title()))
                R.id.list_archive -> store.list(listName)?.let { l ->
                    store.setListFlags(listName, archived = !l.archived)
                    toast(getString(if (l.archived) R.string.td_unarchived_named else R.string.td_archived_named, listName))
                    TodoSync.changed(this)
                    if (!l.archived) finish()
                }
                R.id.list_clear_done -> store.clearDone(listName).also { TodoSync.changed(this); org.plentysoftware.bin.PlentyBin.tellIfPending(this) }
                R.id.list_delete -> org.plentysoftware.ui.PlentyDialogs.show(
                    this, getString(R.string.td_delete_list), getString(R.string.td_delete_list_confirm, listName),
                    getString(R.string.td_delete_list), {
                        store.deleteList(listName)
                        TodoSync.changed(this)
                        // the lists say where it went the first time (the recycle bin, for 30 days)
                        finish()
                    },
                    getString(org.fossify.commons.R.string.cancel),
                )
                else -> return@setOnMenuItemClickListener false
            }
            true
        }
        listOf(R.id.list_edit, R.id.list_archive, R.id.list_clear_done, R.id.list_delete).forEach { binding.listToolbar.menu.findItem(it)?.isVisible = !isSmart }
        store.onChange(changed)
    }

    override fun onDestroy() {
        super.onDestroy()
        store.removeListener(changed)
    }

    /** Opened from a notification: back goes to the app's lists, not out of the app. */
    override fun finish() {
        if (isTaskRoot) startActivity(Intent(this, MainActivity::class.java).putExtra(MainActivity.EXTRA_TAB, if (store.list(listName)?.isShopping == true) MainActivity.SHOPPING else MainActivity.LISTS))
        super.finish()
    }

    override fun onResume() {
        super.onResume()
        setupTopAppBar(binding.listAppbar, NavigationIcon.Arrow)
        binding.root.setBackgroundColor(getProperBackgroundColor())
        binding.listAddBar.setBackgroundColor(getBottomNavigationBackgroundColor())
        binding.listAddText.setTextColor(getProperTextColor())
        // a hint that reads at 4.5:1 on the bar (WCAG 2.2 AA)
        org.plentysoftware.ui.PlentyUi.readableHint(binding.listAddText, getBottomNavigationBackgroundColor())
        binding.listAddButton.applyColorFilter(getProperPrimaryColor())
        binding.listInfo.setTextColor(getProperTextColor())
        draw()
    }

    override fun onPause() {
        super.onPause()
        TodoSync.maybeSync(this, force = true)
    }

    private fun title() = when (listName) {
        TODAY -> getString(R.string.td_today)
        UPCOMING -> getString(R.string.td_upcoming)
        else -> listName
    }

    private fun items(): List<TodoItem> = when (listName) {
        TODAY -> store.items().filter { !it.done && TodoText.isTodayOrLate(it) }.sortedBy { TodoText.dueAt(it) }
        UPCOMING -> store.items().filter { !it.done && TodoText.dueAt(it) != null && !TodoText.isTodayOrLate(it) }.sortedBy { TodoText.dueAt(it) }
        else -> store.items(listName)
    }

    private fun add() {
        val text = binding.listAddText.text.toString().trim()
        // nothing typed: the full sheet (date, reminder, repeat, notes)
        if (text.isEmpty()) {
            TodoSheet(this, null, listName)
            return
        }
        // several lines pasted at once become several to-dos, in the order they were pasted
        val top = TodoPrefs(this).newAtTop
        val lines = text.lines().map { it.trim().removePrefix("- ").removePrefix("[ ] ").trim() }.filter { it.isNotEmpty() }
        (if (top) lines.reversed() else lines).forEach { store.addItem(listName, it, top) }
        binding.listAddText.setText("")
        TodoSync.changed(this)
    }

    private fun draw() {
        // deleted on another phone (or by Home Assistant) while open: close rather than show an empty page
        // (checked a moment later: renaming it here changes the store before this screen hears the new name)
        if (!isSmart && store.list(listName) == null) {
            binding.root.post {
                if (!isFinishing && store.list(listName) == null) {
                    toast(R.string.td_list_gone)
                    finish()
                }
            }
            return
        }
        binding.listToolbar.title = title()
        val list = store.list(listName)
        val info = when {
            isSmart -> getString(if (listName == TODAY) R.string.td_today_detail else R.string.td_upcoming_detail)
            list?.haList != null -> getString(R.string.td_ha_list_info)
            list != null && !TodoSync.canChange(this, list) -> getString(R.string.td_view_only_info)
            list?.isHousehold == true -> getString(R.string.td_household_info)
            list?.isShared == true -> getString(R.string.td_shared_info, org.plentysoftware.share.Sharing.label(this, list.share))
            list?.local == true -> getString(R.string.td_on_phone_only)
            else -> null
        }
        binding.listAddBar.beVisibleIf(!isSmart && TodoSync.canChange(this, list))
        // only the list's owners change it (for the household's: admins, or everyone if it's "can change")
        // anyone who can edit it can rename or recolour it; only its owner (the household's: admins) deletes it
        val manage = !isSmart && TodoSync.canChange(this, list)
        binding.listToolbar.menu.findItem(R.id.list_edit)?.isVisible = manage
        binding.listToolbar.menu.findItem(R.id.list_delete)?.isVisible = !isSmart && TodoSync.canShare(this, list)
        binding.listToolbar.menu.findItem(R.id.list_clear_done)?.isVisible = !isSmart && TodoSync.canChange(this, list)
        // Archived is yours to choose for any list you can see (others' lists keep it on this phone)
        binding.listToolbar.menu.findItem(R.id.list_archive)?.let {
            it.isVisible = !isSmart && list != null
            it.title = getString(if (list?.archived == true) R.string.td_unarchive else R.string.td_archive)
        }
        binding.listInfo.text = info
        binding.listInfo.beVisibleIf(info != null)
        val all = items()
        // ticked ones drop to a Done fold at the bottom, or stay where they are (Settings > Lists)
        val fold = TodoPrefs(this).tickedToBottom
        val open = if (fold) all.filter { !it.done } else all.sortedBy { it.order }
        val done = if (fold) all.filter { it.done } else emptyList()
        val rows = ArrayList<Row>()
        open.forEach { rows.add(Row.Item(it)) }
        // nothing left to do: a quiet line, not a heading (all ticked off says so, rather than "nothing here yet")
        if (open.none { !it.done }) rows.add(Row.Header(getString(when {
            isSmart -> R.string.td_nothing_due
            all.isNotEmpty() -> R.string.td_all_done
            else -> R.string.td_add_first
        }), quiet = true))
        if (done.isNotEmpty()) {
            rows.add(Row.Header(getString(if (showDone) R.string.td_done_count_hide else R.string.td_done_count_show, done.size), toggles = true))
            if (showDone) done.forEach { rows.add(Row.Item(it)) }
        }
        adapter.submit(rows)
    }

    private sealed class Row {
        data class Item(val item: TodoItem) : Row()
        data class Header(val text: String, val toggles: Boolean = false, val quiet: Boolean = false) : Row()
    }

    private val touchHelper = ItemTouchHelper(object : ItemTouchHelper.SimpleCallback(ItemTouchHelper.UP or ItemTouchHelper.DOWN, 0) {
        override fun getMovementFlags(recyclerView: RecyclerView, viewHolder: RecyclerView.ViewHolder): Int {
            val row = adapter.rows.getOrNull(viewHolder.bindingAdapterPosition)
            return if (!isSmart && row is Row.Item && !row.item.done) super.getMovementFlags(recyclerView, viewHolder) else 0
        }

        override fun onMove(recyclerView: RecyclerView, from: RecyclerView.ViewHolder, to: RecyclerView.ViewHolder): Boolean {
            val target = adapter.rows.getOrNull(to.bindingAdapterPosition)
            if (target !is Row.Item || target.item.done) return false
            adapter.move(from.bindingAdapterPosition, to.bindingAdapterPosition)
            return true
        }

        override fun onSwiped(viewHolder: RecyclerView.ViewHolder, direction: Int) {}

        override fun clearView(recyclerView: RecyclerView, viewHolder: RecyclerView.ViewHolder) {
            super.clearView(recyclerView, viewHolder)
            store.reorder(adapter.rows.filterIsInstance<Row.Item>().filter { !it.item.done }.map { it.item.id })
        }
    })

    private inner class ItemsAdapter : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
        var rows = mutableListOf<Row>()

        @SuppressLint("NotifyDataSetChanged")
        fun submit(list: List<Row>) {
            rows = list.toMutableList()
            notifyDataSetChanged()
        }

        fun move(from: Int, to: Int) {
            rows.add(to, rows.removeAt(from))
            notifyItemMoved(from, to)
        }

        override fun getItemCount() = rows.size
        override fun getItemViewType(position: Int) = if (rows[position] is Row.Item) 0 else 1

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): RecyclerView.ViewHolder {
            val inflater = LayoutInflater.from(parent.context)
            return if (viewType == 0) ItemHolder(ItemTodoBinding.inflate(inflater, parent, false)) else HeaderHolder(ItemHeaderBinding.inflate(inflater, parent, false))
        }

        override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
            when (val row = rows[position]) {
                is Row.Item -> (holder as ItemHolder).bind(row.item)
                is Row.Header -> (holder as HeaderHolder).bind(row)
            }
        }

        inner class HeaderHolder(val b: ItemHeaderBinding) : RecyclerView.ViewHolder(b.root) {
            private val headingSpacing = b.header.letterSpacing
            fun bind(row: Row.Header) {
                b.header.text = row.text
                b.header.setTextColor(getProperTextColor())
                b.header.isAllCaps = !row.quiet
                b.header.alpha = if (row.quiet) 0.7f else 1f
                // a quiet line is plain words: no heading spacing or bold
                b.header.letterSpacing = if (row.quiet) 0f else headingSpacing
                b.header.setTypeface(android.graphics.Typeface.create(b.header.typeface, if (row.quiet) android.graphics.Typeface.NORMAL else android.graphics.Typeface.BOLD), if (row.quiet) android.graphics.Typeface.NORMAL else android.graphics.Typeface.BOLD)
                b.header.isClickable = row.toggles
                b.header.setOnClickListener(if (row.toggles) { _ -> showDone = !showDone; draw() } else null)
            }
        }

        inner class ItemHolder(val b: ItemTodoBinding) : RecyclerView.ViewHolder(b.root) {
            fun bind(item: TodoItem) {
                TodoRows.bind(this@ListActivity, b, item, showList = isSmart, card = false) { TodoSheet(this@ListActivity, it, it.list) }
            }
        }
    }

    companion object {
        const val LIST = "list"
        const val TODAY = "\u0000today"
        const val UPCOMING = "\u0000upcoming"
    }
}
