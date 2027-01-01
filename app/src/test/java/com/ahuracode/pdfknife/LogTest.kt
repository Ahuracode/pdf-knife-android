package com.ahuracode.pdfknife

import com.ahuracode.pdfknife.log.DateFilter
import com.ahuracode.pdfknife.log.EnvInfo
import com.ahuracode.pdfknife.log.FileInfo
import com.ahuracode.pdfknife.log.LogEntry
import com.ahuracode.pdfknife.log.LogFilter
import com.ahuracode.pdfknife.log.LogKind
import com.ahuracode.pdfknife.log.LogLevel
import com.ahuracode.pdfknife.log.LogMarkdown
import com.ahuracode.pdfknife.log.Masking
import com.ahuracode.pdfknife.log.StatusFilter
import com.ahuracode.pdfknife.log.levelForExit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LogTest {
    private val now = 1_800_000_000_000L
    private val env = EnvInfo("0.2.0 (7)", "0.2.0", "Google Pixel", "Android 15 (API 35)", "arm64-v8a", "fa-IR")

    private fun run(id: String, tool: String, exit: Int, t: Long = now, out: String = "ok") = LogEntry(
        id = id, time = t, level = levelForExit(exit, false), kind = LogKind.RUN, title = "$tool run", tool = tool,
        argv = Masking.maskArgv(listOf(tool, "--input=/x/a.pdf", "--password=hunter2")),
        files = listOf(FileInfo("input", "a.pdf", 2048), FileInfo("output", "b|c.pdf", 4096)),
        durationMs = 1234, exitCode = exit, output = out, env = env,
    )

    @Test
    fun passwordsAreMasked() {
        assertEquals(listOf("x", "--password=${Masking.MASK}"), Masking.maskArgv(listOf("x", "--password=s3cret")))
        assertEquals(listOf("--password", Masking.MASK, "doc-info"), Masking.maskArgv(listOf("--password", "s3cret", "doc-info")))
        assertEquals("Error: bad ${Masking.MASK}", Masking.maskText("Error: bad s3cret", listOf("--password=s3cret")))
    }

    @Test
    fun levels() {
        assertEquals(LogLevel.INFO, levelForExit(0, false))
        assertEquals(LogLevel.WARN, levelForExit(0, true))
        assertEquals(LogLevel.ERROR, levelForExit(1, false))
        assertEquals(LogLevel.ERROR, levelForExit(101, false))
    }

    @Test
    fun filters() {
        val a = run("1", "merge", 0)
        val b = run("2", "analyze", 1, t = now - 3 * LogFilter.DAY_MS, out = "Error: page 9 is out of range")
        val c = LogEntry("3", now - 40 * LogFilter.DAY_MS, LogLevel.DEBUG, LogKind.EVENT, "File opened")
        val all = listOf(a, b, c)
        fun f(x: LogFilter) = all.filter { x.matches(it, now) }.map { it.id }
        assertEquals(listOf("1", "2", "3"), f(LogFilter()))
        assertEquals(listOf("1"), f(LogFilter(status = StatusFilter.SUCCESS)))
        assertEquals(listOf("2"), f(LogFilter(status = StatusFilter.FAILED)))
        assertEquals(listOf("2"), f(LogFilter(tool = "analyze")))
        assertEquals(listOf("3"), f(LogFilter(levels = setOf(LogLevel.DEBUG))))
        assertEquals(listOf("1", "2"), f(LogFilter(date = DateFilter.WEEK)))
        assertEquals(listOf("2"), f(LogFilter(query = "OUT OF RANGE")))
        assertEquals(listOf("1", "2"), f(LogFilter(query = "A.PDF")))
        assertTrue(LogFilter(tool = "merge", status = StatusFilter.FAILED).describe().contains("tool=merge"))
    }

    @Test
    fun markdownExport() {
        val tricky = "line ``` with fence\n|pipe|"
        val md = LogMarkdown.document(listOf(run("1", "remove-watermark", 0, out = tricky), run("2", "merge", 1)), "status=all", env, now)
        assertTrue(md.startsWith("# PDF Knife — log export"))
        assertTrue(md.contains("| Entries | 2 |"))
        assertTrue(md.contains("## Summary"))
        assertTrue(md.contains("## 1. INFO · remove-watermark — ✅ success"))
        assertTrue(md.contains("## 2. ERROR · merge — ❌ failed (exit 1)"))
        assertTrue(md.contains("```sh\npdf-knife remove-watermark --input=/x/a.pdf --password=••••\n```"))
        assertTrue("fence must be longer than the content's backticks", md.contains("````text\nline ``` with fence\n|pipe|\n````"))
        assertTrue(md.contains("| output | b\\|c.pdf | 4.0 KB |"))
        assertTrue(md.contains("| Device | Google Pixel |"))
        assertFalse(md.contains("hunter2"))
        assertEquals("_No log entries match._", LogMarkdown.document(emptyList(), "x", env, now).trim().lines().last())
    }

    @Test
    fun shellJoinQuotes() {
        assertEquals("a '--x=a b' 'it'\\''s'", LogMarkdown.shellJoin(listOf("a", "--x=a b", "it's")))
    }

    @Test
    fun autoReportIsEmbeddedInTheMarkdownExport() {
        val md = "# Smart Auto Remove report / گزارش حذف خودکار هوشمند\n\n## Result / نتیجه\n\n- **Passed / قبول: true**\n"
        val e = run("9", "auto-clean", 0).copy(report = md)
        val doc = LogMarkdown.document(listOf(e), "none", env, now)
        assertTrue(doc, doc.contains("### Smart Auto Remove report"))
        assertTrue(doc, doc.contains("#### Smart Auto Remove report / گزارش حذف خودکار هوشمند"))
        assertTrue(doc, doc.contains("##### Result / نتیجه"))
        assertTrue(doc, doc.contains("Passed / قبول: true"))
        assertTrue(LogFilter(query = "گزارش حذف").matches(e, now))
    }
}
