package org.plentysoftware.todo

import android.app.Activity
import android.app.AlarmManager
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.result.contract.ActivityResultContracts
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ConnectPage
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
        // Reminders and the list-change switches are one Notifications page (0.10); Backups is part of Your data
        NOTIFICATIONS, REMINDERS -> notifications()
        LISTS -> lists()
        ACCOUNTS, HOME_ASSISTANT -> homeAssistant()
        SharedPages.YOUR_DATA, BACKUPS -> yourData()
        SharedPages.ADVANCED -> advanced()
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, more = listOf(
            SettingsSection(s(R.string.ts_privacy_leaves), listOf(SettingsRow.Note(s(R.string.ts_privacy_leaves_note)))),
        ))
        FEEDBACK -> feedback()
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
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        SharedPages.usesHomeAssistant = true
        val page = SharedPages.main(
            context = this,
            icon = org.fossify.commons.R.drawable.plenty_ic_home,
            description = s(R.string.ts_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.tsl_lists), listOf(
                        SettingsRow.Page(s(R.string.ts_lists), org.fossify.commons.R.drawable.plenty_ic_checklist, LISTS, summary = {
                            s(if (TodoPrefs(this).look == TodoPrefs.PLANNER) R.string.td_look_planner else R.string.td_look_sticky)
                        }),
                    )
                ),
            ),
            // one Notifications row: reminders, list changes and Android's settings are inside it
            notificationRows = listOf(
                SettingsRow.Page(s(R.string.ts_notifications), org.fossify.commons.R.drawable.plenty_ic_bell, NOTIFICATIONS, summary = { notificationSummary() }),
            ),
            notifications = false,
            connectRows = listOf(
                SettingsRow.Page(s(R.string.ts_ha), org.fossify.commons.R.drawable.plenty_ic_home, HOME_ASSISTANT, summary = { haStatus() }),
            ),
            // backups, export and import, moving and the settings file all live in Your data
            backupRows = emptyList(),
            helpUrl = "$REPO#help",
            aboutPage = ABOUT,
        )
        // Send feedback opens a choice (email or GitHub), since not everyone uses GitHub. The shared row opens
        // GitHub straight away; once the shared code has the choice too, this can go.
        val feedback = s(org.fossify.commons.R.string.plenty_send_feedback)
        return SettingsPage(
            page.id, page.title, page.icon, page.description,
            page.sections.map { section ->
                SettingsSection(section.label, section.rows.map { row ->
                    if (row is SettingsRow.Action && row.title == feedback) SettingsRow.Page(feedback, org.fossify.commons.R.drawable.plenty_ic_feedback, FEEDBACK) else row
                })
            },
            page.shape,
        )
    }

    private fun notificationSummary(): String {
        val p = TodoPrefs(this)
        val on = listOfNotNull(
            if (TodoReminders.on(this)) s(R.string.ts_reminders) else null,
            if (p.notifyChanges || p.notifyNewLists) s(R.string.ts_list_changes) else null,
        )
        return if (on.isEmpty()) s(R.string.ts_off) else on.joinToString(", ")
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

    private fun notifications() = SettingsPage(
        NOTIFICATIONS, s(R.string.ts_notifications), org.fossify.commons.R.drawable.plenty_ic_bell, s(R.string.ts_notifications_desc), listOf(
            SettingsSection(
                s(R.string.ts_reminders), listOf(
                    SettingsRow.Toggle(s(R.string.ts_remind), s(R.string.ts_remind_info), { TodoReminders.on(this) }, {
                        TodoReminders.setOn(this, it)
                        if (it) askForNotifications()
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
                s(R.string.ts_list_changes), listOf(
                    SettingsRow.Toggle(s(R.string.td_notify_changes), s(R.string.td_notify_changes_info), { TodoPrefs(this).notifyChanges }, { TodoPrefs(this).notifyChanges = it; if (it) askForNotifications() }),
                    SettingsRow.Toggle(s(R.string.td_notify_new), s(R.string.td_notify_new_info), { TodoPrefs(this).notifyNewLists }, { TodoPrefs(this).notifyNewLists = it; if (it) askForNotifications() }),
                )
            ),
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_notifications_system), s(org.fossify.commons.R.string.plenty_notifications_system_info)) { a ->
                        SharedPages.openNotificationSettings(a)
                    },
                )
            ),
        )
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
                        SettingsRow.Action(s(R.string.ts_ha_status), value = { haStatus() }) {},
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

    /**
     * Your data, all in one place (0.10): backups (made by themselves, or now), exporting and importing with tick
     * boxes, moving to a new phone, and the settings file (which used to be under Advanced).
     */
    private fun yourData() = SettingsPage(
        SharedPages.YOUR_DATA, s(org.fossify.commons.R.string.plenty_your_data), org.fossify.commons.R.drawable.plenty_ic_data, s(R.string.ts_data_desc), listOf(
            SettingsSection(
                s(R.string.tb_backups), listOf(
                    SettingsRow.Action(s(R.string.tb_now), s(R.string.tb_now_info), value = { lastBackup() }, icon = org.fossify.commons.R.drawable.plenty_ic_backup) {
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
                    SettingsRow.Action(s(R.string.tb_restore), s(R.string.tb_restore_info), icon = org.fossify.commons.R.drawable.plenty_ic_import) {
                        try {
                            pickRestore.launch(arrayOf("application/json", "application/octet-stream", "text/plain"))
                        } catch (_: Exception) {
                            toast(org.fossify.commons.R.string.system_service_disabled)
                        }
                    },
                )
            ),
            SettingsSection(
                s(R.string.ts_export_import), listOf(
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_everything_export_all), s(org.fossify.commons.R.string.plenty_everything_export_all_info), icon = org.fossify.commons.R.drawable.plenty_ic_backup) {
                        org.plentysoftware.share.PlentyEverythingActivity.start(it, org.plentysoftware.share.PlentyEverythingActivity.EVERYTHING)
                    },
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_everything_export_some), s(R.string.ts_export_some_info), icon = org.fossify.commons.R.drawable.plenty_ic_checklist) {
                        org.plentysoftware.share.PlentyEverythingActivity.start(it, org.plentysoftware.share.PlentyEverythingActivity.PICK)
                    },
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_everything_import_row), s(org.fossify.commons.R.string.plenty_everything_import_info), icon = org.fossify.commons.R.drawable.plenty_ic_import) {
                        org.plentysoftware.share.PlentyEverythingActivity.start(it, org.plentysoftware.share.PlentyEverythingActivity.IMPORT)
                    },
                )
            ),
            SettingsSection(
                s(R.string.ts_new_phone), listOf(
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_move_data), s(R.string.ts_move_info), icon = org.fossify.commons.R.drawable.plenty_ic_send) {
                        it.startActivity(Intent(it, org.plentysoftware.share.PlentyTransferActivity::class.java))
                    },
                )
            ),
            SettingsSection(
                s(R.string.ts_settings_file), listOf(
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_export_settings), s(org.fossify.commons.R.string.plenty_export_settings_info)) { a ->
                        org.plentysoftware.settings.PlentySettingsFile.export(a)
                    },
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_import_settings), s(org.fossify.commons.R.string.plenty_import_settings_info)) { a ->
                        org.plentysoftware.settings.PlentySettingsFile.import(a)
                    },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.ts_data_note)))),
        )
    )

    /** Advanced, without the settings file (it moved to Your data): what's stored, and putting settings back. */
    private fun advanced() = SettingsPage(
        SharedPages.ADVANCED, s(org.fossify.commons.R.string.plenty_advanced), org.fossify.commons.R.drawable.plenty_ic_key, s(R.string.ts_advanced_desc), listOf(
            SettingsSection(
                s(org.fossify.commons.R.string.plenty_storage_label), listOf(
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_whats_stored), s(org.fossify.commons.R.string.plenty_whats_stored_info)) { a ->
                        org.plentysoftware.settings.PlentySettingsFile.showStored(a)
                    },
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_reset_settings), s(org.fossify.commons.R.string.plenty_reset_settings_info), danger = true) { a ->
                        org.plentysoftware.settings.PlentySettingsFile.reset(a)
                    },
                )
            ),
        )
    )

    /** Send feedback: email support (no account needed) or a GitHub issue. */
    private fun feedback() = SettingsPage(
        FEEDBACK, s(org.fossify.commons.R.string.plenty_send_feedback), org.fossify.commons.R.drawable.plenty_ic_feedback, s(R.string.ts_feedback_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.ts_feedback_email), s(R.string.ts_feedback_email_info), value = { SUPPORT }, icon = org.fossify.commons.R.drawable.plenty_ic_message) { a ->
                        emailSupport(a)
                    },
                    SettingsRow.Action(s(R.string.ts_feedback_github), s(R.string.ts_feedback_github_info), value = { s(R.string.ts_feedback_github_value) }, icon = org.fossify.commons.R.drawable.plenty_ic_globe) { a ->
                        open(a, "$REPO/issues/new")
                    },
                    SettingsRow.Note(s(R.string.ts_feedback_note)),
                )
            ),
        )
    )

    private fun emailSupport(a: Activity) {
        val subject = getString(R.string.ts_feedback_subject, BuildConfig.VERSION_NAME)
        val body = getString(R.string.ts_feedback_body, BuildConfig.VERSION_NAME, "${Build.MANUFACTURER} ${Build.MODEL}", Build.VERSION.RELEASE)
        val mail = Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:")).apply {
            putExtra(Intent.EXTRA_EMAIL, arrayOf(SUPPORT))
            putExtra(Intent.EXTRA_SUBJECT, subject)
            putExtra(Intent.EXTRA_TEXT, body)
        }
        try {
            a.startActivity(mail)
        } catch (_: Exception) {
            // no email app: the address goes on the clipboard instead
            getSystemService(android.content.ClipboardManager::class.java)?.setPrimaryClip(android.content.ClipData.newPlainText(SUPPORT, SUPPORT))
            toast(getString(R.string.ts_feedback_no_email, SUPPORT))
        }
    }

    private fun about() = SettingsPage(
        ABOUT, s(R.string.ts_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.ts_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.ts_version), value = { BuildConfig.VERSION_NAME + " " + s(R.string.ts_testing) }) { open(it, "$REPO/releases") },
                    SettingsRow.Action(s(R.string.ts_made_by), value = { s(R.string.ts_made_by_value) }) {},
                    SettingsRow.Action(s(R.string.ts_licence), value = { s(R.string.ts_licence_value) }) { open(it, "$REPO/blob/main/LICENSE") },
                )
            ),
            SettingsSection(
                s(R.string.ts_links), listOf(
                    SettingsRow.Action(s(R.string.ts_whats_new), value = { s(R.string.ts_whats_new_value) }) { open(it, "$REPO/releases") },
                    SettingsRow.Action(s(R.string.ts_website), value = { WEBSITE.removePrefix("https://") }) { open(it, WEBSITE) },
                    SettingsRow.Action(s(R.string.ts_source), value = { REPO.removePrefix("https://") }) { open(it, REPO) },
                    SettingsRow.Action(s(R.string.ts_security), value = { s(R.string.ts_security_value) }) { open(it, "$REPO/blob/main/SECURITY.md") },
                    SettingsRow.Action(s(R.string.ts_support), value = { SUPPORT }) { emailSupport(it) },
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
        /** Before 0.10: Reminders (now inside Notifications). */
        const val REMINDERS = "reminders"
        const val NOTIFICATIONS = "notifications"
        const val FEEDBACK = "feedback"
        const val LISTS = "lists"
        /** Before 0.9: Accounts and sync (now Home Assistant, under Plenty Connect). */
        const val ACCOUNTS = "accounts"
        const val HOME_ASSISTANT = "home_assistant"
        /** Before 0.10: Backups (now inside Your data). */
        const val BACKUPS = "backups"
        const val ABOUT = "about"
        private const val REPO = "https://github.com/plentysoftware/plenty-to-do"
        private const val WEBSITE = "https://apps.plentysoftware.org/to-do/"
        private const val SUPPORT = "support@plentysoftware.org"
    }
}
