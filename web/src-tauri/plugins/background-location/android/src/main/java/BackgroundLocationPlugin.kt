package com.lucasmace.backgroundlocation

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

// The arguments the page sends to "start" and "watch". Tauri fills these in from the JSON.
@InvokeArg
class LoginArgs {
    lateinit var token: String
    lateinit var apiUrl: String
}

// The commands the page can call. Each @Command is reachable from JavaScript as
// invoke("plugin:background-location|<name>").
@TauriPlugin
class BackgroundLocationPlugin(private val activity: Activity) : Plugin(activity) {

    // Turn on background location sharing.
    @Command
    fun start(invoke: Invoke) {
        saveLogin(invoke)
        Prefs.setLocationOn(activity, true)
        Schedule.update(activity, runNow = true)
        invoke.resolve(currentStatus())
    }

    // Turn off background location sharing (alerts carry on if they're on).
    @Command
    fun stop(invoke: Invoke) {
        Prefs.setLocationOn(activity, false)
        Schedule.update(activity, runNow = false)
        invoke.resolve(currentStatus())
    }

    // Turn on activity alerts. The page calls this on every visit, so it only runs the
    // job right away the first time (to note where things stand).
    @Command
    fun watch(invoke: Invoke) {
        saveLogin(invoke)
        val wasOn = Prefs.alertsOn(activity)
        Prefs.setAlertsOn(activity, true)
        Schedule.update(activity, runNow = !wasOn)
        invoke.resolve(currentStatus())
    }

    // Logging out: stop everything and forget the login.
    @Command
    fun reset(invoke: Invoke) {
        Prefs.clear(activity)
        Schedule.update(activity, runNow = false)
        invoke.resolve(currentStatus())
    }

    @Command
    fun status(invoke: Invoke) {
        invoke.resolve(currentStatus())
    }

    // Opens this app's page in Android Settings. From there:
    // Permissions -> Location -> "Allow all the time".
    @Command
    fun settings(invoke: Invoke) {
        val uri = Uri.fromParts("package", activity.packageName, null)
        activity.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, uri))
        invoke.resolve()
    }

    private fun saveLogin(invoke: Invoke) {
        val args = invoke.parseArgs(LoginArgs::class.java)
        Prefs.saveLogin(activity, args.token, args.apiUrl)
    }

    // What the page gets back: { enabled, allTheTime, alerts } (all true/false).
    // `enabled` means background location sharing, as before alerts existed.
    private fun currentStatus() = JSObject().apply {
        put("enabled", Prefs.locationOn(activity))
        put("allTheTime", Permissions.hasBackground(activity))
        put("alerts", Prefs.alertsOn(activity))
    }
}
