// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Error
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Security
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.xierusu.manager.ui.InfoCard
import dev.xierusu.manager.ui.InfoRow
import dev.xierusu.manager.viewmodel.ManagerUiState

@Composable
fun HomeScreen(
    state: ManagerUiState,
    onRefresh: () -> Unit,
    contentPadding: androidx.compose.foundation.layout.PaddingValues,
) {
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = contentPadding,
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            Column(
                modifier = Modifier.padding(horizontal = 20.dp, vertical = 16.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        Icons.Default.Security,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                    )
                    Text(
                        text = "  XieruSU",
                        style = MaterialTheme.typography.headlineMedium,
                    )
                }
                Text(
                    "Kernel Root Framework",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }

        item {
            Box(modifier = Modifier.padding(horizontal = 20.dp)) {
                StatusCard(state)
            }
        }

        state.status?.let { status ->
            item {
                InfoCard(
                    title = "Framework",
                    modifier = Modifier.padding(horizontal = 20.dp),
                ) {
                    InfoRow("Kernel core", status.kernelComponentVersion)
                    InfoRow("Daemon", if (status.daemonRunning) "Running" else "Stopped")
                    InfoRow("XieruSU", status.daemonVersion)
                    InfoRow("Protocol", "v${status.protocolVersion} / ABI ${status.kernelAbi}")
                    InfoRow("Policies", "${status.allowCount} allow · ${status.denyCount} deny")
                }
            }
            item {
                InfoCard(
                    title = "Device",
                    modifier = Modifier.padding(horizontal = 20.dp),
                ) {
                    InfoRow("Model", status.deviceModel)
                    InfoRow("Android", status.androidVersion)
                    InfoRow("Kernel", status.systemKernelVersion)
                    InfoRow("GKI", if (status.gkiCompatible) "Compatible candidate" else "Not compatible")
                    Text(
                        status.compatibilityReason,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }

        item {
            Button(
                onClick = onRefresh,
                modifier = Modifier.padding(horizontal = 20.dp),
            ) {
                Icon(Icons.Default.Refresh, contentDescription = null)
                Text("  Refresh status")
            }
        }
    }
}

@Composable
private fun StatusCard(state: ManagerUiState) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.padding(20.dp),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            when {
                state.loading && state.status == null -> CircularProgressIndicator()
                state.status?.active == true -> Icon(
                    Icons.Default.CheckCircle,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.primary,
                )
                else -> Icon(
                    Icons.Default.Error,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.error,
                )
            }
            Column {
                Text("Status", style = MaterialTheme.typography.labelLarge)
                Text(
                    text = when {
                        state.status?.active == true -> "XieruSU Active"
                        state.loading -> "Checking…"
                        else -> "XieruSU Inactive"
                    },
                    style = MaterialTheme.typography.titleLarge,
                )
                state.statusError?.let { error ->
                    Text(
                        error,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
    }
}

