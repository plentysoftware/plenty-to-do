package family.plenty.todo

import android.app.Activity
import android.app.AlarmManager
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.format.DateUtils
import androidx.activity.result.contract.ActivityResultContracts
import family.plenty.connect.Connect
import family.plenty.settings.ConnectPage
import family.plenty.settings.PlentySettingsScreen
import family.plenty.settings.SettingsPage
import family.plenty.settings.SettingsRow
import family.plenty.settings.SettingsSection
import family.plenty.settings.SharedPages
import org.fossify.commons.extensions.toast

/** Plenty To Do's settings, Restock style. */
class TodoSettingsActivity : TodoBaseActivity() {
    private lateinit var screen: PlentySettingsScreen

    private val pickBackupFolder = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) {
            TodoBackup.setFolder(this, uri)
            screen.draw()
        }
    }

    private val pickRestore = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            val problem = TodoBackup.restore(this, uri)
            toast(problem ?: s(R.string.tb_restored))
            if (problem == null) TodoSync.maybeSync(this, force = true)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        REMINDERS -> reminders()
        LISTS -> lists()
        ACCOUNTS -> accounts()
        BACKUPS -> backups()
        ABOUT -> about()
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(TodoSync.TODO to s(R.string.ts_sync_todo)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                TodoSync.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        SharedPages.MAKE_IT_YOURS -> SharedPages.makeItYours(this)
        SharedPages.ACCESSIBILITY -> SharedPages.accessibility(this)
        SharedPages.PRIVACY -> SharedPages.privacy(this, redraw = { screen.draw() })
        SharedPages.ADVANCED -> SharedPages.advanced(this)
        else -> null
    }

    private fun main() = SettingsPage(
        PlentySettingsScreen.MAIN, s(org.fossify.commons.R.string.settings), org.fossify.commons.R.drawable.plenty_ic_home, s(R.string.ts_desc), listOf(
            SettingsSection(
                s(R.string.tsl_lists), listOf(
                    SettingsRow.Page(s(R.string.ts_lists), org.fossify.commons.R.drawable.plenty_ic_data, LISTS, summary = {
                        s(if (TodoPrefs(this).look == TodoPrefs.PLANNER) R.string.td_look_planner else R.string.td_look_sticky)
                    }),
                    SettingsRow.Page(s(R.string.ts_reminders), org.fossify.commons.R.drawable.plenty_ic_bell, REMINDERS, summary = {
                        s(if (TodoReminders.on(this)) R.string.ts_on else R.string.ts_off)
                    }),
                    SettingsRow.Page(s(R.string.ts_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, ACCOUNTS),
                    SettingsRow.Page(s(R.string.tb_backups), org.fossify.commons.R.drawable.plenty_ic_backup, BACKUPS),
                    family.plenty.share.PlentyTransferActivity.row(this),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_privacy), org.fossify.commons.R.drawable.plenty_ic_lock, SharedPages.PRIVACY),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_advanced), org.fossify.commons.R.drawable.plenty_ic_key, SharedPages.ADVANCED),
                )
            ),
            SettingsSection(
                s(R.string.tsl_look), listOf(
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_make_it_yours), org.fossify.commons.R.drawable.plenty_ic_palette, SharedPages.MAKE_IT_YOURS),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_accessibility), org.fossify.commons.R.drawable.plenty_ic_accessibility, SharedPages.ACCESSIBILITY),
                )
            ),
            SettingsSection(
                s(R.string.tsl_help), listOf(
                    SettingsRow.Action(s(R.string.ts_feedback), value = { s(R.string.ts_feedback_value) }) { open(it, "$REPO/issues") },
                    SettingsRow.Page(s(R.string.ts_about), org.fossify.commons.R.drawable.plenty_ic_about, ABOUT),
                )
            ),
        )
    )

    private fun lists(): SettingsPage {
        val p = TodoPrefs(this)
        return SettingsPage(
            LISTS, s(R.string.ts_lists), org.fossify.commons.R.drawable.plenty_ic_data, s(R.string.ts_lists_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Choice(
                            s(R.string.td_look), s(R.string.td_look_info),
                            options = { listOf(TodoPrefs.STICKY to s(R.string.td_look_sticky), TodoPrefs.PLANNER to s(R.string.td_look_planner)) },
                            get = { p.look },
                            set = { TodoPrefs.pickLook(this, it); recreate() },
                        ),
                        SettingsRow.Choice(
                            s(R.string.td_sort), s(R.string.td_sort_info),
                            options = { listOf("custom" to s(R.string.td_sort_custom), "az" to s(R.string.td_sort_az), "za" to s(R.string.td_sort_za), "due" to s(R.string.td_sort_due)) },
                            get = { p.listSort },
                            set = { p.listSort = it },
                        ),
                        SettingsRow.Choice(
                            s(R.string.td_view), null,
                            options = { listOf(true to s(R.string.td_view_grid), false to s(R.string.td_view_list)) },
                            get = { p.gridView },
                            set = { p.gridView = it },
                        ),
                    )
                ),
                SettingsSection(
                    s(R.string.ts_inside_list), listOf(
                        SettingsRow.Choice(
                            s(R.string.td_new_items), null,
                            options = { listOf(true to s(R.string.td_new_items_top), false to s(R.string.td_new_items_bottom)) },
                            get = { p.newAtTop },
                            set = { p.newAtTop = it },
                        ),
                        SettingsRow.Toggle(s(R.string.td_ticked_bottom), s(R.string.td_ticked_bottom_info), { p.tickedToBottom }, { p.tickedToBottom = it }),
                    )
                ),
                SettingsSection(
                    s(R.string.td_shopping), listOf(
                        SettingsRow.Toggle(s(R.string.td_shopping_tab), s(R.string.td_shopping_tab_info), { p.shoppingTab }, { p.shoppingTab = it }),
                    )
                ),
            )
        )
    }

    private fun reminders() = SettingsPage(
        REMINDERS, s(R.string.ts_reminders), org.fossify.commons.R.drawable.plenty_ic_bell, s(R.string.ts_reminders_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Toggle(s(R.string.ts_remind), s(R.string.ts_remind_info), { TodoReminders.on(this) }, {
                        TodoReminders.setOn(this, it)
                        TodoReminders.schedule(this)
                    }),
                    SettingsRow.Action(s(R.string.ts_exact), s(R.string.ts_exact_info), value = { s(R.string.ts_exact_off) }, visible = {
                        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && getSystemService(AlarmManager::class.java)?.canScheduleExactAlarms() == false
                    }) {
                        try {
                            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                                startActivity(Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:$packageName")))
                            }
                        } catch (_: Exception) {
                        }
                    },
                    SettingsRow.Action(s(R.string.td_day_reminder), s(R.string.td_day_reminder_info), value = {
                        val at = TodoPrefs(this).dayReminderAt
                        android.text.format.DateFormat.getTimeFormat(this).format(java.util.Date(TodoText.startOfDay(System.currentTimeMillis()) + at * 60_000L))
                    }) {
                        val at = TodoPrefs(this).dayReminderAt
                        android.app.TimePickerDialog(this, { _, h, m ->
                            TodoPrefs(this).dayReminderAt = h * 60 + m
                            TodoReminders.schedule(this)
                            screen.draw()
                        }, at / 60, at % 60, android.text.format.DateFormat.is24HourFormat(this)).show()
                    },
                    SettingsRow.Note(s(R.string.ts_reminders_note)),
                )
            ),
            SettingsSection(
                s(R.string.td_notify_label), listOf(
                    SettingsRow.Toggle(s(R.string.td_notify_changes), s(R.string.td_notify_changes_info), { TodoPrefs(this).notifyChanges }, { TodoPrefs(this).notifyChanges = it; if (it) askForNotifications() }),
                    SettingsRow.Toggle(s(R.string.td_notify_new), s(R.string.td_notify_new_info), { TodoPrefs(this).notifyNewLists }, { TodoPrefs(this).notifyNewLists = it; if (it) askForNotifications() }),
                    SettingsRow.Note(s(R.string.td_notify_note)),
                )
            ),
        )
    )

    private fun accounts(): SettingsPage {
        val client = Connect.client(this)
        return SettingsPage(
            ACCOUNTS, s(R.string.ts_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, s(R.string.ts_accounts_desc), listOf(
                SettingsSection(
                    s(org.fossify.commons.R.string.plenty_connect_recommended), listOf(
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID, summary = {
                            if (client.isJoined) getString(org.fossify.commons.R.string.plenty_connect_connected, client.serverName ?: "") else s(org.fossify.commons.R.string.plenty_connect_not_set_up)
                        }),
                    )
                ),
                SettingsSection(
                    s(R.string.ts_ha), listOf(
                        SettingsRow.Action(s(R.string.ts_ha_status), value = {
                            when {
                                !client.isJoined -> s(R.string.ts_ha_needs_connect)
                                TodoSync.haConnected(this) -> getString(R.string.ts_ha_lists, TodoSync.haLists(this).size)
                                else -> s(R.string.ts_ha_not_linked)
                            }
                        }) {},
                        SettingsRow.Note(s(R.string.ts_ha_note)),
                    )
                ),
            )
        )
    }

    private fun backups() = SettingsPage(
        BACKUPS, s(R.string.tb_backups), org.fossify.commons.R.drawable.plenty_ic_backup, s(R.string.tb_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.tb_now), value = {
                        TodoBackup.lastProblem(this) ?: TodoBackup.last(this).let {
                            if (it == 0L) s(R.string.tb_never) else getString(R.string.tb_last, DateUtils.getRelativeTimeSpanString(it, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS))
                        }
                    }) {
                        toast(R.string.tb_backing_up)
                        TodoBackup.backUp(this) { problem ->
                            runOnUiThread {
                                toast(problem ?: s(R.string.tb_done))
                                if (!isDestroyed) screen.draw()
                            }
                        }
                    },
                    SettingsRow.Toggle(s(R.string.tb_daily), s(R.string.tb_daily_info), { TodoBackup.daily(this) }, { TodoBackup.setDaily(this, it) }),
                    SettingsRow.Action(s(R.string.tb_restore), s(R.string.tb_restore_info)) {
                        try {
                            pickRestore.launch(arrayOf("application/json", "application/octet-stream", "text/plain"))
                        } catch (_: Exception) {
                            toast(org.fossify.commons.R.string.system_service_disabled)
                        }
                    },
                )
            ),
            SettingsSection(
                s(R.string.tb_where), listOf(
                    SettingsRow.Action(s(R.string.tb_folder), s(R.string.tb_folder_info), value = { TodoBackup.folderName(this) ?: s(R.string.tb_pick) }) {
                        try {
                            pickBackupFolder.launch(null)
                        } catch (_: Exception) {
                            toast(org.fossify.commons.R.string.system_service_disabled)
                        }
                    },
                    SettingsRow.Toggle(
                        s(R.string.tb_server), s(R.string.tb_server_info), { TodoBackup.toServer(this) }, { TodoBackup.setToServer(this, it) },
                        visible = { Connect.client(this).isJoined },
                    ),
                )
            ),
        )
    )

    private fun about() = SettingsPage(
        ABOUT, s(R.string.ts_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.ts_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.ts_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.ts_licence), value = { s(R.string.ts_licence_value) }) { open(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.ts_source), value = { REPO.removePrefix("https://") }) { open(it, REPO) },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.ts_privacy)))),
        )
    )

    private fun open(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val REMINDERS = "reminders"
        const val LISTS = "lists"
        const val ACCOUNTS = "accounts"
        const val BACKUPS = "backups"
        const val ABOUT = "about"
        private const val REPO = "https://github.com/d-plenty/plenty-to-do"
    }
}
