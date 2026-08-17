// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.ui

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Apps
import androidx.compose.material.icons.filled.Extension
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.ReceiptLong
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavDestination.Companion.hierarchy
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.navigation.findStartDestination
import dev.xierusu.manager.ui.screens.HomeScreen
import dev.xierusu.manager.ui.screens.LogsScreen
import dev.xierusu.manager.ui.screens.ModulesScreen
import dev.xierusu.manager.ui.screens.SettingsScreen
import dev.xierusu.manager.ui.screens.SuperuserScreen
import dev.xierusu.manager.viewmodel.ManagerViewModel

private data class Destination(
    val route: String,
    val label: String,
    val icon: ImageVector,
)

private val destinations = listOf(
    Destination("home", "Home", Icons.Default.Home),
    Destination("superuser", "Superuser", Icons.Default.Apps),
    Destination("modules", "Modules", Icons.Default.Extension),
    Destination("logs", "Logs", Icons.Default.ReceiptLong),
    Destination("settings", "Settings", Icons.Default.Settings),
)

@Composable
fun XieruApp(viewModel: ManagerViewModel) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val navController = rememberNavController()
    val backStackEntry by navController.currentBackStackEntryAsState()
    val currentDestination = backStackEntry?.destination
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(state.message) {
        state.message?.let { message ->
            snackbarHostState.showSnackbar(message)
            viewModel.consumeMessage()
        }
    }

    Scaffold(
        snackbarHost = { SnackbarHost(snackbarHostState) },
        bottomBar = {
            NavigationBar {
                destinations.forEach { destination ->
                    NavigationBarItem(
                        selected = currentDestination?.hierarchy?.any {
                            it.route == destination.route
                        } == true,
                        onClick = {
                            navController.navigate(destination.route) {
                                popUpTo(navController.graph.findStartDestination().id) {
                                    saveState = true
                                }
                                launchSingleTop = true
                                restoreState = true
                            }
                        },
                        icon = {
                            Icon(destination.icon, contentDescription = destination.label)
                        },
                        label = { Text(destination.label) },
                    )
                }
            }
        },
    ) { contentPadding ->
        NavHost(navController = navController, startDestination = "home") {
            composable("home") {
                HomeScreen(state, viewModel::refreshAll, contentPadding)
            }
            composable("superuser") {
                SuperuserScreen(
                    state = state,
                    onSearch = viewModel::setSearchQuery,
                    onShowSystem = viewModel::setShowSystemApps,
                    onShowUser = viewModel::setShowUserApps,
                    onPolicy = viewModel::setPolicy,
                    contentPadding = contentPadding,
                )
            }
            composable("modules") {
                ModulesScreen(
                    state = state,
                    onUnavailableAction = viewModel::moduleActionUnavailable,
                    contentPadding = contentPadding,
                )
            }
            composable("logs") {
                LogsScreen(
                    state = state,
                    onClear = viewModel::clearLogs,
                    contentPadding = contentPadding,
                )
            }
            composable("settings") {
                SettingsScreen(
                    state = state,
                    onDebugLogging = viewModel::updateDebugLogging,
                    onShowSystemApps = viewModel::setShowSystemApps,
                    onSafeMode = viewModel::updateSafeMode,
                    onStartDaemon = viewModel::updateStartDaemon,
                    onCheckCompatibility = viewModel::checkCompatibility,
                    contentPadding = contentPadding,
                )
            }
        }
    }
}

