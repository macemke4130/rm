package com.lucasmace.backgroundlocation

import java.net.HttpURLConnection
import java.net.URL

// A small HTTP helper using Android's built-in HttpURLConnection (no extra library).
object Http {
    /** Sends a request with the login token; returns the status code and response text. */
    fun request(method: String, url: String, token: String, body: String? = null): Pair<Int, String> {
        val connection = URL(url).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = method
            connection.setRequestProperty("Authorization", "Bearer $token")
            connection.connectTimeout = 15_000
            connection.readTimeout = 15_000
            if (body != null) {
                connection.setRequestProperty("Content-Type", "application/json")
                connection.doOutput = true
                connection.outputStream.use { it.write(body.toByteArray()) }
            }
            val status = connection.responseCode
            // Error responses come from errorStream instead of inputStream.
            val stream = if (status < 400) connection.inputStream else connection.errorStream
            val text = stream?.bufferedReader()?.use { it.readText() } ?: ""
            return Pair(status, text)
        } finally {
            connection.disconnect()
        }
    }
}
