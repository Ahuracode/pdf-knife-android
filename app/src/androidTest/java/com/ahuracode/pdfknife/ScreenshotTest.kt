package com.ahuracode.pdfknife

import android.content.Context
import android.graphics.Bitmap
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performSemanticsAction
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.ahuracode.pdfknife.auto.AutoPhase
import com.ahuracode.pdfknife.core.PickedFile
import com.ahuracode.pdfknife.core.Settings
import com.ahuracode.pdfknife.ui.Screen
import org.junit.AfterClass
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * Real screenshots of the Persian UI for the README (docs/screenshots/). Each PNG is written to
 * the app's files/screenshots/ directory; .github/scripts/instrument.sh pulls them with
 * `adb exec-out run-as` and CI uploads them as the "screenshots" artifact.
 */
@RunWith(AndroidJUnit4::class)
class ScreenshotTest {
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

    private fun shot(name: String) {
        rule.waitForIdle()
        Thread.sleep(800)
        rule.waitForIdle()
        val bmp: Bitmap = InstrumentationRegistry.getInstrumentation().uiAutomation.takeScreenshot()
            ?: error("screenshot $name failed")
        val dir = File(ctx.filesDir, "screenshots").apply { mkdirs() }
        File(dir, "$name.png").outputStream().use { bmp.compress(Bitmap.CompressFormat.PNG, 100, it) }
    }

    private fun home() {
        rule.runOnUiThread { while (vm.back()) Unit }
        rule.waitForIdle()
    }

    private fun openTool(cmd: String) {
        home()
        rule.onNodeWithTag("home-list").performScrollToNode(hasTestTag("tool-$cmd"))
        rule.onAllNodesWithTag("tool-$cmd").onFirst().assertHasClickAction()
            .performSemanticsAction(androidx.compose.ui.semantics.SemanticsActions.OnClick)
        rule.waitForIdle()
        assertEquals(Screen.Tool(cmd), vm.current)
    }

    private fun runTool(cmd: String) {
        rule.onNodeWithTag("tool-form").performScrollToNode(hasTestTag("run-button"))
        rule.onNodeWithTag("run-button").performClick()
        rule.waitUntil(120_000) {
            rule.onAllNodesWithTag("result-ok").fetchSemanticsNodes().isNotEmpty() ||
                rule.onAllNodesWithTag("result-fail").fetchSemanticsNodes().isNotEmpty()
        }
        val run = vm.runs[cmd]
        assertNotNull(run)
        assertEquals(run!!.result.output, 0, run.result.exitCode)
    }

    @Test
    fun persianScreenshots() {
        File(ctx.filesDir, "screenshots").deleteRecursively()
        val persian = asset("persian.pdf")
        rule.runOnUiThread {
            while (vm.back()) Unit
            vm.selectCurrentPdf(PickedFile(persian.name, persian.absolutePath))
        }
        rule.waitForIdle()
        shot("01-home")

        rule.onNodeWithTag("home-list").performScrollToNode(hasTestTag("tool-remove-watermark"))
        shot("02-tools")

        openTool("remove-watermark")
        shot("03-tool-options")

        // Persian PDF text in logical order + Persian core report lines
        openTool("text-info")
        runTool("text-info")
        rule.onNodeWithTag("tool-form").performScrollToNode(hasTestTag("result-ok"))
        shot("04-result-text-info")
        assertTrue(vm.runs["text-info"]!!.result.output.contains("صفحه 1"))

        openTool("analyze")
        runTool("analyze")
        rule.runOnUiThread { vm.navigate(Screen.Output("analyze")) }
        shot("05-report-analyze")
        assertTrue(vm.runs["analyze"]!!.result.output.contains("گزارش ساختار سند PDF"))

        // Smart Auto Remove on the repeated-brand-bar fixture
        val brand = asset("brandbar.pdf")
        rule.runOnUiThread {
            while (vm.back()) Unit
            vm.auto.reset(keepInput = false)
            vm.selectCurrentPdf(PickedFile(brand.name, brand.absolutePath))
        }
        rule.waitForIdle()
        rule.onNodeWithTag("home-list").performScrollToNode(hasTestTag("home-auto"))
        rule.onNodeWithTag("home-auto").performClick()
        rule.waitForIdle()
        shot("06-auto-setup")
        rule.onNodeWithTag("auto-analyze").performClick()
        rule.waitUntil(240_000) { vm.auto.phase == AutoPhase.RESULTS || (vm.auto.phase == AutoPhase.SETUP && vm.auto.error != null) }
        assertEquals("analysis error: ${vm.auto.error}", AutoPhase.RESULTS, vm.auto.phase)
        val first = vm.auto.report!!.candidates.first { it.recommended }.id
        rule.waitUntil(30_000) { rule.onAllNodesWithTag("auto-thumb-$first").fetchSemanticsNodes().isNotEmpty() }
        shot("07-auto-results")

        home()
        rule.onNodeWithTag("home-logs").performClick()
        shot("08-logs")

        home()
        rule.onNodeWithTag("home-menu").performClick()
        rule.onNodeWithTag("menu-settings").performClick()
        shot("09-settings")

        home()
        rule.onNodeWithTag("home-help").performClick()
        shot("10-guide")

        val n = File(ctx.filesDir, "screenshots").listFiles()?.size ?: 0
        assertEquals(10, n)
    }
}
