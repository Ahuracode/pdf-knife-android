package com.ahuracode.pdfknife

import com.ahuracode.pdfknife.help.Block
import com.ahuracode.pdfknife.help.Guide
import com.ahuracode.pdfknife.tools.ToolSpecs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/** The bundled guides cover every command and option and parse into searchable sections. */
class GuideTest {
    private fun load(lang: String) = Guide.parse(File("src/main/assets/guide/$lang.md").readText())

    @Test
    fun everyCommandAndOptionIsDocumentedInBothLanguages() {
        for (lang in listOf("fa", "en")) {
            val sections = load(lang)
            for (tool in ToolSpecs.tools) {
                val s = sections.firstOrNull { it.anchor == tool.cmd }
                assertTrue("$lang: no section for ${tool.cmd}", s != null)
                for (a in tool.args) {
                    if (a.flag != null) assertTrue("$lang ${tool.cmd}: ${a.flag} not documented", s!!.plain.contains("`${a.flag}`"))
                }
                assertTrue("$lang ${tool.cmd}: --password", s!!.plain.contains("`--password`"))
            }
            for (anchor in listOf("intro", "files", "pages", "password", "wm-workflow", "wm-types", "wm-tuning", "stream-search", "res-index", "raw", "logs", "faq")) {
                assertTrue("$lang: chapter $anchor", sections.any { it.anchor == anchor })
            }
        }
    }

    @Test
    fun searchAndInlineParsing() {
        val fa = load("fa")
        val hits = fa.filter { it.matches("آستانه شفافیت") }
        assertTrue(hits.any { it.anchor == "wm-tuning" } && hits.any { it.anchor == "remove-watermark" })
        assertTrue(fa.filter { it.matches("ميشود") }.isNotEmpty()) // Arabic yeh + missing ZWNJ still match
        assertTrue(fa.first { it.anchor == "remove-watermark" }.blocks.any { it is Block.Code })
        val spans = Guide.inline("a **b** `c` [d](https://e.f) g")
        assertEquals(
            listOf(Guide.Span.Text("a "), Guide.Span.Bold("b"), Guide.Span.Text(" "), Guide.Span.Code("c"), Guide.Span.Text(" "), Guide.Span.Link("d", "https://e.f"), Guide.Span.Text(" g")),
            spans,
        )
    }
}
