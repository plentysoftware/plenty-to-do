package family.plenty.todo

import android.content.Context
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import family.plenty.connect.Connect
import kotlinx.coroutines.suspendCancellableCoroutine
import java.util.concurrent.TimeUnit
import kotlin.coroutines.resume

/** Keeps lists in step in the background (every 15 minutes or so, when there's a network), so changes and new lists can be shown. */
class TodoWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result {
        if (!Connect.client(applicationContext).isJoined) return Result.success()
        val problem = suspendCancellableCoroutine { c -> TodoSync.maybeSync(applicationContext, force = true) { c.resume(it) } }
        TodoReminders.schedule(applicationContext)
        return if (problem == null) Result.success() else Result.retry()
    }

    companion object {
        fun schedule(context: Context) {
            val wm = WorkManager.getInstance(context)
            if (!Connect.client(context).isJoined) {
                wm.cancelUniqueWork("sync")
                return
            }
            val request = PeriodicWorkRequestBuilder<TodoWorker>(15, TimeUnit.MINUTES)
                .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
                .build()
            wm.enqueueUniquePeriodicWork("sync", ExistingPeriodicWorkPolicy.KEEP, request)
        }
    }
}
