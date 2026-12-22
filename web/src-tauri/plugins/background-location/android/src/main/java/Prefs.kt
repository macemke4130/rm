package com.lucasmace.backgroundlocation

import android.content.Context

// Saves the login token, server address and switches on the phone. The background job
// runs without the app's web page, so it can't use the page's login: it reads them here.
// SharedPreferences is private to this app; other apps can't read it.
object Prefs {
    private fun prefs(context: Context) =
        context.getSharedPreferences("background_location", Context.MODE_PRIVATE)

    fun saveLogin(context: Context, token: String, apiUrl: String) =
        prefs(context).edit().putString("token", token).putString("apiUrl", apiUrl).apply()

    fun clear(context: Context) = prefs(context).edit().clear().apply()

    fun token(context: Context): String? = prefs(context).getString("token", null)

    fun apiUrl(context: Context): String? = prefs(context).getString("apiUrl", null)

    // "Share my location in the background". (Before alerts existed, a saved token
    // meant sharing was on, hence that default for phones set up back then.)
    fun locationOn(context: Context) = prefs(context).getBoolean("locationOn", token(context) != null)

    fun setLocationOn(context: Context, on: Boolean) =
        prefs(context).edit().putBoolean("locationOn", on).apply()

    // Activity alerts ("Risa added Milk to the shopping list").
    fun alertsOn(context: Context) = prefs(context).getBoolean("alertsOn", false)

    fun setAlertsOn(context: Context, on: Boolean) =
        prefs(context).edit().putBoolean("alertsOn", on).apply()

    // The newest event this phone has seen; -1 means "never checked".
    fun lastEventId(context: Context) = prefs(context).getInt("lastEventId", -1)

    fun setLastEventId(context: Context, id: Int) =
        prefs(context).edit().putInt("lastEventId", id).apply()
}
