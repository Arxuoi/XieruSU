// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.xierusu.manager.BuildConfig
import dev.xierusu.manager.ui.InfoCard
import dev.xierusu.manager.ui.InfoRow
import dev.xierusu.manager.ui.SettingToggle
import dev.xierusu.manager.viewmodel.ManagerUiState

@Composable
fun SettingsScreen(
    state: ManagerUiState,
    onDebugLogging: (Boolean) -> Unit,
    onShowSystemApps: (Boolean) -> Unit,
    onSafeMode: (Boolean) -> Unit,
    onStartDaemon: (Boolean) -> Unit,
    onCheckCompatibility: () -> Unit,
    contentPadding: androidx.compose.foundation.layout.PaddingValues,
) {
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = contentPadding,
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Text(
                "Settings",
                modifier = Modifier.padding(horizontal = 18.dp, vertical = 14.dp),
                style = MaterialTheme.typography.headlineSmall,
            )
        }
        item {
            InfoCard("Behavior", Modifier.padding(horizontal = 18.dp)) {
                SettingToggle(
                    title = "Debug logging",
                    description = "Request additional daemon diagnostics",
                    checked = state.settings.debugLogging,
                    onCheckedChange = onDebugLogging,
                )
                SettingToggle(
                    title = "Show system apps",
                    description = "Include preinstalled packages in Superuser",
                    checked = state.settings.showSystemApps,
                    onCheckedChange = onShowSystemApps,
                )
                SettingToggle(
                    title = "Safe mode",
                    description = "Keep module and boot mutations disabled",
                    checked = state.settings.safeMode,
                    onCheckedChange = onSafeMode,
                )
                SettingToggle(
                    title = "Start daemon automatically",
                    description = "Boot integration preference for a future installer",
                    checked = state.settings.startDaemonAutomatically,
                    onCheckedChange = onStartDaemon,
                )
            }
        }
        item {
            InfoCard("Compatibility", Modifier.padding(horizontal = 18.dp)) {
                Text(
                    state.status?.compatibilityReason ?: "Status has not been queried.",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Button(onClick = onCheckCompatibility) { Text("Check compatibility") }
            }
        }
        item {
            InfoCard("About XieruSU", Modifier.padding(horizontal = 18.dp)) {
                InfoRow("Manager", BuildConfig.VERSION_NAME)
                InfoRow("Package", BuildConfig.APPLICATION_ID)
                InfoRow("Protocol", BuildConfig.IPC_VERSION.toString())
                Text(
                    "Experimental, transparent kernel policy manager. No stealth, root hiding, or banking bypass features.",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}

