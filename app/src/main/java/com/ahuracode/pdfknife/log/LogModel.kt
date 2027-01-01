package com.ahuracode.pdfknife.log

/** Severity of a log entry. Ordinal order = severity order. */
enum class LogLevel { DEBUG, INFO, WARN, ERROR }

/** What produced the entry. */
enum class LogKind { RUN, EVENT, CRASH }

/** A file that took part in a run (input or output). */
data class FileInfo(val role: String, val name: String, val size: Long?, val path: String? = null)

/** Static facts about the app and device, recorded with every entry. */
data class EnvInfo(
    val appVersion: String = "",
    val coreVersion: String = "",
    val device: String = "",
    val android: String = "",
    val abi: String = "",
    val locale: String = "",
)

/**
 * One persistent log record.
 *
 * For [LogKind.RUN] entries [tool] is the subcommand (or "raw" for the raw-command screen),
 * [argv] is the exact argument vector passed to the native core with password values masked,
 * [exitCode] is the core's exit code and [output] the captured stdout/stderr.
 */
data class LogEntry(
    val id: String,
    val time: Long,
    val level: LogLevel,
    val kind: LogKind,
    val title: String,
    val tool: String? = null,
    val argv: List<String> = emptyList(),
    val files: List<FileInfo> = emptyList(),
    val durationMs: Long? = null,
    val exitCode: Int? = null,
    val output: String? = null,
    val outputTruncated: Boolean = false,
    val error: String? = null,
    val env: EnvInfo = EnvInfo(),
    val timeZone: String = java.util.TimeZone.getDefault().id,
    /** Markdown report attached to the run (Smart Auto Remove), exported as its own section. */
    val report: String? = null,
) {
    /** null for entries that are not runs. */
    val success: Boolean? get() = exitCode?.let { it == 0 }
}

enum class StatusFilter { ALL, SUCCESS, FAILED }

enum class DateFilter(val days: Int) { ALL(0), TODAY(1), WEEK(7), MONTH(30) }

/** The filters of the Logs screen; also printed in a Markdown export. */
data class LogFilter(
    val levels: Set<LogLevel> = LogLevel.entries.toSet(),
    val tool: String? = null,
    val status: StatusFilter = StatusFilter.ALL,
    val date: DateFilter = DateFilter.ALL,
    val query: String = "",
) {
    val isDefault: Boolean get() = this == LogFilter()

    fun matches(e: LogEntry, now: Long = System.currentTimeMillis()): Boolean {
        if (e.level !in levels) return false
        if (tool != null && e.tool != tool) return false
        when (status) {
            StatusFilter.ALL -> {}
            StatusFilter.SUCCESS -> if (e.success != true) return false
            StatusFilter.FAILED -> if (!(e.success == false || e.level == LogLevel.ERROR)) return false
        }
        if (date != DateFilter.ALL) {
            val cutoff = if (date == DateFilter.TODAY) startOfDay(now) else now - date.days * DAY_MS
            if (e.time < cutoff) return false
        }
        val q = query.trim()
        if (q.isNotEmpty()) {
            val hay = sequenceOf(e.title, e.tool, e.argv.joinToString(" "), e.output, e.error, e.report, e.files.joinToString(" ") { it.name })
            if (hay.none { it != null && it.contains(q, ignoreCase = true) }) return false
        }
        return true
    }

    fun describe(): String = buildList {
        if (levels.size != LogLevel.entries.size) add("level=" + levels.sortedBy { it.ordinal }.joinToString(",") { it.name.lowercase() })
        tool?.let { add("tool=$it") }
        if (status != StatusFilter.ALL) add("status=" + status.name.lowercase())
        if (date != DateFilter.ALL) add("date=" + date.name.lowercase())
        if (query.isNotBlank()) add("search=\"${query.trim()}\"")
    }.ifEmpty { listOf("none (all entries)") }.joinToString(" · ")

    companion object {
        const val DAY_MS = 24L * 60 * 60 * 1000

        fun startOfDay(now: Long): Long {
            val c = java.util.Calendar.getInstance()
            c.timeInMillis = now
            c.set(java.util.Calendar.HOUR_OF_DAY, 0)
            c.set(java.util.Calendar.MINUTE, 0)
            c.set(java.util.Calendar.SECOND, 0)
            c.set(java.util.Calendar.MILLISECOND, 0)
            return c.timeInMillis
        }
    }
}

/** Level for a finished run: 0 → INFO, 1 (command error) → ERROR, 101 (panic) / bridge failure → ERROR. */
fun levelForExit(code: Int, warnings: Boolean): LogLevel = when {
    code != 0 -> LogLevel.ERROR
    warnings -> LogLevel.WARN
    else -> LogLevel.INFO
}

/** Password values must never reach a log: masks `--password=x` and `--password x`. */
object Masking {
    const val MASK = "••••"
    private val SECRET_FLAGS = setOf("--password")

    fun maskArgv(args: List<String>): List<String> {
        val out = ArrayList<String>(args.size)
        var maskNext = false
        for (a in args) {
            when {
                maskNext -> { out += MASK; maskNext = false }
                a in SECRET_FLAGS -> { out += a; maskNext = true }
                SECRET_FLAGS.any { a.startsWith("$it=") } -> out += a.substringBefore('=') + "=" + MASK
                else -> out += a
            }
        }
        return out
    }

    /** Mask password values inside free text (e.g. an error message that echoes the command line). */
    fun maskText(text: String, args: List<String>): String {
        var t = text
        var takeNext = false
        for (a in args) {
            val secret = when {
                takeNext -> a.also { takeNext = false }
                a in SECRET_FLAGS -> { takeNext = true; null }
                SECRET_FLAGS.any { a.startsWith("$it=") } -> a.substringAfter('=')
                else -> null
            }
            if (!secret.isNullOrEmpty() && secret.length >= 2) t = t.replace(secret, MASK)
        }
        return t
    }
}
