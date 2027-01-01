package com.ahuracode.pdfknife.log

import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Renders log entries as a self-contained Markdown document (pure Kotlin, unit-tested). */
object LogMarkdown {

    fun time(t: Long): String = SimpleDateFormat("yyyy-MM-dd HH:mm:ss Z", Locale.US).format(Date(t))

    fun duration(ms: Long?): String = when {
        ms == null -> "—"
        ms < 1000 -> "$ms ms"
        else -> String.format(Locale.US, "%.2f s", ms / 1000.0)
    }

    fun size(b: Long?): String = when {
        b == null -> "—"
        b < 1024 -> "$b B"
        b < 1024 * 1024 -> String.format(Locale.US, "%.1f KB", b / 1024.0)
        else -> String.format(Locale.US, "%.2f MB", b / 1048576.0)
    }

    /** Escape text for one Markdown table cell. */
    fun cell(s: String?): String =
        (s ?: "—").ifEmpty { "—" }.replace("\\", "\\\\").replace("|", "\\|").replace("\r", "").replace("\n", "<br>")

    /** A fenced code block whose fence is longer than any backtick run inside [body]. */
    fun fence(body: String, lang: String = ""): String {
        var longest = 0
        var run = 0
        for (c in body) {
            if (c == '`') { run++; if (run > longest) longest = run } else run = 0
        }
        val f = "`".repeat(maxOf(3, longest + 1))
        return "$f$lang\n${body.trimEnd('\n')}\n$f\n"
    }

    /** Shell-style quoting for the command line shown in an export. */
    fun shellJoin(args: List<String>): String = args.joinToString(" ") { a ->
        if (a.isNotEmpty() && a.all { it.isLetterOrDigit() || it in "-_=./:,@+%•" }) a
        else "'" + a.replace("'", "'\\''") + "'"
    }

    /** Shift every Markdown heading of an embedded document [by] levels so it nests under the entry. */
    fun demote(md: String, by: Int): String = md.trimEnd().lineSequence().joinToString("\n") { l ->
        if (l.startsWith("#")) "#".repeat(by) + l else l
    }

    fun status(e: LogEntry): String = when {
        e.kind == LogKind.CRASH -> "💥 crash"
        e.exitCode == null -> e.level.name.lowercase()
        e.exitCode == 0 -> "✅ success"
        e.exitCode == 101 -> "❌ panic (exit 101)"
        else -> "❌ failed (exit ${e.exitCode})"
    }

    fun entry(e: LogEntry, heading: String = "##"): String = buildString {
        val label = e.tool ?: e.kind.name.lowercase()
        append("$heading ${e.level.name} · ${cell(label)} — ${status(e)}\n\n")
        append("| Field | Value |\n|---|---|\n")
        append("| Time | ${time(e.time)} (${cell(e.timeZone)}) |\n")
        append("| Level | ${e.level.name} |\n")
        append("| Kind | ${e.kind.name.lowercase()} |\n")
        append("| Title | ${cell(e.title)} |\n")
        if (e.tool != null) append("| Tool | `${e.tool}` |\n")
        if (e.exitCode != null) append("| Exit code | ${e.exitCode} |\n")
        if (e.durationMs != null) append("| Duration | ${duration(e.durationMs)} |\n")
        append("| App version | ${cell(e.env.appVersion)} |\n")
        append("| Core version | ${cell(e.env.coreVersion)} |\n")
        append("| Device | ${cell(e.env.device)} |\n")
        append("| Android | ${cell(e.env.android)} |\n")
        append("| ABI | ${cell(e.env.abi)} |\n")
        append("| Locale | ${cell(e.env.locale)} |\n")
        append("| Entry ID | `${e.id}` |\n\n")
        if (e.argv.isNotEmpty()) {
            append("$heading# Command\n\n")
            append(fence("pdf-knife " + shellJoin(e.argv), "sh"))
            append("\n")
        }
        if (e.files.isNotEmpty()) {
            append("$heading# Files\n\n| Role | Name | Size |\n|---|---|---|\n")
            e.files.forEach { append("| ${cell(it.role)} | ${cell(it.name)} | ${size(it.size)} |\n") }
            append("\n")
        }
        if (!e.output.isNullOrEmpty()) {
            append("$heading# Output")
            if (e.outputTruncated) append(" (truncated)")
            append("\n\n")
            append(fence(e.output, "text"))
            append("\n")
        }
        if (!e.report.isNullOrEmpty()) {
            append("$heading# Smart Auto Remove report\n\n")
            append(demote(e.report, heading.length + 1))
            append("\n\n")
        }
        if (!e.error.isNullOrEmpty()) {
            append("$heading# Error / stack trace\n\n")
            append(fence(e.error, "text"))
            append("\n")
        }
    }

    /** Full export: header with metadata, a summary table, then every entry. */
    fun document(entries: List<LogEntry>, filter: String, env: EnvInfo, now: Long = System.currentTimeMillis()): String = buildString {
        append("# PDF Knife — log export\n\n")
        append("| | |\n|---|---|\n")
        append("| Exported | ${time(now)} |\n")
        append("| Entries | ${entries.size} |\n")
        append("| Filter | ${cell(filter)} |\n")
        append("| App | PDF Knife ${cell(env.appVersion)} (core ${cell(env.coreVersion)}) |\n")
        append("| Device | ${cell(env.device)} · ${cell(env.android)} · ${cell(env.abi)} |\n\n")
        if (entries.isEmpty()) {
            append("_No log entries match._\n")
            return@buildString
        }
        val ok = entries.count { it.success == true }
        val failed = entries.count { it.success == false }
        append("**Runs:** ${entries.count { it.kind == LogKind.RUN }} · **succeeded:** $ok · **failed:** $failed · ")
        append("**errors:** ${entries.count { it.level == LogLevel.ERROR }} · **warnings:** ${entries.count { it.level == LogLevel.WARN }}\n\n")
        append("## Summary\n\n| # | Time | Level | Tool / event | Result | Duration |\n|---|---|---|---|---|---|\n")
        entries.forEachIndexed { i, e ->
            append("| ${i + 1} | ${time(e.time)} | ${e.level.name} | ${cell(e.tool ?: e.title)} | ${cell(status(e))} | ${duration(e.durationMs)} |\n")
        }
        append("\n---\n\n")
        entries.forEachIndexed { i, e ->
            append(entry(e).replaceFirst("## ", "## ${i + 1}. "))
            append("---\n\n")
        }
    }
}
