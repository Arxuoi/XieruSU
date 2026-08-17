// SPDX-License-Identifier: Apache-2.0

package dev.xierusu.manager.data

import android.content.Context
import android.net.LocalSocket
import android.net.LocalSocketAddress
import android.system.Os
import dev.xierusu.manager.BuildConfig
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.security.SecureRandom
import java.util.UUID

private const val MAX_IPC_BYTES = 16 * 1024
private const val TOKEN_HEX_LENGTH = 64

data class DaemonRequest(
    val command: String,
    val uid: Int? = null,
    val params: JSONObject = JSONObject(),
)

data class DaemonResponse(
    val success: Boolean,
    val code: Int,
    val message: String,
    val data: JSONObject,
)

class DaemonException(
    val daemonCode: Int,
    message: String,
) : IOException(message)

interface DaemonClient {
    suspend fun request(request: DaemonRequest): DaemonResponse
}

class SocketDaemonClient(
    private val tokenStore: IpcTokenStore,
    private val socketPath: String = BuildConfig.DAEMON_SOCKET,
) : DaemonClient {
    override suspend fun request(request: DaemonRequest): DaemonResponse = withContext(Dispatchers.IO) {
        val requestId = UUID.randomUUID().toString()
        val payload = JSONObject()
            .put("version", BuildConfig.IPC_VERSION)
            .put("request_id", requestId)
            .put("command", request.command)
            .put("auth", tokenStore.getOrCreate())
            .put("params", request.params)
        request.uid?.let { payload.put("uid", it) }

        LocalSocket().use { socket ->
            socket.soTimeout = 5_000
            socket.connect(
                LocalSocketAddress(socketPath, LocalSocketAddress.Namespace.FILESYSTEM),
            )
            val encoded = payload.toString().toByteArray(Charsets.UTF_8)
            require(encoded.size <= MAX_IPC_BYTES) { "IPC request is too large" }
            socket.outputStream.write(encoded)
            socket.outputStream.write('\n'.code)
            socket.outputStream.flush()

            val responseText = readBoundedLine(socket.inputStream)
            val response = JSONObject(responseText)
            if (response.optInt("version", -1) != BuildConfig.IPC_VERSION) {
                throw DaemonException(1002, "Daemon protocol version mismatch")
            }
            if (response.optString("request_id") != requestId) {
                throw DaemonException(1001, "Daemon returned a mismatched request ID")
            }
            DaemonResponse(
                success = response.optBoolean("success", false),
                code = response.optInt("code", 9000),
                message = response.optString("message", "Unknown daemon response"),
                data = response.optJSONObject("data") ?: JSONObject(),
            )
        }
    }

    private fun readBoundedLine(input: java.io.InputStream): String {
        val output = ByteArrayOutputStream()
        while (output.size() <= MAX_IPC_BYTES) {
            val byte = input.read()
            if (byte == -1 || byte == '\n'.code) break
            output.write(byte)
        }
        if (output.size() > MAX_IPC_BYTES) {
            throw IOException("IPC response exceeded $MAX_IPC_BYTES bytes")
        }
        if (output.size() == 0) {
            throw IOException("Daemon returned an empty IPC response")
        }
        return output.toString(Charsets.UTF_8.name())
    }
}

class IpcTokenStore(context: Context) {
    private val tokenFile = File(context.filesDir, "ipc-token")
    private val random = SecureRandom()

    @Synchronized
    fun getOrCreate(): String {
        if (tokenFile.isFile) {
            val existing = tokenFile.readText(Charsets.UTF_8).trim()
            if (existing.length == TOKEN_HEX_LENGTH && existing.all { it.isHexDigit() }) {
                Os.chmod(tokenFile.absolutePath, 0x180)
                return existing
            }
        }

        val bytes = ByteArray(32).also { random.nextBytes(it) }
        val token = bytes.joinToString(separator = "") { byte ->
            "%02x".format(byte.toInt() and 0xff)
        }
        val temporary = File(tokenFile.parentFile, "${tokenFile.name}.tmp")
        FileOutputStream(temporary, false).use { stream ->
            stream.write(token.toByteArray(Charsets.US_ASCII))
            stream.fd.sync()
        }
        Os.chmod(temporary.absolutePath, 0x180)
        if (!temporary.renameTo(tokenFile)) {
            temporary.delete()
            throw IOException("Could not atomically create the IPC token")
        }
        Os.chmod(tokenFile.absolutePath, 0x180)
        return token
    }
}

private fun Char.isHexDigit(): Boolean =
    this in '0'..'9' || this in 'a'..'f' || this in 'A'..'F'
