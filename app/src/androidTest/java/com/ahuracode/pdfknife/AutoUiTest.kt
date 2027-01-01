package com.ahuracode.pdfknife

import android.content.Context
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.ahuracode.pdfknife.auto.AutoPhase
import com.ahuracode.pdfknife.core.PdfKnife
import com.ahuracode.pdfknife.core.PickedFile
import com.ahuracode.pdfknife.core.Settings
import com.ahuracode.pdfknife.log.AppLog
import com.ahuracode.pdfknife.ui.Screen
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.AfterClass
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * Smart Auto Remove end to end through the real UI on the device: home button → analysis of all
 * pages with every core analysis tool → results with confidence/reasons/thumbnails → before/after
 * preview → iterative removal → final report with verification and pixel check → logs + Markdown.
 * Input: brandbar.pdf (synthetic InDesign-like brand footer on pages 2-8, see tests/common).
 */
@RunWith(AndroidJUnit4::class)
class AutoUiTest {
    companion object {
        @JvmStatic
        @BeforeClass
        fun persian() {
            Settings.setLanguage(InstrumentationRegistry.getInstrumentation().targetContext, "fa")
        }

        @JvmStatic
        @AfterClass
        fun systemLanguage() {
            Settings.setLanguage(InstrumentationRegistry.getInstrumentation().targetContext, "")
        }
    }

    @get:Rule
    val rule = createAndroidComposeRule<MainActivity>()

    private val ctx: Context get() = InstrumentationRegistry.getInstrumentation().targetContext
    private val vm get() = rule.activity.vm

    private fun asset(name: String): File {
        val dir = File(ctx.cacheDir, "in/androidTest").apply { mkdirs() }
        val f = File(dir, name)
        InstrumentationRegistry.getInstrumentation().context.assets.open(name).use { i -> f.outputStream().use { i.copyTo(it) } }
        return f
    }

    private fun core(vararg args: String): String = runBlocking {
        val r = PdfKnife.run(ctx, args.toList())
        assertEquals(r.output, 0, r.exitCode)
        r.output
    }

    @Test
    fun smartAutoRemoveEndToEnd() {
        val src = asset("brandbar.pdf")
        rule.runOnUiThread {
            while (vm.back()) Unit
            vm.auto.reset(keepInput = false)
            vm.selectCurrentPdf(PickedFile(src.name, src.absolutePath))
        }
        rule.waitForIdle()
        // prominent home button
        rule.onNodeWithTag("home-list").performScrollToNode(hasTestTag("home-auto"))
        rule.onNodeWithTag("home-auto").performClick()
        rule.waitForIdle()
        assertEquals(Screen.Auto, vm.current)
        assertEquals(src.absolutePath, vm.auto.input?.path)

        // analysis: every analysis tool + auto-clean --dry-run
        rule.onNodeWithTag("auto-analyze").performClick()
        rule.waitUntil(240_000) { vm.auto.phase == AutoPhase.RESULTS || (vm.auto.phase == AutoPhase.SETUP && vm.auto.error != null) }
        assertEquals("analysis error: ${vm.auto.error}", AutoPhase.RESULTS, vm.auto.phase)
        val steps = vm.auto.steps.map { it.label }
        for (t in listOf("analyze", "doc-info", "list-res", "list-ops", "text-info", "page-info", "outline", "list-annots", "list-images", "font-info")) {
            assertTrue("analysis step $t missing: $steps", t in steps)
        }
        assertTrue(vm.auto.steps.all { it.exitCode == 0 })
        val rep = vm.auto.report!!
        val rec = rep.candidates.filter { it.recommended }
        assertEquals(rep.candidates.map { "${it.id} ${it.group} ${it.band} ${it.confidence} ${it.text}" }.toString(), 3, rec.size)
        rec.forEach { c ->
            assertEquals((2..8).toList(), c.pages)
            assertTrue(c.reasons.size >= 3)
            assertTrue("recommended items are pre-selected", vm.auto.selected[c.id] == true)
        }
        // results UI: card, confidence, reasons, thumbnail, before/after preview
        val first = rec.first().id
        rule.onNodeWithTag("auto-results").performScrollToNode(hasTestTag("auto-cand-$first"))
        rule.onNodeWithTag("auto-conf-$first").assertExistsCompat()
        rule.waitUntil(30_000) { rule.onAllNodesWithTag("auto-thumb-$first").fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithTag("auto-results").performScrollToNode(hasTestTag("auto-preview-$first"))
        rule.onNodeWithTag("auto-preview-$first").performClick()
        rule.waitUntil(60_000) { rule.onAllNodesWithTag("auto-after-$first").fetchSemanticsNodes().isNotEmpty() }
        rule.onNodeWithTag("auto-before-$first").assertExistsCompat()
        // untick + select all recommended restores the default selection
        rule.runOnUiThread { vm.auto.selected[first] = false }
        rule.onNodeWithTag("auto-results").performScrollToNode(hasTestTag("auto-select-recommended"))
        rule.onNodeWithTag("auto-select-recommended").performClick()
        assertEquals(rec.map { it.id }.sorted(), vm.auto.selectedIds().sorted())

        // iterative removal + verification
        rule.onNodeWithTag("auto-results").performScrollToNode(hasTestTag("auto-apply"))
        rule.onNodeWithTag("auto-apply").performClick()
        rule.waitUntil(240_000) { vm.auto.phase == AutoPhase.DONE || vm.auto.error != null }
        assertEquals("removal error: ${vm.auto.error}", AutoPhase.DONE, vm.auto.phase)
        val fin = vm.auto.final!!
        val v = fin.result.verification!!
        assertTrue("verification: $v", v.passed && v.bodyTextIntact && v.pagesBefore == 8 && v.pagesAfter == 8)
        assertEquals((2..8).toList(), fin.result.removedPerPage.keys.toList())
        val px = vm.auto.pixel
        assertNotNull("pixel check must run on an unencrypted file", px)
        assertTrue("pixels changed outside removed regions: $px", px!!.ok)
        rule.onNodeWithTag("auto-verified").assertExistsCompat()
        rule.onNodeWithTag("auto-pixel").assertExistsCompat()

        val out = vm.auto.output!!
        val text = core("extract", out.absolutePath, "--all-pages")
        assertFalse(text.contains("WWW.EXAMPLE-BRAND.COM"))
        assertFalse(text.contains("/Fm0 Do") || text.contains("/Fm1 Do"))
        assertTrue(text.contains("Body 2.0") && text.contains("Chapter 7"))

        // logged, and the Markdown export contains the auto-run report
        rule.waitUntil(10_000) { AppLog.entries.any { it.tool == "auto-clean" && it.report != null } }
        val e = AppLog.entries.first { it.tool == "auto-clean" && it.report != null }
        assertEquals(0, e.exitCode)
        assertTrue(AppLog.entries.any { it.tool == "auto: analyze" })
        val md = vm.exportMarkdown(listOf(e), "test", "auto-export.md").readText()
        assertTrue(md.contains("### Smart Auto Remove report"))
        assertTrue(md.contains("گزارش حذف خودکار هوشمند"))
        assertTrue(md.contains("Pixel check"))
        assertTrue(vm.auto.reportMd!!.readText().contains("Passed / قبول: true"))
    }
}

private fun androidx.compose.ui.test.SemanticsNodeInteraction.assertExistsCompat() = assertExists()
