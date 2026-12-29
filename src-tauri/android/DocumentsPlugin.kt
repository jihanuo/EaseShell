package dev.easeshell.client

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.ByteArrayOutputStream
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

/** Only the Android provider sees document URIs. No storage or background permissions. */
@TauriPlugin
class DocumentsPlugin(private val screen: Activity) : Plugin(screen) {
    private val busy = AtomicBoolean(false)
    @Volatile private var pending: Uri? = null
    private val resolver get() = screen.contentResolver

    override fun load(webView: WebView) {
        receive(screen.intent)
        val app = screen as? AppCompatActivity ?: return
        app.runOnUiThread {
            app.onBackPressedDispatcher.addCallback(app, object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    webView.evaluateJavascript("window.dispatchEvent(new Event('ease-back', {cancelable:true}))") {
                        if (it == "true") app.moveTaskToBack(true)
                    }
                }
            })
        }
    }
    override fun onNewIntent(intent: Intent) { receive(intent) }

    @Suppress("DEPRECATION")
    private fun receive(intent: Intent?) {
        if (intent?.action != Intent.ACTION_SEND) return
        pending = null
        if (intent.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION == 0) return
        // A share offers a file. Its contents are read only after a user
        // selects a connected folder and explicitly accepts the offer.
        runCatching {
            val uri = intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM) ?: return
            if (uri.scheme == "content" && !uri.authority.isNullOrEmpty() &&
                !uri.authority.orEmpty().startsWith(screen.packageName + ".")) pending = uri
        }
        if (screen.intent === intent) screen.intent = Intent(Intent.ACTION_MAIN)
    }

    @Command fun status(invoke: Invoke) {
        if (invoke.getArgs().optBoolean("dismiss")) pending = null
        invoke.resolve(JSObject().apply { put("shared", pending != null) })
    }

    private fun launch(invoke: Invoke, intent: Intent, callback: String) {
        if (!busy.compareAndSet(false, true)) return invoke.reject("busy")
        screen.runOnUiThread {
            try { startActivityForResult(invoke, intent, callback) }
            catch (_: Exception) {
                busy.set(false)
                invoke.reject("picker")
            }
        }
    }
    private fun open() = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
        addCategory(Intent.CATEGORY_OPENABLE)
        type = "*/*"
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    @Command fun readText(invoke: Invoke) { launch(invoke, open(), "textPicked") }
    @Command fun selectFile(invoke: Invoke) {
        if (!invoke.getArgs().optBoolean("shared")) return launch(invoke, open(), "filePicked")
        if (!busy.compareAndSet(false, true)) return invoke.reject("busy")
        val content = pending
        pending = null
        if (content == null) {
            busy.set(false)
            return invoke.reject("expired")
        }
        readFile(invoke, content)
    }
    @Command fun saveFile(invoke: Invoke) {
        launch(invoke, Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "application/octet-stream"
            putExtra(Intent.EXTRA_TITLE, invoke.getArgs().getString("name"))
        }, "destinationPicked")
    }
    private fun result(invoke: Invoke, result: ActivityResult, operation: (Uri) -> Unit) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK) {
            busy.set(false)
            invoke.resolve(JSObject())
        } else if (uri?.scheme != "content") {
            busy.set(false)
            invoke.reject("document")
        } else operation(uri)
    }
    private fun work(invoke: Invoke, run: () -> JSObject) {
        thread(name = "ease-document") {
            try {
                val response = run()
                busy.set(false)
                invoke.resolve(response)
            } catch (_: Exception) {
                busy.set(false)
                invoke.reject("document")
            }
        }
    }
    private fun folder(invoke: Invoke): File {
        val token = invoke.getArgs().getString("ticket")
        require(token.matches(Regex("item-[a-zA-Z0-9_-]+")))
        val parent = File(screen.cacheDir, "easeshell-documents").canonicalFile
        val dir = File(parent, token).canonicalFile
        require(dir.isDirectory && dir.parentFile == parent)
        return dir
    }
    private fun displayName(uri: Uri): String? = runCatching {
        resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
            if (it.moveToFirst()) it.getString(0) else null
        }
    }.getOrNull()?.takeIf { it.isNotBlank() && it.length <= 255 }

    @ActivityCallback fun textPicked(invoke: Invoke, result: ActivityResult) =
        result(invoke, result) { uri ->
            work(invoke) {
                val bytes = ByteArrayOutputStream()
                requireNotNull(resolver.openInputStream(uri)).use { input ->
                    val buf = ByteArray(16384)
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        require(n > 0 && bytes.size() + n <= 1024 * 1024)
                        bytes.write(buf, 0, n)
                    }
                }
                val text = bytes.toByteArray().decodeToString(throwOnInvalidSequence = true)
                require(!text.contains('\u0000'))
                JSObject().apply { put("text", text) }
            }
        }

    @ActivityCallback fun filePicked(invoke: Invoke, result: ActivityResult) =
        result(invoke, result) { uri -> readFile(invoke, uri) }

    private fun readFile(invoke: Invoke, uri: Uri) {
        work(invoke) {
            val staging = File(folder(invoke), "payload")
            require(staging.createNewFile())
            requireNotNull(resolver.openInputStream(uri)).use { input ->
                staging.outputStream().use { out ->
                    // The provider can return a non-seekable pipe with no length.
                    val buf = ByteArray(65536)
                    var nextCheck = 0L
                    var total = 0L
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        require(n > 0)
                        if (total >= nextCheck) {
                            require(staging.usableSpace > 16L * 1024 * 1024)
                            nextCheck = total + 1024 * 1024
                        }
                        out.write(buf, 0, n)
                        total += n
                    }
                    out.fd.sync()
                }
            }
            JSObject().apply { put("name", displayName(uri) ?: "shared-file") }
        }
    }
    @ActivityCallback fun destinationPicked(invoke: Invoke, result: ActivityResult) =
        result(invoke, result) { uri ->
            work(invoke) {
                val dir = folder(invoke)
                val source = File(dir, invoke.getArgs().getString("name")).canonicalFile
                require(source.parentFile == dir && source.isFile)
                val expected = source.length()
                // Only write the fresh document returned by ACTION_CREATE_DOCUMENT.
                requireNotNull(resolver.openOutputStream(uri, "w")).use { out ->
                    source.inputStream().use { input -> require(input.copyTo(out, 65536) == expected) }
                    out.flush()
                }
                val length = runCatching { resolver.openAssetFileDescriptor(uri, "r")?.use { it.length } }.getOrNull()
                if (length != null && length >= 0) require(length == expected)
                JSObject().apply { put("name", displayName(uri) ?: source.name) }
            }
        }
}
