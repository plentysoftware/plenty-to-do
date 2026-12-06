package org.plentysoftware.todo

import android.content.Intent
import android.os.Bundle
import androidx.activity.result.contract.ActivityResultContracts
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentyPermissions
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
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
            // a backup with a password: asked for first
            org.plentysoftware.share.PlentyProtect.prepareImport(this, uri) {
                val problem = TodoBackup.restore(this, uri)
                toast(problem ?: s(R.string.tb_restored))
                if (problem == null) TodoSync.maybeSync(this, force = true)
            }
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
        // Reminders and the list-change switches are one Notifications page, made the shared way (0.20.0); the old
        // page names still open it
        SharedPages.NOTIFICATIONS, NOTIFICATIONS, REMINDERS -> notifications()
        LISTS -> lists()
        ACCOUNTS, HOME_ASSISTANT -> homeAssistant()
        // before 0.20.0 these were To Do's own pages: now the shared ones
        BACKUPS -> SharedPages.shared(this, SharedPages.BACKUPS) { screen.draw() }
        ABOUT -> SharedPages.shared(this, SharedPages.ABOUT) { screen.draw() }
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, more = listOf(
            SettingsSection(
                s(R.string.ts_other_apps), listOf(
                    SettingsRow.Toggle(s(R.string.ts_share_today), s(R.string.ts_share_today_info), { TodoPrefs(this).shareToday }, { TodoPrefs(this).shareToday = it }),
                )
            ),
            SettingsSection(s(R.string.ts_privacy_leaves), listOf(SettingsRow.Note(s(R.string.ts_privacy_leaves_note)))),
        ))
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
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        SharedPages.usesHomeAssistant = true
        // what each permission is for, in To Do's words (Settings > Permissions)
        PlentyPermissions.why = mapOf(
            PlentyPermissions.NOTIFICATIONS to s(R.string.ts_perm_notifications_why),
            PlentyPermissions.EXACT_ALARMS to s(R.string.ts_exact_info),
            PlentyPermissions.CAMERA to s(R.string.ts_perm_camera_why),
        )
        return SharedPages.main(
            context = this,
            icon = org.fossify.commons.R.drawable.plenty_ic_home,
            description = s(R.string.ts_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.tsl_lists), listOf(
                        SettingsRow.Page(s(R.string.ts_lists), org.fossify.commons.R.drawable.plenty_ic_checklist, LISTS),
                    )
                ),
            ),
            // one Notifications row: reminders, list changes and Android's settings are on its page
            notificationsPage = SharedPages.NOTIFICATIONS,
            connectRows = listOf(
                SettingsRow.Page(s(R.string.ts_ha), org.fossify.commons.R.drawable.plenty_ic_home, HOME_ASSISTANT),
            ),
            // Backups is its own row, next to Your data
            backupRows = backupRows(),
            helpUrl = "$REPO#help",
            about = SharedPages.AboutInfo(sourceUrl = REPO),
        )
    }

    private fun lists(): SettingsPage {
        val p = TodoPrefs(this)
        return SettingsPage(
            LISTS, s(R.string.ts_lists), org.fossify.commons.R.drawable.plenty_ic_checklist, s(R.string.ts_lists_desc), listOf(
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

    private fun notifications() = SharedPages.notifications(
        this, SharedPages.NOTIFICATIONS, s(R.string.ts_notifications_desc), listOf(
            SettingsSection(
                s(R.string.ts_reminders), listOf(
                    SettingsRow.Toggle(s(R.string.ts_remind), s(R.string.ts_remind_info), { TodoReminders.on(this) }, {
                        TodoReminders.setOn(this, it)
                        if (it) askForNotifications()
                    }),
                    SettingsRow.Action(s(R.string.td_day_reminder), s(R.string.td_day_reminder_info), value = {
                        TodoText.time(this, TodoText.startOfDay(System.currentTimeMillis()) + TodoPrefs(this).dayReminderAt * 60_000L)
                    }) {
                        val at = TodoPrefs(this).dayReminderAt
                        android.app.TimePickerDialog(this, { _, h, m ->
                            TodoPrefs(this).dayReminderAt = h * 60 + m
                            TodoReminders.schedule(this)
                            screen.draw()
                        }, at / 60, at % 60, TodoText.use24Hour(this)).show()
                    },
                    SettingsRow.Note(s(R.string.ts_reminders_note)),
                )
            ),
            SettingsSection(
                s(R.string.ts_list_changes), listOf(
                    SettingsRow.Toggle(s(R.string.td_notify_changes), s(R.string.td_notify_changes_info), { TodoPrefs(this).notifyChanges }, { TodoPrefs(this).notifyChanges = it; if (it) askForNotifications() }),
                    SettingsRow.Toggle(s(R.string.td_notify_new), s(R.string.td_notify_new_info), { TodoPrefs(this).notifyNewLists }, { TodoPrefs(this).notifyNewLists = it; if (it) askForNotifications() }),
                )
            ),
        ),
    )

    private fun haStatus(): String {
        val client = Connect.client(this)
        return when {
            !client.isJoined -> s(R.string.ts_ha_needs_connect)
            TodoSync.haConnected(this) -> resources.getQuantityString(R.plurals.ts_ha_lists_count, TodoSync.haLists(this).size, TodoSync.haLists(this).size)
            else -> s(R.string.ts_ha_not_linked)
        }
    }

    /** Home Assistant's to-do lists, through Plenty Connect (in the Plenty Connect section): which are linked to which list here. */
    private fun homeAssistant(): SettingsPage {
        val linked = if (Connect.client(this).isJoined && TodoSync.haConnected(this)) TodoSync.haLists(this) else emptyMap()
        val lists = TodoStore.get(this).lists()
        return SettingsPage(
            HOME_ASSISTANT, s(R.string.ts_ha), org.fossify.commons.R.drawable.plenty_ic_home, s(R.string.ts_ha_desc), listOfNotNull(
                SettingsSection(
                    null, listOf(
                        // tapping it goes where you'd set it up: Plenty Connect when this phone isn't joined, else how to link it
                        SettingsRow.Action(s(R.string.ts_ha_status), value = { haStatus() }) { a ->
                            if (!Connect.client(a).isJoined) PlentySettingsScreen.open(a, TodoSettingsActivity::class.java, ConnectPage.ID)
                            else org.plentysoftware.ui.PlentyDialogs.show(a, s(R.string.ts_ha), s(R.string.ts_ha_note), getString(org.fossify.commons.R.string.ok), {})
                        },
                    )
                ),
                if (linked.isEmpty()) null else SettingsSection(
                    s(R.string.ts_ha_lists), linked.entries.sortedBy { it.value.lowercase() }.map { (entity, name) ->
                        val here = lists.firstOrNull { it.haList == entity }
                        SettingsRow.Action(name, value = { here?.name ?: s(R.string.ts_ha_not_here) }) { a ->
                            if (here != null) a.startActivity(Intent(a, ListActivity::class.java).putExtra(ListActivity.LIST, here.name))
                        }
                    }
                ),
                SettingsSection(null, listOf(SettingsRow.Note(s(R.string.ts_ha_note)))),
            )
        )
    }

    private fun lastBackup() = TodoBackup.lastProblem(this) ?: TodoBackup.last(this).let {
        if (it == 0L) s(R.string.tb_never) else getString(R.string.tb_last, org.plentysoftware.ui.PlentyUi.ago(this@TodoSettingsActivity, it))
    }

    /** The shared Backups page's rows: made by themselves or now, where they go, the password, and restoring one. */
    private fun backupRows(): List<SettingsRow> = listOf(
        SettingsRow.Action(s(R.string.tb_now), s(R.string.tb_now_info), value = { lastBackup() }) {
            toast(R.string.tb_backing_up)
            TodoBackup.backUp(this) { problem ->
                runOnUiThread {
                    toast(problem ?: s(R.string.tb_done))
                    if (!isDestroyed) screen.draw()
                }
            }
        },
        SettingsRow.Toggle(s(R.string.tb_daily), s(R.string.tb_daily_info), { TodoBackup.daily(this) }, { TodoBackup.setDaily(this, it) }),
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
        org.plentysoftware.share.PlentyBackupLock.row(this) { screen.draw() },
        SettingsRow.Action(s(R.string.tb_restore), s(R.string.tb_restore_info)) {
            try {
                pickRestore.launch(arrayOf("application/json", "application/octet-stream", "text/plain"))
            } catch (_: Exception) {
                toast(org.fossify.commons.R.string.system_service_disabled)
            }
        },
    )

    companion object {
        /** Before 0.10: Reminders (now inside Notifications). */
        const val REMINDERS = "reminders"
        /** Before 0.20.0: To Do's own Notifications page (now the shared one, SharedPages.NOTIFICATIONS). */
        const val NOTIFICATIONS = "notifications"
        const val LISTS = "lists"
        /** Before 0.9: Accounts and sync (now Home Assistant, under Plenty Connect). */
        const val ACCOUNTS = "accounts"
        const val HOME_ASSISTANT = "home_assistant"
        /** Before 0.20.0: To Do's own Backups and About pages (now the shared ones). */
        const val BACKUPS = "backups"
        const val ABOUT = "about"
        private const val REPO = "https://github.com/plentysoftware/plenty-to-do"
    }
}
