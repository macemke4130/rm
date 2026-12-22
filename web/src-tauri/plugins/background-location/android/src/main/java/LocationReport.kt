package com.lucasmace.backgroundlocation

import android.annotation.SuppressLint
import android.content.Context
import android.util.Log
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import kotlinx.coroutines.tasks.await

// Reads the location and POSTs it to /api/location.
object LocationReport {
    /** Returns false if it should be retried soon. */
    @SuppressLint("MissingPermission") // BackgroundWorker checks Permissions.hasBackground first.
    suspend fun send(context: Context, apiUrl: String, token: String): Boolean = try {
        val client = LocationServices.getFusedLocationProviderClient(context)
        // "Balanced" uses Wi-Fi and cell towers more than GPS: accurate to about a
        // street, and much kinder to the battery.
        val location = client.getCurrentLocation(Priority.PRIORITY_BALANCED_POWER_ACCURACY, null).await()
        if (location == null) {
            true // No reading available right now; try at the next run.
        } else {
            val body = """{"latitude":${location.latitude},"longitude":${location.longitude},"accuracy_m":${location.accuracy}}"""
            val (status, _) = Http.request("POST", "$apiUrl/api/location", token, body)
            Log.i(BackgroundWorker.TAG, "Sent location, server replied $status")
            status < 500 // Server trouble (5xx): retry. Anything else: done.
        }
    } catch (error: Exception) {
        Log.w(BackgroundWorker.TAG, "Could not send location", error)
        false
    }
}
