package com.lucasmace.backgroundlocation

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters

// The job Android runs every ~15 minutes, even with the app closed. It does whichever
// tasks are switched on: report the location, and check for the other person's activity.
class BackgroundWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        val context = applicationContext
        // Logged out: quietly do nothing.
        val token = Prefs.token(context) ?: return Result.success()
        val apiUrl = Prefs.apiUrl(context) ?: return Result.success()

        // Each task returns false if it hit a temporary problem (no signal, server down).
        var ok = true
        if (Prefs.locationOn(context) && Permissions.hasBackground(context)) {
            ok = LocationReport.send(context, apiUrl, token) && ok
        }
        if (Prefs.alertsOn(context)) {
            ok = ActivityAlerts.check(context, apiUrl, token) && ok
        }
        // retry() asks WorkManager to try again soon instead of waiting 15 minutes.
        // Repeating is harmless: alerts remember the last event they showed.
        return if (ok) Result.success() else Result.retry()
    }

    companion object {
        // Filter phone logs with: adb logcat -s BackgroundLocation
        const val TAG = "BackgroundLocation"
    }
}
