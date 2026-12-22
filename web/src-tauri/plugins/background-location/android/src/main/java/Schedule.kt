package com.lucasmace.backgroundlocation

import android.content.Context
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import java.util.concurrent.TimeUnit

// Asks Android's WorkManager to run LocationWorker every 15 minutes (the shortest
// interval Android allows). WorkManager remembers this across app closes and reboots.
object Schedule {
    private const val NAME = "background-location"

    // Only run when there's an internet connection, since the job sends data.
    private val online = Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build()

    fun start(context: Context) {
        val workManager = WorkManager.getInstance(context)
        val every15Minutes = PeriodicWorkRequestBuilder<LocationWorker>(15, TimeUnit.MINUTES)
            .setConstraints(online)
            .build()
        // "Unique" + UPDATE: turning sharing on twice doesn't create two schedules.
        workManager.enqueueUniquePeriodicWork(NAME, ExistingPeriodicWorkPolicy.UPDATE, every15Minutes)
        // Also send one right away instead of waiting for the first 15 minutes.
        workManager.enqueue(OneTimeWorkRequestBuilder<LocationWorker>().setConstraints(online).build())
    }

    fun stop(context: Context) {
        WorkManager.getInstance(context).cancelUniqueWork(NAME)
    }
}
