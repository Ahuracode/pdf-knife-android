package com.ahuracode.pdfknife.log

import android.content.Context
import android.os.Build
import android.util.Log
import androidx.compose.runtime.mutableStateListOf
import com.ahuracode.pdfknife.core.NativeBridge
import com.ahuracode.pdfknife.core.PdfKnife
import com.ahuracode.pdfknife.core.Settings
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.UUID

/**
 * Persistent, file-based log: one JSON file per entry in `filesDir/logs/`.
 * Every tool run is recorded; app events at DEBUG level only when verbose logging is on.
 * Entries survive restarts and are pruned by the retention setting.
 */
object AppLog {
    private const val TAG = "PdfKnife"
    private const val MAX_OUTPUT = 200_000
    private const val MAX_OUTPUT_VERBOSE = 1_000_000
    const val MAX_ENTRIES = 2000

    /** Newest first. Observed by the Logs screen. */
    val entries = mutableStateListOf<LogEntry>()

    @Volatile
    private var dir: File? = null
    private lateinit var appCtx: Context
    var env = EnvInfo()
        private set

    @Synchronized
    fun init(ctx: Context) {
        if (dir != null) return
        appCtx = ctx.applicationContext
        dir = File(appCtx.filesDir, "logs").apply { mkdirs() }
        env = buildEnv(appCtx)
        val loaded = dir!!.listFiles { f -> f.name.endsWith(".json") }.orEmpty().mapNotNull { f ->
            try { fromJson(JSONObject(f.readText())) } catch (t: Throwable) { f.delete(); null }
        }.sortedByDescending { it.time }
        entries.clear()
        entries.addAll(loaded)
        prune()
        applyVerbose()
    }

    fun applyVerbose() {
        if (NativeBridge.loadError == null) try { NativeBridge.setVerbose(Settings.verbose(appCtx)) } catch (_: Throwable) {}
    }

    private fun buildEnv(ctx: Context): EnvInfo {
        val ver = try {
            val pi = ctx.packageManager.getPackageInfo(ctx.packageName, 0)
            val code = if (Build.VERSION.SDK_INT >= 28) pi.longVersionCode else @Suppress("DEPRECATION") pi.versionCode.toLong()
            "${pi.versionName} ($code)"
        } catch (_: Exception) { "?" }
        return EnvInfo(
            appVersion = ver,
            coreVersion = PdfKnife.coreVersion(),
            device = "${Build.MANUFACTURER} ${Build.MODEL}",
            android = "Android ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT})",
            abi = Build.SUPPORTED_ABIS.joinToString(","),
            locale = ctx.resources.configuration.locales[0].toLanguageTag(),
        )
    }

    fun newId(time: Long) = "$time-${UUID.randomUUID().toString().take(6)}"

    /** Record a finished run of the native core. */
    fun run(
        tool: String,
        args: List<String>,
        exitCode: Int,
        output: String,
        outputTruncated: Boolean,
        durationMs: Long,
        files: List<FileInfo>,
        error: String? = null,
        report: String? = null,
    ) {
        val verbose = Settings.verbose(appCtx)
        val max = if (verbose) MAX_OUTPUT_VERBOSE else MAX_OUTPUT
        val masked = Masking.maskArgv(args)
        val cleanOut = Masking.maskText(output, args)
        val warn = exitCode == 0 && (files.any { it.role == "output (missing)" } || cleanOut.contains("⚠"))
        val level = levelForExit(exitCode, warn)
        val title = when (exitCode) {
            0 -> "$tool finished"
            101 -> "$tool: native panic"
            1 -> "$tool failed"
            else -> "$tool: bridge error ($exitCode)"
        }
        val now = System.currentTimeMillis()
        add(
            LogEntry(
                id = newId(now), time = now, level = level, kind = LogKind.RUN, title = title, tool = tool,
                argv = masked, files = files, durationMs = durationMs, exitCode = exitCode,
                output = cleanOut.take(max), outputTruncated = outputTruncated || cleanOut.length > max,
                error = error ?: if (exitCode != 0) cleanOut.lineSequence().filter { it.startsWith("Error") || it.startsWith("PANIC") }.joinToString("\n").ifEmpty { null } else null,
                env = env,
                report = report?.let { Masking.maskText(it, args) },
            ),
        )
    }

    fun d(title: String, detail: String? = null) { if (::appCtx.isInitialized && Settings.verbose(appCtx)) event(LogLevel.DEBUG, title, detail) }
    fun i(title: String, detail: String? = null) = event(LogLevel.INFO, title, detail)
    fun w(title: String, detail: String? = null) = event(LogLevel.WARN, title, detail)
    fun e(title: String, t: Throwable? = null, detail: String? = null) =
        event(LogLevel.ERROR, title, detail, t?.let { Log.getStackTraceString(it) })

    fun event(level: LogLevel, title: String, detail: String? = null, error: String? = null, kind: LogKind = LogKind.EVENT) {
        Log.println(
            when (level) { LogLevel.DEBUG -> Log.DEBUG; LogLevel.INFO -> Log.INFO; LogLevel.WARN -> Log.WARN; LogLevel.ERROR -> Log.ERROR },
            TAG, title + (detail?.let { ": $it" } ?: ""),
        )
        if (dir == null) return
        val now = System.currentTimeMillis()
        add(LogEntry(id = newId(now), time = now, level = level, kind = kind, title = title, output = detail, error = error, env = env))
    }

    /** Uncaught exception: written synchronously (the process is about to die). */
    fun crash(thread: Thread, t: Throwable) {
        if (dir == null) return
        val now = System.currentTimeMillis()
        val e = LogEntry(
            id = newId(now), time = now, level = LogLevel.ERROR, kind = LogKind.CRASH,
            title = "App crash: ${t.javaClass.simpleName}: ${t.message ?: ""}".take(200),
            output = "thread: ${thread.name}", error = Log.getStackTraceString(t), env = env,
        )
        try { write(e) } catch (_: Throwable) {}
    }

    @Synchronized
    private fun add(e: LogEntry) {
        try { write(e) } catch (t: Throwable) { Log.w(TAG, "cannot write log entry", t) }
        val post = Runnable { entries.add(0, e); prune() }
        if (android.os.Looper.myLooper() == android.os.Looper.getMainLooper()) post.run()
        else android.os.Handler(android.os.Looper.getMainLooper()).post(post)
    }

    private fun write(e: LogEntry) {
        val d = dir ?: return
        val f = File(d, e.id + ".json")
        val tmp = File(d, e.id + ".tmp")
        tmp.writeText(toJson(e).toString())
        tmp.renameTo(f)
    }

    fun delete(ids: Collection<String>) {
        val set = ids.toSet()
        set.forEach { File(dir, "$it.json").delete() }
        entries.removeAll { it.id in set }
    }

    fun clear() {
        dir?.listFiles()?.forEach { it.delete() }
        entries.clear()
    }

    /** Apply the retention setting (days) and the hard cap on the number of entries. */
    fun prune() {
        if (!::appCtx.isInitialized) return
        val days = Settings.retentionDays(appCtx)
        val now = System.currentTimeMillis()
        val old = entries.filterIndexed { i, e -> (days > 0 && now - e.time > days * LogFilter.DAY_MS) || i >= MAX_ENTRIES }
        if (old.isNotEmpty()) delete(old.map { it.id })
    }

    fun find(id: String): LogEntry? = entries.firstOrNull { it.id == id }

    // ------------------------------------------------------------- JSON ----

    fun toJson(e: LogEntry): JSONObject = JSONObject().apply {
        put("v", 1)
        put("id", e.id); put("time", e.time); put("level", e.level.name); put("kind", e.kind.name)
        put("title", e.title); put("tool", e.tool); put("tz", e.timeZone)
        put("argv", JSONArray(e.argv))
        put("files", JSONArray(e.files.map { f -> JSONObject().put("role", f.role).put("name", f.name).put("size", f.size ?: -1L).put("path", f.path) }))
        e.durationMs?.let { put("duration", it) }
        e.exitCode?.let { put("exit", it) }
        put("output", e.output); put("truncated", e.outputTruncated); put("error", e.error); put("report", e.report)
        put("env", JSONObject().put("app", e.env.appVersion).put("core", e.env.coreVersion).put("device", e.env.device)
            .put("android", e.env.android).put("abi", e.env.abi).put("locale", e.env.locale))
    }

    fun fromJson(o: JSONObject): LogEntry {
        val argv = o.optJSONArray("argv")?.let { a -> List(a.length()) { a.getString(it) } } ?: emptyList()
        val files = o.optJSONArray("files")?.let { a ->
            List(a.length()) {
                val f = a.getJSONObject(it)
                FileInfo(f.optString("role"), f.optString("name"), f.optLong("size", -1).takeIf { s -> s >= 0 }, f.optStringOrNull("path"))
            }
        } ?: emptyList()
        val env = o.optJSONObject("env")
        return LogEntry(
            id = o.getString("id"), time = o.getLong("time"),
            level = LogLevel.valueOf(o.optString("level", "INFO")), kind = LogKind.valueOf(o.optString("kind", "EVENT")),
            title = o.optString("title"), tool = o.optStringOrNull("tool"), argv = argv, files = files,
            durationMs = if (o.has("duration")) o.getLong("duration") else null,
            exitCode = if (o.has("exit")) o.getInt("exit") else null,
            output = o.optStringOrNull("output"), outputTruncated = o.optBoolean("truncated"), error = o.optStringOrNull("error"),
            env = EnvInfo(
                env?.optString("app").orEmpty(), env?.optString("core").orEmpty(), env?.optString("device").orEmpty(),
                env?.optString("android").orEmpty(), env?.optString("abi").orEmpty(), env?.optString("locale").orEmpty(),
            ),
            timeZone = o.optString("tz", java.util.TimeZone.getDefault().id),
            report = o.optStringOrNull("report"),
        )
    }

    private fun JSONObject.optStringOrNull(k: String): String? = if (isNull(k) || !has(k)) null else getString(k)
}
