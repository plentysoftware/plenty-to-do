package family.plenty.todo

import android.view.Gravity
import android.widget.LinearLayout
import androidx.appcompat.app.AlertDialog
import family.plenty.theme.PlentyTheme
import family.plenty.ui.PlentyUi
import org.fossify.commons.extensions.getProperPrimaryColor

/**
 * The first time Plenty To Do opens: "Welcome to Plenty To Do", what it is (free, no ads, no account, your
 * lists stay on this phone), and pick your look: Sticky note (the default) or Planner. Both can be changed
 * later in Settings.
 */
class WelcomeDialog(activity: MainActivity) {
    init {
        val pad = PlentyUi.dp(activity, 24)
        val box = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad / 2, pad, 0)
        }
        box.addView(PlentyUi.text(activity, activity.getString(R.string.td_welcome_text), 1f))
        box.addView(PlentyUi.text(activity, activity.getString(R.string.td_pick_look).uppercase(), 0.72f, bold = true).apply {
            alpha = 0.75f
            setPadding(0, pad, 0, PlentyUi.dp(activity, 8))
        })
        var dialog: AlertDialog? = null
        fun option(look: String, title: Int, words: Int, bar: Int, note: Int) = LinearLayout(activity).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = PlentyUi.dp(activity, 72)
            setPadding(PlentyUi.dp(activity, 12), PlentyUi.dp(activity, 10), PlentyUi.dp(activity, 12), PlentyUi.dp(activity, 10))
            PlentyUi.card(this)
            isClickable = true
            isFocusable = true
            contentDescription = activity.getString(title) + ". " + activity.getString(words)
            addView(LinearLayout(activity).apply {
                background = PlentyUi.rounded(activity, bar, 10)
                gravity = Gravity.CENTER
                addView(android.view.View(activity).apply { background = PlentyUi.rounded(activity, note, 4) }, LinearLayout.LayoutParams(PlentyUi.dp(activity, 22), PlentyUi.dp(activity, 22)))
            }, LinearLayout.LayoutParams(PlentyUi.dp(activity, 48), PlentyUi.dp(activity, 48)))
            addView(LinearLayout(activity).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(PlentyUi.dp(activity, 14), 0, 0, 0)
                addView(PlentyUi.text(activity, activity.getString(title), 1f, bold = true))
                addView(PlentyUi.text(activity, activity.getString(words), 0.85f).apply { alpha = 0.8f })
            })
            setOnClickListener {
                TodoPrefs.pickLook(activity, look)
                dialog?.dismiss()
                activity.recreate()
            }
        }
        box.addView(option(TodoPrefs.STICKY, R.string.td_look_sticky, R.string.td_look_sticky_text, TodoPrefs.STICKY_BAR, TodoPrefs.STICKY_ACCENT))
        box.addView(android.view.View(activity), LinearLayout.LayoutParams(1, PlentyUi.dp(activity, 10)))
        box.addView(option(TodoPrefs.PLANNER, R.string.td_look_planner, R.string.td_look_planner_text, TodoPrefs.PLANNER_BAR, TodoPrefs.PLANNER_ACCENT))
        box.addView(PlentyUi.text(activity, activity.getString(R.string.td_welcome_later), 0.8f).apply { alpha = 0.7f; setPadding(0, pad / 2, 0, 0) })
        dialog = AlertDialog.Builder(activity)
            .setTitle(R.string.td_welcome)
            .setView(box)
            .setCancelable(false)
            .create()
        dialog.show()
        dialog.window?.decorView?.let { PlentyTheme.onColor(activity.getProperPrimaryColor()) }
    }
}
