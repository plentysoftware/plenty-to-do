package family.plenty.todo

/** Plenty To Do's application (Fossify's, which sets up the shared code). */
class TodoApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Settings > Move your data
        family.plenty.share.PlentyData.app = TodoData
    }
}
