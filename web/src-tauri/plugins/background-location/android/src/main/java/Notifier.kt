package com.lucasmace.backgroundlocation

import android.Manifest.permission.POST_NOTIFICATIONS
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat

// Shows one activity alert. They get their own "Household activity" category (channel)
// in Android settings, so they can be silenced without silencing chore reminders.
object Notifier {
    private const val CHANNEL = "household-activity"

    fun show(context: Context, eventId: Int, message: String) {
        // Since Android 13 the user must allow notifications (the Settings page asks).
        if (Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(context, POST_NOTIFICATIONS) != PERMISSION_GRANTED) return

        if (Build.VERSION.SDK_INT >= 26) { // Channels exist since Android 8; creating twice is harmless.
            val channel = NotificationChannel(CHANNEL, "Household activity", NotificationManager.IMPORTANCE_DEFAULT)
            context.getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        }

        // Tapping the notification opens the app.
        val launch = context.packageManager.getLaunchIntentForPackage(context.packageName)
        val tap = launch?.let { PendingIntent.getActivity(context, 0, it, PendingIntent.FLAG_IMMUTABLE) }

        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_stat_household_activity)
            .setContentTitle("RM")
            .setContentText(message)
            .setStyle(NotificationCompat.BigTextStyle().bigText(message)) // long messages wrap
            .setContentIntent(tap)
            .setAutoCancel(true)
            .build()
        // A fixed id per event (well away from the chore reminders' 2000s and 3000s),
        // so showing the same event twice replaces it instead of duplicating it.
        NotificationManagerCompat.from(context).notify(100_000 + eventId, notification)
    }
}
