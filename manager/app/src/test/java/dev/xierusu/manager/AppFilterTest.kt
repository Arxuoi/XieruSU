// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager

import dev.xierusu.manager.model.AppFilter
import dev.xierusu.manager.model.InstalledApp
import dev.xierusu.manager.model.RootPolicy
import org.junit.Assert.assertEquals
import org.junit.Test

class AppFilterTest {
    private val apps = listOf(
        InstalledApp("Camera", "com.android.camera", 1000, true, null, RootPolicy.ASK),
        InstalledApp("Notes", "dev.example.notes", 10234, false, null, RootPolicy.ALLOW),
    )

    @Test
    fun hidesSystemAppsByDefault() {
        val result = AppFilter.apply(apps, "", showSystem = false, showUser = true)
        assertEquals(listOf("Notes"), result.map { it.name })
    }

    @Test
    fun searchesPackageAndUid() {
        assertEquals(1, AppFilter.apply(apps, "camera", true, true).size)
        assertEquals(1, AppFilter.apply(apps, "10234", true, true).size)
    }
}

