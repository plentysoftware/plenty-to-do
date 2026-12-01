package family.plenty.todo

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
import family.plenty.share.SendOnce
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.applyColorFilter
import org.fossify.commons.extensions.beVisibleIf
import org.fossify.commons.extensions.getBottomNavigationBackgroundColor
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.viewBinding
import org.fossify.commons.helpers.NavigationIcon
import family.plenty.todo.databinding.ActivityListBinding
import family.plenty.todo.databinding.ItemHeaderBinding
import family.plenty.todo.databinding.ItemTodoBinding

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
                R.id.list_clear_done -> store.clearDone(listName).also { TodoSync.maybeSync(this, force = true) }
                R.id.list_delete -> ConfirmationDialog(this, getString(R.string.td_delete_list_confirm, listName), 0, R.string.td_delete_list, org.fossify.commons.R.string.cancel) {
                    store.deleteList(listName)
                    TodoSync.maybeSync(this, force = true)
                    finish()
                }
                else -> return@setOnMenuItemClickListener false
            }
            true
        }
        listOf(R.id.list_edit, R.id.list_clear_done, R.id.list_delete).forEach { binding.listToolbar.menu.findItem(it)?.isVisible = !isSmart }
        store.onChange(changed)
    }

    override fun onDestroy() {
        super.onDestroy()
        store.removeListener(changed)
    }

    override fun onResume() {
        super.onResume()
        setupTopAppBar(binding.listAppbar, NavigationIcon.Arrow)
        binding.root.setBackgroundColor(getProperBackgroundColor())
        binding.listAddBar.setBackgroundColor(getBottomNavigationBackgroundColor())
        binding.listAddText.setTextColor(getProperTextColor())
        binding.listAddText.setHintTextColor(getProperTextColor() and 0x99FFFFFF.toInt())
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
        TODAY -> store.items().filter { !it.done && TodoText.isTodayOrLate(it) }.sortedBy { it.due }
        UPCOMING -> store.items().filter { !it.done && it.due != null && !TodoText.isTodayOrLate(it) }.sortedBy { it.due }
        else -> store.items(listName)
    }

    private fun add() {
        val text = binding.listAddText.text.toString().trim()
        if (text.isEmpty()) return
        // several lines pasted at once become several to-dos
        text.lines().map { it.trim().removePrefix("- ").removePrefix("[ ] ").trim() }.filter { it.isNotEmpty() }.reversed().forEach { store.addItem(listName, it) }
        binding.listAddText.setText("")
        TodoSync.maybeSync(this, force = true)
    }

    private fun draw() {
        binding.listToolbar.title = title()
        val list = store.list(listName)
        val info = when {
            isSmart -> getString(if (listName == TODAY) R.string.td_today_detail else R.string.td_upcoming_detail)
            list?.haList != null -> getString(R.string.td_ha_list_info)
            list?.share == "household" -> getString(R.string.td_shared_info)
            else -> null
        }
        binding.listInfo.text = info
        binding.listInfo.beVisibleIf(info != null)
        val all = items()
        val open = all.filter { !it.done }
        val done = all.filter { it.done }
        val rows = ArrayList<Row>()
        open.forEach { rows.add(Row.Item(it)) }
        if (open.isEmpty()) rows.add(Row.Header(getString(if (isSmart) R.string.td_nothing_due else R.string.td_add_first)))
        if (done.isNotEmpty()) {
            rows.add(Row.Header(getString(if (showDone) R.string.td_done_count_hide else R.string.td_done_count_show, done.size), toggles = true))
            if (showDone) done.forEach { rows.add(Row.Item(it)) }
        }
        adapter.submit(rows)
    }

    private sealed class Row {
        data class Item(val item: TodoItem) : Row()
        data class Header(val text: String, val toggles: Boolean = false) : Row()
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
            fun bind(row: Row.Header) {
                b.header.text = row.text
                b.header.setTextColor(getProperTextColor())
                b.header.isClickable = row.toggles
                b.header.setOnClickListener(if (row.toggles) { _ -> showDone = !showDone; draw() } else null)
            }
        }

        inner class ItemHolder(val b: ItemTodoBinding) : RecyclerView.ViewHolder(b.root) {
            fun bind(item: TodoItem) {
                val text = getProperTextColor()
                val size = getTextSize()
                b.todoTitle.text = item.title
                b.todoTitle.setTextColor(text)
                b.todoTitle.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
                b.todoTitle.alpha = if (item.done) 0.55f else 1f
                b.todoTitle.paintFlags = if (item.done) b.todoTitle.paintFlags or Paint.STRIKE_THRU_TEXT_FLAG else b.todoTitle.paintFlags and Paint.STRIKE_THRU_TEXT_FLAG.inv()
                val due = TodoText.due(this@ListActivity, item)
                val detail = listOfNotNull(if (isSmart) item.list else null, due, item.notes?.lineSequence()?.firstOrNull()?.ifEmpty { null }).joinToString(" · ")
                b.todoDetail.text = detail
                b.todoDetail.beVisibleIf(detail.isNotEmpty())
                b.todoDetail.setTextColor(if (!item.done && TodoText.isLate(item)) PlentyLate.color(this@ListActivity) else text)
                b.todoDetail.setTextSize(TypedValue.COMPLEX_UNIT_PX, size * 0.8f)
                b.todoCheck.setOnCheckedChangeListener(null)
                b.todoCheck.isChecked = item.done
                b.todoCheck.buttonTintList = android.content.res.ColorStateList.valueOf(getProperPrimaryColor())
                b.todoCheck.contentDescription = getString(if (item.done) R.string.td_mark_not_done else R.string.td_mark_done) + ": " + item.title
                b.todoCheck.setOnCheckedChangeListener { _, checked ->
                    store.update(item.copy(done = checked))
                    TodoSync.maybeSync(this@ListActivity, force = true)
                }
                b.todoRow.contentDescription = listOf(item.title, detail).filter { it.isNotEmpty() }.joinToString(", ")
                b.todoRow.setOnClickListener { ItemDialog(this@ListActivity, item) }
                ViewCompat.replaceAccessibilityAction(b.todoRow, androidx.core.view.accessibility.AccessibilityNodeInfoCompat.AccessibilityActionCompat.ACTION_CLICK, getString(R.string.td_edit), null)
            }
        }
    }

    companion object {
        const val LIST = "list"
        const val TODAY = "\u0000today"
        const val UPCOMING = "\u0000upcoming"
    }
}

/** The colour for late to-dos, readable on the page. */
object PlentyLate {
    fun color(context: android.content.Context) =
        family.plenty.theme.PlentyTheme.readableAccent(0xFFD32F2F.toInt(), context.getProperBackgroundColor(), true)
}
