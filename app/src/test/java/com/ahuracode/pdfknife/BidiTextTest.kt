package com.ahuracode.pdfknife

import com.ahuracode.pdfknife.core.BidiText
import com.ahuracode.pdfknife.core.BidiText.FSI
import com.ahuracode.pdfknife.core.BidiText.PDI
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BidiTextTest {
    @Test
    fun englishUnchanged() {
        val t = "====== Page 1 ======\n  (72.0,700.0) /F1 12pt  \"Hello PDF Knife page 1\""
        assertEquals(t, BidiText.forDisplay(t))
    }

    @Test
    fun quotedPersianIsIsolated() {
        val line = "  (55.2,643.9) /C2_0 1pt (≈11pt) [RTL]  \"نقشه مفهومی و نمودار درختی\""
        assertEquals("  (55.2,643.9) /C2_0 1pt (≈11pt) [RTL]  \"${FSI}نقشه مفهومی و نمودار درختی$PDI\"", BidiText.isolateLine(line))
    }

    @Test
    fun unquotedPersianWithNumber() {
        val line = "[L1] page 1 ناقل عصبی: دوپامین 50"
        assertEquals("[L1] page 1 ${FSI}ناقل عصبی: دوپامین 50$PDI", BidiText.isolateLine(line))
    }

    @Test
    fun multiLineAndIdempotent() {
        val t = "a\n  - \"آسه (اکسون)\" ----> (372.70, 434.80)\nb"
        val d = BidiText.forDisplay(t)
        assertTrue(d.contains("\"${FSI}آسه (اکسون)$PDI\""))
        assertEquals(d, BidiText.forDisplay(d))
        assertEquals(t, d.replace(FSI.toString(), "").replace(PDI.toString(), ""))
        assertFalse(BidiText.hasRtl("Page 1"))
    }
}
