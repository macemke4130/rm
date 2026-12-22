package com.lucasmace.backgroundlocation

import android.Manifest.permission.ACCESS_BACKGROUND_LOCATION
import android.Manifest.permission.ACCESS_COARSE_LOCATION
import android.Manifest.permission.ACCESS_FINE_LOCATION
import android.content.Context
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.os.Build
import androidx.core.content.ContextCompat

// Answers "has the user allowed location?" and "...even when the app is closed?"
object Permissions {
    fun hasLocation(context: Context) =
        granted(context, ACCESS_FINE_LOCATION) || granted(context, ACCESS_COARSE_LOCATION)

    // "Allow all the time". Before Android 10 (API 29) there was no separate setting.
    fun hasBackground(context: Context) =
        if (Build.VERSION.SDK_INT >= 29) granted(context, ACCESS_BACKGROUND_LOCATION)
        else hasLocation(context)

    private fun granted(context: Context, permission: String) =
        ContextCompat.checkSelfPermission(context, permission) == PERMISSION_GRANTED
}
