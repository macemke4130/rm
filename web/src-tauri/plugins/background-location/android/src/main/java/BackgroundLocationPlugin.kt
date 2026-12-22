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

// The arguments the page sends to "start". Tauri fills these in from the JSON.
@InvokeArg
class StartArgs {
    lateinit var token: String
    lateinit var apiUrl: String
}

// The commands the page can call. Each @Command is reachable from JavaScript as
// invoke("plugin:background-location|<name>").
@TauriPlugin
class BackgroundLocationPlugin(private val activity: Activity) : Plugin(activity) {

    @Command
    fun start(invoke: Invoke) {
        val args = invoke.parseArgs(StartArgs::class.java)
        Prefs.save(activity, args.token, args.apiUrl)
        Schedule.start(activity)
        invoke.resolve(currentStatus())
    }

    @Command
    fun stop(invoke: Invoke) {
        Schedule.stop(activity)
        Prefs.clear(activity)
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

    // What the page gets back: { enabled: true/false, allTheTime: true/false }
    private fun currentStatus() = JSObject().apply {
        put("enabled", Prefs.token(activity) != null)
        put("allTheTime", Permissions.hasBackground(activity))
    }
}
