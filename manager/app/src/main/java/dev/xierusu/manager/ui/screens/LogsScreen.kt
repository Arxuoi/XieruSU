// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.ui.screens

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Download
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import dev.xierusu.manager.model.AuditLog
import dev.xierusu.manager.viewmodel.ManagerUiState
import java.text.DateFormat
import java.util.Date

@Composable
fun LogsScreen(
    state: ManagerUiState,
    onClear: () -> Unit,
    contentPadding: androidx.compose.foundation.layout.PaddingValues,
) {
    val context = LocalContext.current
    val exportText = remember(state.logs) { formatLogs(state.logs) }
    val exportLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("text/plain"),
    ) { uri ->
        if (uri != null) {
            context.contentResolver.openOutputStream(uri)?.bufferedWriter(Charsets.UTF_8)?.use {
                it.write(exportText)
            }
        }
    }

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
                Text("Audit logs", style = MaterialTheme.typography.headlineSmall)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = onClear) {
                        Icon(Icons.Default.Delete, contentDescription = null)
                        Text(" Clear")
                    }
                    OutlinedButton(onClick = { copyLogs(context, exportText) }) {
                        Icon(Icons.Default.ContentCopy, contentDescription = null)
                        Text(" Copy")
                    }
                    OutlinedButton(
                        onClick = { exportLauncher.launch("xierusu-audit.txt") },
                    ) {
                        Icon(Icons.Default.Download, contentDescription = null)
                        Text(" Export")
                    }
                }
                Text(
                    "${state.logs.size} recent events",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }

        if (state.logs.isEmpty()) {
            item {
                Card(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp),
                ) {
                    Text(
                        "No audit events received from xierusd.",
                        modifier = Modifier.padding(20.dp),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }

        itemsIndexed(
            items = state.logs,
            key = { index, log ->
                "$index-${log.timestampUnix}-${log.command}-${log.targetUid}"
            },
        ) { _, log ->
            LogCard(log, Modifier.padding(horizontal = 16.dp))
        }
    }
}

@Composable
private fun LogCard(log: AuditLog, modifier: Modifier = Modifier) {
    Card(modifier = modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Text(log.command, style = MaterialTheme.typography.titleSmall)
            Text(
                log.message,
                color = if (log.success) {
                    MaterialTheme.colorScheme.onSurfaceVariant
                } else {
                    MaterialTheme.colorScheme.error
                },
            )
            Text(
                buildString {
                    append(formatTimestamp(log.timestampUnix))
                    append(" · actor ")
                    append(log.actorUid)
                    log.targetUid?.let { append(" · UID $it") }
                    append(" · code ")
                    append(log.code)
                },
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.labelSmall,
            )
        }
    }
}

private fun copyLogs(context: Context, text: String) {
    val clipboard = context.getSystemService(ClipboardManager::class.java)
    clipboard.setPrimaryClip(ClipData.newPlainText("XieruSU audit log", text))
}

private fun formatLogs(logs: List<AuditLog>): String = buildString {
    appendLine("XieruSU audit export")
    logs.forEach { log ->
        append(formatTimestamp(log.timestampUnix))
        append(" actor=")
        append(log.actorUid)
        append(" command=")
        append(log.command)
        log.targetUid?.let { append(" target_uid=$it") }
        append(" success=")
        append(log.success)
        append(" code=")
        append(log.code)
        append(" message=")
        appendLine(log.message.replace('\n', ' '))
    }
}

private fun formatTimestamp(seconds: Long): String =
    DateFormat.getDateTimeInstance(DateFormat.SHORT, DateFormat.MEDIUM).format(Date(seconds * 1_000))
