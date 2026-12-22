package com.lucasmace.backgroundlocation

import android.content.Context

// Saves the login token and server address on the phone. The background job runs
// without the app's web page, so it can't use the page's login: it reads them from here.
// SharedPreferences is private to this app; other apps can't read it.
object Prefs {
    private fun prefs(context: Context) =
        context.getSharedPreferences("background_location", Context.MODE_PRIVATE)

    fun save(context: Context, token: String, apiUrl: String) =
        prefs(context).edit().putString("token", token).putString("apiUrl", apiUrl).apply()

    fun clear(context: Context) = prefs(context).edit().clear().apply()

    fun token(context: Context): String? = prefs(context).getString("token", null)

    fun apiUrl(context: Context): String? = prefs(context).getString("apiUrl", null)
}
