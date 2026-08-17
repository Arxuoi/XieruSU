// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager

import dev.xierusu.manager.model.CompatibilityChecker
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CompatibilityCheckerTest {
    @Test
    fun acceptsArm64Kernel510AndNewer() {
        assertTrue(CompatibilityChecker.check("aarch64", "5.10.198-android12").compatible)
        assertTrue(CompatibilityChecker.check("aarch64", "6.1.75-gki").compatible)
    }

    @Test
    fun rejectsUnsupportedArchitectureAndOldKernel() {
        assertFalse(CompatibilityChecker.check("x86_64", "6.1.0").compatible)
        assertFalse(CompatibilityChecker.check("aarch64", "4.19.0").compatible)
    }
}

