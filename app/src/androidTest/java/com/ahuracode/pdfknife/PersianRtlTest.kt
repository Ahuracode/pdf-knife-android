package com.ahuracode.pdfknife

import android.util.LayoutDirection
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.ahuracode.pdfknife.core.BidiText
import com.ahuracode.pdfknife.core.PdfKnife
import com.ahuracode.pdfknife.core.Settings
import kotlinx.coroutines.runBlocking
import java.io.File
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** With the in-app language set to Persian the UI is Persian and laid out right-to-left. */
@RunWith(AndroidJUnit4::class)
class PersianRtlTest {
    @get:Rule
    val rule = createEmptyComposeRule()

    private val ctx get() = InstrumentationRegistry.getInstrumentation().targetContext

    @Before
    fun persian() = assertTrue(Settings.setLanguage(ctx, "fa"))

    @After
    fun reset() { Settings.setLanguage(ctx, "") }

    @Test
    fun persianLocaleRendersRtl() {
        ActivityScenario.launch(MainActivity::class.java).use { sc ->
            rule.onNodeWithTag("home-subtitle").assertTextContains("چاقوی سوئیسی", substring = true)
            sc.onActivity { a ->
                assertEquals("fa", a.resources.configuration.locales[0].language)
                assertEquals(LayoutDirection.RTL, a.resources.configuration.layoutDirection)
                assertEquals(android.view.View.LAYOUT_DIRECTION_RTL, a.window.decorView.layoutDirection)
            }
            // Persian tool titles and the Persian guide
            rule.onNodeWithTag("home-list").performScrollToNode(hasTestTag("tool-remove-watermark"))
            rule.onNodeWithTag("tool-remove-watermark").assertTextContains("حذف واترمارک", substring = true)
            rule.onNodeWithTag("home-help").performClick()
            rule.onNodeWithTag("help-list").performScrollToNode(hasTestTag("help-section-intro"))
            rule.onAllNodes(hasText("معرفی", substring = true) and hasAnyAncestor(hasTestTag("help-section-intro"))).onFirst().assertExists()
        }
    }

    /**
     * 0.3.1: a Persian PDF whose text layer stores the glyphs in visual order (like OCR'd scans)
     * comes out of the core in logical order, in Persian report lines (0.3.2; no Chinese), and the
     * display helper isolates the Persian text so it is laid out right to left.
     */
    @Test
    fun persianPdfTextIsLogical() {
        val dir = File(ctx.cacheDir, "in/androidTest").apply { mkdirs() }
        val f = File(dir, "persian.pdf")
        InstrumentationRegistry.getInstrumentation().context.assets.open("persian.pdf").use { i -> f.outputStream().use { i.copyTo(it) } }
        val r = runBlocking { PdfKnife.run(ctx, listOf("text-info", f.absolutePath)) }
        assertEquals(r.output, 0, r.exitCode)
        for (s in listOf("نقشه مفهومی و نمودار درختی", "زیست یازدهم", "آسه (اکسون)", "ناقل عصبی: دوپامین 50")) {
            assertTrue("missing \"$s\" in:\n${r.output}", r.output.contains("\"$s\""))
        }
        assertTrue(r.output, !r.output.contains("یتخرد") && r.output.contains("صفحه 1") && r.output.contains("[نگاشت‌نشده: 4"))
        assertTrue(r.output, r.output.none { it.code in 0x4E00..0x9FFF })
        // English core output when the in-app language is English
        Settings.setLanguage(ctx, "en")
        val en = runBlocking { PdfKnife.run(ctx, listOf("text-info", f.absolutePath)) }
        assertTrue(en.output, en.exitCode == 0 && en.output.contains("Page 1") && en.output.contains("[unmapped: 4"))
        Settings.setLanguage(ctx, "fa")
        val shown = BidiText.forDisplay(r.output)
        assertTrue(shown.contains("\"${BidiText.FSI}نقشه مفهومی و نمودار درختی${BidiText.PDI}\""))
    }
}
