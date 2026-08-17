// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.viewmodel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.CreationExtras
import dev.xierusu.manager.data.SettingsStore
import dev.xierusu.manager.data.XieruRepository
import dev.xierusu.manager.model.AppFilter
import dev.xierusu.manager.model.AuditLog
import dev.xierusu.manager.model.FrameworkStatus
import dev.xierusu.manager.model.InstalledApp
import dev.xierusu.manager.model.ManagerSettings
import dev.xierusu.manager.model.ModuleInfo
import dev.xierusu.manager.model.RootPolicy
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.joinAll
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class ManagerUiState(
    val loading: Boolean = true,
    val status: FrameworkStatus? = null,
    val statusError: String? = null,
    val apps: List<InstalledApp> = emptyList(),
    val modules: List<ModuleInfo> = emptyList(),
    val logs: List<AuditLog> = emptyList(),
    val settings: ManagerSettings = ManagerSettings(),
    val searchQuery: String = "",
    val showSystemApps: Boolean = false,
    val showUserApps: Boolean = true,
    val message: String? = null,
) {
    val filteredApps: List<InstalledApp>
        get() = AppFilter.apply(apps, searchQuery, showSystemApps, showUserApps)
}

class ManagerViewModel(
    private val repository: XieruRepository,
    private val settingsStore: SettingsStore,
) : ViewModel() {
    private val mutableState = MutableStateFlow(
        ManagerUiState(
            settings = settingsStore.settings.value,
            showSystemApps = settingsStore.settings.value.showSystemApps,
        ),
    )
    val state: StateFlow<ManagerUiState> = mutableState.asStateFlow()

    init {
        viewModelScope.launch {
            settingsStore.settings.collect { settings ->
                mutableState.update {
                    it.copy(settings = settings, showSystemApps = settings.showSystemApps)
                }
            }
        }
        refreshAll()
    }

    fun refreshAll() {
        viewModelScope.launch {
            mutableState.update { it.copy(loading = true) }
            coroutineScope {
                val status = async { runCatching { repository.status() } }
                val apps = async { runCatching { repository.installedApps() } }
                val modules = async { runCatching { repository.modules() } }
                val logs = async { runCatching { repository.logs() } }
                joinAll(status, apps, modules, logs)
                val statusResult = status.await()
                val appsResult = apps.await()
                val modulesResult = modules.await()
                val logsResult = logs.await()
                mutableState.update { current ->
                    current.copy(
                        loading = false,
                        status = statusResult.getOrNull(),
                        statusError = statusResult.exceptionOrNull()?.friendlyMessage(),
                        apps = appsResult.getOrDefault(current.apps),
                        modules = modulesResult.getOrDefault(current.modules),
                        logs = logsResult.getOrDefault(current.logs),
                    )
                }
            }
        }
    }

    fun setSearchQuery(query: String) {
        mutableState.update { it.copy(searchQuery = query) }
    }

    fun setShowSystemApps(show: Boolean) {
        settingsStore.update { it.copy(showSystemApps = show) }
    }

    fun setShowUserApps(show: Boolean) {
        mutableState.update { it.copy(showUserApps = show) }
    }

    fun setPolicy(app: InstalledApp, policy: RootPolicy) {
        viewModelScope.launch {
            val result = runCatching { repository.setPolicy(app.uid, policy) }
            if (result.isSuccess) {
                mutableState.update { state ->
                    state.copy(
                        apps = state.apps.map { installed ->
                            if (installed.uid == app.uid) installed.copy(policy = policy) else installed
                        },
                        message = "${app.name}: ${policy.name.lowercase()}",
                    )
                }
                refreshStatusAndLogs()
            } else {
                mutableState.update {
                    it.copy(message = result.exceptionOrNull().friendlyMessage())
                }
            }
        }
    }

    fun clearLogs() {
        viewModelScope.launch {
            val result = runCatching { repository.clearLogs() }
            if (result.isSuccess) {
                mutableState.update { it.copy(logs = emptyList(), message = "Audit log cleared") }
                refreshStatusAndLogs()
            } else {
                mutableState.update {
                    it.copy(message = result.exceptionOrNull().friendlyMessage())
                }
            }
        }
    }

    fun updateDebugLogging(enabled: Boolean) {
        settingsStore.update { it.copy(debugLogging = enabled) }
    }

    fun updateSafeMode(enabled: Boolean) {
        settingsStore.update { it.copy(safeMode = enabled) }
    }

    fun updateStartDaemon(enabled: Boolean) {
        settingsStore.update { it.copy(startDaemonAutomatically = enabled) }
    }

    fun checkCompatibility() {
        viewModelScope.launch {
            val result = runCatching { repository.status() }
            mutableState.update {
                it.copy(
                    status = result.getOrNull() ?: it.status,
                    message = result.getOrNull()?.compatibilityReason
                        ?: result.exceptionOrNull().friendlyMessage(),
                )
            }
        }
    }

    fun moduleActionUnavailable() {
        mutableState.update {
            it.copy(message = "Module lifecycle is infrastructure-only in 0.1.0-dev")
        }
    }

    fun consumeMessage() {
        mutableState.update { it.copy(message = null) }
    }

    private fun refreshStatusAndLogs() {
        viewModelScope.launch {
            val status = async { runCatching { repository.status() } }
            val logs = async { runCatching { repository.logs() } }
            val statusResult = status.await()
            val logsResult = logs.await()
            mutableState.update {
                it.copy(
                    status = statusResult.getOrNull() ?: it.status,
                    logs = logsResult.getOrDefault(it.logs),
                )
            }
        }
    }

    class Factory(
        private val repository: XieruRepository,
        private val settingsStore: SettingsStore,
    ) : ViewModelProvider.Factory {
        @Suppress("UNCHECKED_CAST")
        override fun <T : ViewModel> create(modelClass: Class<T>, extras: CreationExtras): T {
            require(modelClass.isAssignableFrom(ManagerViewModel::class.java))
            return ManagerViewModel(repository, settingsStore) as T
        }
    }
}

private fun Throwable?.friendlyMessage(): String =
    this?.message?.takeIf(String::isNotBlank) ?: "XieruSU daemon is unavailable"
