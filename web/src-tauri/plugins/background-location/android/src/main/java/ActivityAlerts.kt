package com.lucasmace.backgroundlocation

import android.content.Context
import android.util.Log
import org.json.JSONObject

// Asks the server what the other person did since the last check (GET /api/events)
// and shows each thing as a notification: "Risa added Milk to the shopping list".
object ActivityAlerts {
    /** Returns false if it should be retried soon. */
    fun check(context: Context, apiUrl: String, token: String): Boolean = try {
        // The first check has no `after`: the server then only says where things stand,
        // so a newly set-up phone doesn't announce a week of old history.
        val last = Prefs.lastEventId(context)
        val url = if (last >= 0) "$apiUrl/api/events?after=$last" else "$apiUrl/api/events"
        val (status, text) = Http.request("GET", url, token)
        if (status != 200) {
            Log.w(BackgroundWorker.TAG, "Events check: server replied $status")
            status < 500
        } else {
            val reply = JSONObject(text)
            val events = reply.getJSONArray("events")
            for (i in 0 until events.length()) {
                val event = events.getJSONObject(i)
                Notifier.show(context, event.getInt("id"), event.getString("message"))
            }
            Prefs.setLastEventId(context, reply.getInt("latest_id"))
            Log.i(BackgroundWorker.TAG, "Events check: ${events.length()} new")
            true
        }
    } catch (error: Exception) {
        Log.w(BackgroundWorker.TAG, "Could not check events", error)
        false
    }
}
