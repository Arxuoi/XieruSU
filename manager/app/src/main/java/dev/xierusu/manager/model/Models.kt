// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.model

import android.graphics.drawable.Drawable

enum class RootPolicy {
    ALLOW,
    ASK,
    DENY,
}

data class FrameworkStatus(
    val active: Boolean,
    val daemonRunning: Boolean,
    val daemonVersion: String,
    val kernelComponentVersion: String,
    val kernelAbi: Int,
    val protocolVersion: Int,
    val allowCount: Int,
    val denyCount: Int,
    val deviceModel: String,
    val androidVersion: String,
    val systemKernelVersion: String,
    val gkiCompatible: Boolean,
    val compatibilityReason: String,
)

data class InstalledApp(
    val name: String,
    val packageName: String,
    val uid: Int,
    val isSystem: Boolean,
    val icon: Drawable?,
    val policy: RootPolicy,
)

data class ModuleInfo(
    val id: String,
    val name: String,
    val version: String,
    val author: String,
    val description: String,
    val enabled: Boolean,
)

data class AuditLog(
    val timestampUnix: Long,
    val actorUid: Int,
    val command: String,
    val targetUid: Int?,
    val success: Boolean,
    val code: Int,
    val message: String,
)

data class ManagerSettings(
    val debugLogging: Boolean = false,
    val showSystemApps: Boolean = false,
    val safeMode: Boolean = true,
    val startDaemonAutomatically: Boolean = true,
)

data class CompatibilityResult(
    val compatible: Boolean,
    val reason: String,
)

object CompatibilityChecker {
    private val kernelPattern = Regex("^(\\d+)\\.(\\d+)")

    fun check(architecture: String, kernelRelease: String): CompatibilityResult {
        if (architecture !in setOf("aarch64", "arm64-v8a")) {
            return CompatibilityResult(false, "Requires Android ARM64")
        }
        val match = kernelPattern.find(kernelRelease)
            ?: return CompatibilityResult(false, "Kernel version could not be parsed")
        val major = match.groupValues[1].toIntOrNull() ?: 0
        val minor = match.groupValues[2].toIntOrNull() ?: 0
        val supported = major > 5 || (major == 5 && minor >= 10)
        return if (supported) {
            CompatibilityResult(true, "ARM64 kernel 5.10+; verify GKI config on-device")
        } else {
            CompatibilityResult(false, "Requires Linux kernel 5.10 or newer")
        }
    }
}

object AppFilter {
    fun apply(
        apps: List<InstalledApp>,
        query: String,
        showSystem: Boolean,
        showUser: Boolean,
    ): List<InstalledApp> {
        val needle = query.trim().lowercase()
        return apps.filter { app ->
            val typeMatches = (app.isSystem && showSystem) || (!app.isSystem && showUser)
            val textMatches = needle.isEmpty() ||
                app.name.lowercase().contains(needle) ||
                app.packageName.lowercase().contains(needle) ||
                app.uid.toString().contains(needle)
            typeMatches && textMatches
        }
    }
}

