// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.ui.screens

import android.widget.ImageView
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import dev.xierusu.manager.model.InstalledApp
import dev.xierusu.manager.model.RootPolicy
import dev.xierusu.manager.viewmodel.ManagerUiState

@Composable
fun SuperuserScreen(
    state: ManagerUiState,
    onSearch: (String) -> Unit,
    onShowSystem: (Boolean) -> Unit,
    onShowUser: (Boolean) -> Unit,
    onPolicy: (InstalledApp, RootPolicy) -> Unit,
    contentPadding: androidx.compose.foundation.layout.PaddingValues,
) {
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = contentPadding,
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item {
            Column(
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedTextField(
                    value = state.searchQuery,
                    onValueChange = onSearch,
                    modifier = Modifier.fillMaxWidth(),
                    leadingIcon = { Icon(Icons.Default.Search, contentDescription = null) },
                    label = { Text("Search apps, packages, or UID") },
                    singleLine = true,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(
                        selected = state.showUserApps,
                        onClick = { onShowUser(!state.showUserApps) },
                        label = { Text("User apps") },
                    )
                    FilterChip(
                        selected = state.showSystemApps,
                        onClick = { onShowSystem(!state.showSystemApps) },
                        label = { Text("System apps") },
                    )
                }
                Text(
                    "${state.filteredApps.size} of ${state.apps.size} apps",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }

        items(state.filteredApps, key = { it.packageName }) { app ->
            AppPolicyCard(
                app = app,
                onPolicy = { policy -> onPolicy(app, policy) },
                modifier = Modifier.padding(horizontal = 16.dp),
            )
        }
    }
}

@Composable
private fun AppPolicyCard(
    app: InstalledApp,
    onPolicy: (RootPolicy) -> Unit,
    modifier: Modifier = Modifier,
) {
    Card(modifier = modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AndroidView(
                    factory = { context ->
                        ImageView(context).apply { scaleType = ImageView.ScaleType.FIT_CENTER }
                    },
                    update = { view -> view.setImageDrawable(app.icon) },
                    modifier = Modifier
                        .size(46.dp)
                        .clip(MaterialTheme.shapes.small),
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(app.name, style = MaterialTheme.typography.titleMedium)
                    Text(
                        app.packageName,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.bodySmall,
                    )
                    Text(
                        "UID ${app.uid}${if (app.isSystem) " · System" else ""}",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        style = MaterialTheme.typography.labelSmall,
                    )
                }
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                RootPolicy.entries.forEach { policy ->
                    FilterChip(
                        selected = app.policy == policy,
                        onClick = { onPolicy(policy) },
                        label = { Text(policy.name.lowercase().replaceFirstChar(Char::uppercase)) },
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}
