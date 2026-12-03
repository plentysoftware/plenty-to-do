package family.plenty.todo

/** Plenty To Do's application (Fossify's, which sets up the shared code). */
class TodoApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Settings > Move your data
        family.plenty.share.PlentyData.app = TodoData
        val restore = { c: android.content.Context, e: family.plenty.bin.PlentyBin.Entry -> TodoStore.get(c).restoreFromBin(e) }
        family.plenty.bin.PlentyBin.restorers[TodoStore.BIN_LIST] = restore
        family.plenty.bin.PlentyBin.restorers[TodoStore.BIN_ITEM] = restore
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        family.plenty.connect.ConnectSync.register(this) { c, force, done ->
            TodoSync.maybeSync(c, force) { problem ->
                TodoReminders.schedule(c)
                done(problem)
            }
        }
        family.plenty.connect.Connect.onLeft = { c -> TodoStore.get(c).forgetServer() }
        family.plenty.welcome.PlentyWelcome.connectKinds = listOf(TodoSync.TODO to getString(R.string.ts_sync_todo))
        // before 0.6 To Do had its own background sync
        try {
            androidx.work.WorkManager.getInstance(this).cancelUniqueWork("sync")
        } catch (_: Exception) {
        }
    }
}
