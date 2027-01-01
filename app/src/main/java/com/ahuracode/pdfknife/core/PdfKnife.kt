package com.ahuracode.pdfknife.core

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

data class RunResult(
    val args: List<String>,
    val exitCode: Int,
    val output: String,
    val truncated: Boolean,
    val logFile: File,
    val durationMs: Long,
)

object PdfKnife {
    /**
     * Arguments actually passed to the core: [args] plus `--lang=<fa|en>` (the in-app language,
     * Persian by default) unless the caller already chose one. [RunResult.args] keeps [args].
     */
    fun withLanguage(args: List<String>, lang: String): List<String> =
        if (args.any { it == "--lang" || it.startsWith("--lang=") }) args else args + "--lang=$lang"

    /** A line of core output that reports a failure (`خطا: …` / `Error: …` / `PANIC …`). */
    fun isErrorLine(line: String): Boolean =
        line.startsWith("Error") || line.startsWith("خطا") || line.startsWith("PANIC")

    /** Max characters kept in memory for display; the full log stays in [RunResult.logFile]. */
    private const val MAX_DISPLAY_CHARS = 400_000

    suspend fun run(context: Context, args: List<String>): RunResult = withContext(Dispatchers.IO) {
        val logDir = File(context.cacheDir, "logs").apply { mkdirs() }
        val log = File(logDir, "run-${System.currentTimeMillis()}.txt")
        val start = System.currentTimeMillis()
        val code = NativeBridge.loadError?.let {
            log.writeText("Error: native library could not be loaded: $it")
            -3
        } ?: try {
            NativeBridge.run(withLanguage(args, Settings.coreLanguage(context)).toTypedArray(), log.absolutePath)
        } catch (t: Throwable) {
            log.appendText("\nError: ${t.message ?: t.toString()}")
            -4
        }
        val duration = System.currentTimeMillis() - start
        val len = if (log.exists()) log.length() else 0L
        val text: String
        val truncated: Boolean
        if (len > MAX_DISPLAY_CHARS * 2L) {
            val buf = ByteArray(MAX_DISPLAY_CHARS * 2)
            log.inputStream().use { input ->
                var off = 0
                while (off < buf.size) {
                    val r = input.read(buf, off, buf.size - off)
                    if (r < 0) break
                    off += r
                }
            }
            text = String(buf, Charsets.UTF_8)
            truncated = true
        } else {
            val t = if (log.exists()) log.readText() else ""
            truncated = t.length > MAX_DISPLAY_CHARS
            text = if (truncated) t.substring(0, MAX_DISPLAY_CHARS) else t
        }
        RunResult(args, code, text, truncated, log, duration)
    }

    fun coreVersion(): String = try {
        if (NativeBridge.loadError == null) NativeBridge.version() else "?"
    } catch (t: Throwable) {
        "?"
    }
}
