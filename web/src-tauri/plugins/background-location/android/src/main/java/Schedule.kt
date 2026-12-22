package com.lucasmace.backgroundlocation

import android.content.Context
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import java.util.concurrent.TimeUnit

// Asks Android's WorkManager to run BackgroundWorker every 15 minutes (the shortest
// interval Android allows) while location sharing or alerts are on, and cancels it
// when both are off. WorkManager remembers this across app closes and reboots.
object Schedule {
    private const val NAME = "household-background"
    private const val OLD_NAME = "background-location" // app 0.1.x's job, before alerts

    // Only run when there's an internet connection, since the job talks to the server.
    private val online = Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build()

    /** Matches the schedule to the switches. `runNow` also runs the job once right away. */
    fun update(context: Context, runNow: Boolean) {
        val workManager = WorkManager.getInstance(context)
        workManager.cancelUniqueWork(OLD_NAME)
        if (!Prefs.locationOn(context) && !Prefs.alertsOn(context)) {
            workManager.cancelUniqueWork(NAME)
            return
        }
        val every15Minutes = PeriodicWorkRequestBuilder<BackgroundWorker>(15, TimeUnit.MINUTES)
            .setConstraints(online)
            .build()
        // "Unique" + UPDATE: calling this again keeps one schedule, and its timing.
        workManager.enqueueUniquePeriodicWork(NAME, ExistingPeriodicWorkPolicy.UPDATE, every15Minutes)
        if (runNow) {
            workManager.enqueue(OneTimeWorkRequestBuilder<BackgroundWorker>().setConstraints(online).build())
        }
    }
}
