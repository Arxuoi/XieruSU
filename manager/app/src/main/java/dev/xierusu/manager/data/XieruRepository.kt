// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.data

import android.os.Build
import dev.xierusu.manager.model.AuditLog
import dev.xierusu.manager.model.CompatibilityChecker
import dev.xierusu.manager.model.FrameworkStatus
import dev.xierusu.manager.model.InstalledApp
import dev.xierusu.manager.model.ModuleInfo
import dev.xierusu.manager.model.RootPolicy
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject

interface XieruRepository {
    suspend fun status(): FrameworkStatus
    suspend fun installedApps(): List<InstalledApp>
    suspend fun setPolicy(uid: Int, policy: RootPolicy)
    suspend fun modules(): List<ModuleInfo>
    suspend fun logs(limit: Int = 200): List<AuditLog>
    suspend fun clearLogs()
}

class DefaultXieruRepository(
    private val daemon: DaemonClient,
    private val appCatalog: AppCatalog,
) : XieruRepository {
    override suspend fun status(): FrameworkStatus {
        val response = daemon.request(DaemonRequest(command = "status")).requireSuccess()
        val data = response.data
        val kernelRelease = System.getProperty("os.version").orEmpty().ifBlank { "unknown" }
        val architecture = System.getProperty("os.arch").orEmpty()
        val compatibility = CompatibilityChecker.check(architecture, kernelRelease)
        return FrameworkStatus(
            active = data.optBoolean("active", false),
            daemonRunning = data.optBoolean("daemon_running", true),
            daemonVersion = data.optString("daemon_version", "unknown"),
            kernelComponentVersion = data.optString("kernel_version", "unknown"),
            kernelAbi = data.optInt("kernel_abi", 0),
            protocolVersion = data.optInt("protocol", 0),
            allowCount = data.optInt("allow_count", 0),
            denyCount = data.optInt("deny_count", 0),
            deviceModel = "${Build.MANUFACTURER} ${Build.MODEL}".trim(),
            androidVersion = "Android ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT})",
            systemKernelVersion = kernelRelease,
            gkiCompatible = compatibility.compatible,
            compatibilityReason = compatibility.reason,
        )
    }

    override suspend fun installedApps(): List<InstalledApp> = withContext(Dispatchers.IO) {
        val policies = runCatching { loadPolicies() }.getOrDefault(emptyMap())
        appCatalog.installedApps(policies)
    }

    override suspend fun setPolicy(uid: Int, policy: RootPolicy) {
        val command = when (policy) {
            RootPolicy.ALLOW -> "allow_uid"
            RootPolicy.DENY -> "deny_uid"
            RootPolicy.ASK -> "revoke_uid"
        }
        daemon.request(DaemonRequest(command = command, uid = uid)).requireSuccess()
    }

    override suspend fun modules(): List<ModuleInfo> = emptyList()

    override suspend fun logs(limit: Int): List<AuditLog> {
        val response = daemon.request(
            DaemonRequest(
                command = "logs",
                params = JSONObject().put("limit", limit.coerceIn(1, 500)),
            ),
        ).requireSuccess()
        val events = response.data.optJSONArray("events") ?: return emptyList()
        return buildList {
            for (index in 0 until events.length()) {
                val event = events.optJSONObject(index) ?: continue
                add(
                    AuditLog(
                        timestampUnix = event.optLong("timestamp_unix", 0),
                        actorUid = event.optInt("actor_uid", -1),
                        command = event.optString("command", "unknown"),
                        targetUid = if (event.has("target_uid") && !event.isNull("target_uid")) {
                            event.optInt("target_uid")
                        } else {
                            null
                        },
                        success = event.optBoolean("success", false),
                        code = event.optInt("code", -1),
                        message = event.optString("message", ""),
                    ),
                )
            }
        }.asReversed()
    }

    override suspend fun clearLogs() {
        daemon.request(DaemonRequest(command = "clear_logs")).requireSuccess()
    }

    private suspend fun loadPolicies(): Map<Int, RootPolicy> {
        val response = daemon.request(DaemonRequest(command = "list")).requireSuccess()
        val records = response.data.optJSONArray("policies") ?: return emptyMap()
        return buildMap {
            for (index in 0 until records.length()) {
                val record = records.optJSONObject(index) ?: continue
                val uid = record.optInt("uid", -1)
                if (uid < 0) continue
                val policy = when (record.optString("decision")) {
                    "allow" -> RootPolicy.ALLOW
                    "deny" -> RootPolicy.DENY
                    else -> RootPolicy.ASK
                }
                put(uid, policy)
            }
        }
    }

    private fun DaemonResponse.requireSuccess(): DaemonResponse {
        if (!success) throw DaemonException(code, message)
        return this
    }
}

