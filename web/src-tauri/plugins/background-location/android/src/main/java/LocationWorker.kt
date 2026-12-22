package com.lucasmace.backgroundlocation

import android.annotation.SuppressLint
import android.content.Context
import android.util.Log
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import kotlinx.coroutines.tasks.await
import java.net.HttpURLConnection
import java.net.URL

// The job Android runs every ~15 minutes: read the location, POST it to /api/location.
class LocationWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    @SuppressLint("MissingPermission") // We check with Permissions.hasBackground first.
    override suspend fun doWork(): Result {
        // Not set up, or sharing was turned off, or no permission: quietly do nothing.
        val token = Prefs.token(applicationContext) ?: return Result.success()
        val apiUrl = Prefs.apiUrl(applicationContext) ?: return Result.success()
        if (!Permissions.hasBackground(applicationContext)) return Result.success()

        return try {
            val client = LocationServices.getFusedLocationProviderClient(applicationContext)
            // "Balanced" uses Wi-Fi and cell towers more than GPS: accurate to about a
            // street, and much kinder to the battery.
            val location = client.getCurrentLocation(Priority.PRIORITY_BALANCED_POWER_ACCURACY, null).await()
                ?: return Result.success() // No reading available right now; try next time.

            val body = """{"latitude":${location.latitude},"longitude":${location.longitude},"accuracy_m":${location.accuracy}}"""
            val status = post("$apiUrl/api/location", token, body)
            Log.i(TAG, "Sent location, server replied $status")
            // Server trouble (5xx): ask WorkManager to retry soon. Anything else: done.
            if (status >= 500) Result.retry() else Result.success()
        } catch (error: Exception) {
            Log.w(TAG, "Could not send location", error)
            Result.retry()
        }
    }

    // A plain HTTP POST with JSON, using Android's built-in HttpURLConnection.
    private fun post(url: String, token: String, body: String): Int {
        val connection = URL(url).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = "POST"
            connection.setRequestProperty("Content-Type", "application/json")
            connection.setRequestProperty("Authorization", "Bearer $token")
            connection.connectTimeout = 15_000
            connection.readTimeout = 15_000
            connection.doOutput = true
            connection.outputStream.use { it.write(body.toByteArray()) }
            return connection.responseCode
        } finally {
            connection.disconnect()
        }
    }

    companion object {
        const val TAG = "BackgroundLocation"
    }
}
