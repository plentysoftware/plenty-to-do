package org.plentysoftware.todo

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.documentfile.provider.DocumentFile
import org.plentysoftware.connect.Connect
import org.fossify.commons.helpers.ensureBackgroundThread
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Backups: every list and to-do in one .json file, to a folder or cloud folder you pick and to Plenty
 * Connect (which keeps the last 10). [restore] reads one back.
 */
object TodoBackup {
    private const val KEEP = 10
    private const val DAY = 24 * 60 * 60 * 1000L
    private val running = AtomicBoolean(false)
    const val FILE = "plenty_todo_backup"
    const val TO_CONNECT = "to_connect"
    private fun prefs(c: Context) = c.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    fun folder(c: Context): Uri? = prefs(c).getString("folder", null)?.let(Uri::parse)
    fun setFolder(c: Context, uri: Uri) {
        try {
            c.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        } catch (_: Exception) {
        }
        prefs(c).edit().putString("folder", uri.toString()).apply()
    }
    fun folderName(c: Context) = folder(c)?.let { DocumentFile.fromTreeUri(c, it)?.name }
    /**
     * Also back up to Plenty Connect. Kept as "to_connect" since 0.20.1 so it goes to a new phone with your other
     * settings (a name with "server" in it is never put in a settings file); "server" is what 0.20.0 and before kept.
     */
    fun toServer(c: Context) = prefs(c).let { it.getBoolean(TO_CONNECT, it.getBoolean("server", true)) }
    fun setToServer(c: Context, on: Boolean) = prefs(c).edit().putBoolean(TO_CONNECT, on).remove("server").apply()
    fun daily(c: Context) = prefs(c).getBoolean("daily", false)
    fun setDaily(c: Context, on: Boolean) = prefs(c).edit().putBoolean("daily", on).apply()
    fun last(c: Context) = prefs(c).getLong("last", 0)
    fun lastProblem(c: Context): String? = prefs(c).getString("problem", null)

    fun maybeDaily(c: Context) {
        if (daily(c) && System.currentTimeMillis() - last(c) > DAY) backUp(c, null)
    }

    fun backUp(context: Context, done: ((String?) -> Unit)?) {
        val app = context.applicationContext
        if (!running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                val bytes = TodoStore.get(app).exportJson().toByteArray()
                val name = "plenty-to-do-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json"
                var saved = false
                // locked with the backup password, if one is set (Your data, Password for backups): the copy in
                // the folder and the one on the server alike (the server's used to go unlocked)
                val (locked, lockedName) = org.plentysoftware.share.PlentyBackupLock.apply(app, bytes, name)
                folder(app)?.let { tree ->
                    val dir = DocumentFile.fromTreeUri(app, tree) ?: throw IllegalStateException(app.getString(R.string.tb_folder_gone))
                    val file = dir.createFile(if (lockedName != name) "application/octet-stream" else "application/json", lockedName) ?: throw IllegalStateException(app.getString(R.string.tb_folder_gone))
                    app.contentResolver.openOutputStream(file.uri)!!.use { it.write(locked) }
                    dir.listFiles().filter { it.name?.startsWith("plenty-to-do-") == true }.sortedByDescending { it.name }.drop(KEEP).forEach {
                        try {
                            DocumentsContract.deleteDocument(app.contentResolver, it.uri)
                        } catch (_: Exception) {
                        }
                    }
                    saved = true
                }
                if (toServer(app) && Connect.client(app).isJoined) {
                    Connect.client(app).upload("/api/v1/backups?app=todo&name=" + Uri.encode(lockedName), locked, if (lockedName != name) "application/octet-stream" else "application/json")
                    saved = true
                }
                if (!saved) app.getString(R.string.tb_nowhere) else null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            prefs(app).edit().putString("problem", problem).apply { if (problem == null) putLong("last", System.currentTimeMillis()) }.apply()
            done?.invoke(problem)
        }
    }

    /** Puts back the lists and to-dos from a backup file. Returns a problem, or null when it worked. */
    fun restore(context: Context, uri: Uri): String? = try {
        val text = org.plentysoftware.share.PlentyProtect.openInput(context, uri).use { it.readBytes().toString(Charsets.UTF_8) }
        TodoStore.get(context).importJson(text)
        TodoReminders.schedule(context)
        null
    } catch (e: Exception) {
        context.getString(R.string.tb_not_backup)
    }
}
