// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import dev.xierusu.manager.ui.XieruApp
import dev.xierusu.manager.ui.theme.XieruTheme
import dev.xierusu.manager.viewmodel.ManagerViewModel

class MainActivity : ComponentActivity() {
    private val viewModel: ManagerViewModel by viewModels {
        val container = (application as XieruApplication).container
        ManagerViewModel.Factory(container.repository, container.settingsStore)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            XieruTheme {
                XieruApp(viewModel)
            }
        }
    }
}

