package org.plentysoftware.todo

/** Plenty To Do's application (Fossify's, which sets up the shared code). */
class TodoApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        settingsFiles()
        // Settings > Move your data
        org.plentysoftware.share.PlentyData.app = TodoData
        val restore = { c: android.content.Context, e: org.plentysoftware.bin.PlentyBin.Entry -> TodoStore.get(c).restoreFromBin(e) }
        org.plentysoftware.bin.PlentyBin.restorers[TodoStore.BIN_LIST] = restore
        org.plentysoftware.bin.PlentyBin.restorers[TodoStore.BIN_ITEM] = restore
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done ->
            TodoSync.maybeSync(c, force) { problem ->
                TodoReminders.schedule(c)
                done(problem)
            }
        }
        org.plentysoftware.connect.Connect.onLeft = { c -> TodoStore.get(c).forgetServer() }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(TodoSync.TODO to getString(R.string.ts_sync_todo))
        // Settings > Plenty Connect > Other ways to sync: your lists and to-dos with your other phone, or through a folder
        org.plentysoftware.sync.PlentySync.register(this, TodoPhoneSync)
        // before 0.6 To Do had its own background sync
        try {
            androidx.work.WorkManager.getInstance(this).cancelUniqueWork("sync")
        } catch (_: Exception) {
        }
    }

    /**
     * To Do's own settings files, with every setting you can change and its default, so settings files, Move your
     * data and Sync with your other phone give a new phone all of them (not only the ones it already has). What's
     * about this phone alone (the tab it was left on, the backup folder on it, its last backup) stays here.
     */
    private fun settingsFiles() {
        val f = org.plentysoftware.settings.PlentySettingsFile
        f.addFile(TodoPrefs.FILE, defaults = mapOf(
            "look" to TodoPrefs.STICKY,
            "list_sort" to "custom",
            "grid" to true,
            "new_at_top" to true,
            "ticked_to_bottom" to true,
            "day_reminder_at" to 9 * 60,
            "notify_changes" to true,
            "notify_new_lists" to true,
            "shopping_tab" to false,
            "share_today" to true,
            "reminders" to true,
        ))
        f.phoneOnly(TodoPrefs.FILE, "tab", "welcomed")
        // the backup password is the shared one (PlentyBackupLock), never in here
        f.addFile(TodoBackup.FILE, defaults = mapOf("daily" to false, TodoBackup.TO_CONNECT to true))
        f.phoneOnly(TodoBackup.FILE, "folder", "last", "problem", "server")
        // only looks and orders To Do has are taken from a file
        org.plentysoftware.settings.PlentySettingsRules.appTextRules += mapOf(
            "look" to { v: String -> v in TodoPrefs.LOOKS },
            "list_sort" to { v: String -> v in TodoPrefs.SORTS },
        )
    }
}
