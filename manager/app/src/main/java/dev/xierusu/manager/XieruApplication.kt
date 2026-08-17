// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager

import android.app.Application
import dev.xierusu.manager.data.AppCatalog
import dev.xierusu.manager.data.DefaultXieruRepository
import dev.xierusu.manager.data.IpcTokenStore
import dev.xierusu.manager.data.SettingsStore
import dev.xierusu.manager.data.SocketDaemonClient
import dev.xierusu.manager.data.XieruRepository

class XieruApplication : Application() {
    lateinit var container: AppContainer
        private set

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(this)
    }
}

class AppContainer(application: Application) {
    val settingsStore = SettingsStore(application)
    private val daemonClient = SocketDaemonClient(IpcTokenStore(application))
    val repository: XieruRepository = DefaultXieruRepository(
        daemon = daemonClient,
        appCatalog = AppCatalog(application),
    )
}

