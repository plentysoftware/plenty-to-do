package family.plenty.todo

import android.annotation.SuppressLint
import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.util.TypedValue
import android.view.LayoutInflater
import android.view.ViewGroup
import androidx.recyclerview.widget.RecyclerView
import family.plenty.theme.PlentyTheme
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.beVisibleIf
import org.fossify.commons.extensions.getBottomNavigationBackgroundColor
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.viewBinding
import family.plenty.todo.databinding.ActivityMainBinding
import family.plenty.todo.databinding.ItemCardBinding

/**
 * Plenty To Do's main screen: Today (due today or late) and Upcoming at the top, then your lists with how
 * many are left in each. Lists from Home Assistant show its badge; household lists show "Shared". Searching
 * looks through every to-do.
 */
class MainActivity : TodoBaseActivity() {
    override var isSearchBarEnabled = true
    private val binding by viewBinding(ActivityMainBinding::inflate)
    private val store by lazy { TodoStore.get(this) }
    private val adapter = CardAdapter()
    private var query = ""
    private val changed = { runOnUiThread { draw() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        setupEdgeToEdge(padBottomImeAndSystem = listOf(binding.mainList))
        binding.mainList.adapter = adapter
        binding.mainMenu.apply {
            requireToolbar().inflateMenu(R.menu.menu_main)
            toggleHideOnScroll(false)
            setupMenu()
            updateHintText(getString(R.string.td_search))
            onSearchTextChangedListener = { query = it; draw() }
            onSearchClosedListener = { query = ""; draw() }
            requireToolbar().setOnMenuItemClickListener {
                if (it.itemId == R.id.main_settings) startActivity(Intent(this@MainActivity, TodoSettingsActivity::class.java))
                true
            }
        }
        binding.mainNewList.setOnClickListener { ListDialog(this, null) { name -> openList(name) } }
        store.onChange(changed)
        handlePermission(org.fossify.commons.helpers.PERMISSION_POST_NOTIFICATIONS) { }
    }

    override fun onDestroy() {
        super.onDestroy()
        store.removeListener(changed)
    }

    override fun onResume() {
        super.onResume()
        binding.mainMenu.updateColors()
        binding.root.setBackgroundColor(getProperBackgroundColor())
        binding.mainNewList.setColors(getProperTextColor(), getProperPrimaryColor(), getProperBackgroundColor())
        draw()
        TodoReminders.schedule(this)
        TodoSync.maybeSync(this) { runOnUiThread { draw() } }
        TodoBackup.maybeDaily(this)
    }

    override fun onBackPressedCompat(): Boolean = if (binding.mainMenu.isSearchOpen) {
        binding.mainMenu.closeSearch()
        true
    } else false

    private fun openList(name: String) = startActivity(Intent(this, ListActivity::class.java).putExtra(ListActivity.LIST, name))

    private fun draw() {
        val cards = ArrayList<Card>()
        val q = query.trim().lowercase()
        if (q.isNotEmpty()) {
            store.items().filter { it.title.lowercase().contains(q) || it.notes.orEmpty().lowercase().contains(q) }.forEach {
                cards.add(Card(it.title, listOfNotNull(it.list, TodoText.due(this, it)).joinToString(" · "), "", null, 0, done = it.done) { openList(it.list) })
            }
            if (cards.isEmpty()) cards.add(Card(getString(R.string.td_nothing_found), "", "", null, 0) {})
        } else {
            val open = store.items().filter { !it.done }
            val today = open.count { TodoText.isTodayOrLate(it) }
            val upcoming = open.count { it.due != null && !TodoText.isTodayOrLate(it) }
            cards.add(Card(getString(R.string.td_today), getString(R.string.td_today_detail), today.toString(), null, PlentyTheme.accentColor(this)) {
                openList(ListActivity.TODAY)
            })
            cards.add(Card(getString(R.string.td_upcoming), getString(R.string.td_upcoming_detail), upcoming.toString(), null, 0xFF4C8DF6.toInt()) {
                openList(ListActivity.UPCOMING)
            })
            store.lists().forEach { list ->
                val items = store.items(list.name)
                val left = items.count { !it.done }
                val badge = when {
                    list.haList != null -> getString(R.string.td_ha_badge)
                    list.share == "household" -> getString(R.string.td_shared)
                    else -> null
                }
                val next = items.firstOrNull { !it.done }?.title
                cards.add(Card(list.name, next ?: getString(R.string.td_all_done), left.toString(), badge, if (list.color != 0) list.color else 0xFF8892A3.toInt()) {
                    openList(list.name)
                })
            }
        }
        adapter.submit(cards)
    }

    private data class Card(val title: String, val detail: String, val count: String, val badge: String?, val dot: Int, val done: Boolean = false, val click: () -> Unit)

    private inner class CardAdapter : RecyclerView.Adapter<CardAdapter.Holder>() {
        private var cards = listOf<Card>()

        @SuppressLint("NotifyDataSetChanged")
        fun submit(list: List<Card>) {
            cards = list
            notifyDataSetChanged()
        }

        override fun getItemCount() = cards.size
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int) = Holder(ItemCardBinding.inflate(LayoutInflater.from(parent.context), parent, false))
        override fun onBindViewHolder(holder: Holder, position: Int) = holder.bind(cards[position])

        inner class Holder(val b: ItemCardBinding) : RecyclerView.ViewHolder(b.root) {
            fun bind(card: Card) {
                val text = getProperTextColor()
                val size = getTextSize()
                b.card.backgroundTintList = ColorStateList.valueOf(getBottomNavigationBackgroundColor())
                b.cardTitle.text = card.title
                b.cardTitle.paintFlags = if (card.done) b.cardTitle.paintFlags or android.graphics.Paint.STRIKE_THRU_TEXT_FLAG else b.cardTitle.paintFlags and android.graphics.Paint.STRIKE_THRU_TEXT_FLAG.inv()
                b.cardDetail.text = card.detail
                b.cardDetail.beVisibleIf(card.detail.isNotEmpty())
                b.cardCount.text = card.count
                listOf(b.cardTitle, b.cardDetail, b.cardCount).forEach { it.setTextColor(text) }
                b.cardTitle.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
                b.cardDetail.setTextSize(TypedValue.COMPLEX_UNIT_PX, size * 0.82f)
                b.cardCount.setTextSize(TypedValue.COMPLEX_UNIT_PX, size * 1.1f)
                b.cardDot.beVisibleIf(card.dot != 0)
                b.cardDot.backgroundTintList = ColorStateList.valueOf(card.dot)
                b.cardBadge.beVisibleIf(card.badge != null)
                b.cardBadge.text = card.badge
                b.cardBadge.backgroundTintList = ColorStateList.valueOf(getProperPrimaryColor())
                b.cardBadge.setTextColor(PlentyTheme.onColor(getProperPrimaryColor()))
                b.card.contentDescription = listOfNotNull(
                    card.title,
                    card.badge,
                    if (card.count.isNotEmpty()) getString(R.string.td_left_count, card.count) else null,
                    card.detail.ifEmpty { null },
                ).joinToString(", ")
                b.card.setOnClickListener { card.click() }
            }
        }
    }
}

/** Every Plenty To Do screen: Fossify's base screen with Plenty To Do's name and icon. */
abstract class TodoBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}
