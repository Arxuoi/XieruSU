// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.data

import android.content.Context
import androidx.core.content.edit
import dev.xierusu.manager.model.ManagerSettings
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class SettingsStore(context: Context) {
    private val preferences = context.getSharedPreferences("manager-settings", Context.MODE_PRIVATE)
    private val mutableSettings = MutableStateFlow(read())

    val settings: StateFlow<ManagerSettings> = mutableSettings.asStateFlow()

    @Synchronized
    fun update(transform: (ManagerSettings) -> ManagerSettings) {
        val updated = transform(mutableSettings.value)
        preferences.edit {
            putBoolean(KEY_DEBUG_LOGGING, updated.debugLogging)
            putBoolean(KEY_SHOW_SYSTEM_APPS, updated.showSystemApps)
            putBoolean(KEY_SAFE_MODE, updated.safeMode)
            putBoolean(KEY_START_DAEMON, updated.startDaemonAutomatically)
        }
        mutableSettings.value = updated
    }

    private fun read(): ManagerSettings = ManagerSettings(
        debugLogging = preferences.getBoolean(KEY_DEBUG_LOGGING, false),
        showSystemApps = preferences.getBoolean(KEY_SHOW_SYSTEM_APPS, false),
        safeMode = preferences.getBoolean(KEY_SAFE_MODE, true),
        startDaemonAutomatically = preferences.getBoolean(KEY_START_DAEMON, true),
    )

    private companion object {
        const val KEY_DEBUG_LOGGING = "debug_logging"
        const val KEY_SHOW_SYSTEM_APPS = "show_system_apps"
        const val KEY_SAFE_MODE = "safe_mode"
        const val KEY_START_DAEMON = "start_daemon"
    }
}
