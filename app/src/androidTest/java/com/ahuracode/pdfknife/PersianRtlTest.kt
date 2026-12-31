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
import com.ahuracode.pdfknife.core.Settings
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
}
