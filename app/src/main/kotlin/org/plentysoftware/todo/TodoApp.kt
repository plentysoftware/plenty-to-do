package org.plentysoftware.todo

/** Plenty To Do's application (Fossify's, which sets up the shared code). */
class TodoApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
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
}
