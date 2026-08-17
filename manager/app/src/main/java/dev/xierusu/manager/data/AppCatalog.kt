// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.data

import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.os.Build
import dev.xierusu.manager.model.InstalledApp
import dev.xierusu.manager.model.RootPolicy

class AppCatalog(private val context: Context) {
    @Suppress("DEPRECATION")
    fun installedApps(policies: Map<Int, RootPolicy>): List<InstalledApp> {
        val packageManager = context.packageManager
        val applications = if (Build.VERSION.SDK_INT >= 33) {
            packageManager.getInstalledApplications(
                PackageManager.ApplicationInfoFlags.of(PackageManager.GET_META_DATA.toLong()),
            )
        } else {
            packageManager.getInstalledApplications(PackageManager.GET_META_DATA)
        }
        return applications.map { info ->
            InstalledApp(
                name = info.loadLabel(packageManager).toString(),
                packageName = info.packageName,
                uid = info.uid,
                isSystem = info.flags and ApplicationInfo.FLAG_SYSTEM != 0,
                icon = runCatching { info.loadIcon(packageManager) }.getOrNull(),
                policy = policies[info.uid] ?: RootPolicy.ASK,
            )
        }.sortedBy { it.name.lowercase() }
    }
}

