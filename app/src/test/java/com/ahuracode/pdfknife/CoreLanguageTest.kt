package com.ahuracode.pdfknife

import com.ahuracode.pdfknife.core.PdfKnife
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** 0.3.2: the core runs in the app language (Persian by default) and its Persian errors are recognized. */
class CoreLanguageTest {
    @Test
    fun languageIsAppendedUnlessChosen() {
        assertEquals(listOf("doc-info", "/a.pdf", "--lang=fa"), PdfKnife.withLanguage(listOf("doc-info", "/a.pdf"), "fa"))
        assertEquals(listOf("doc-info", "/a.pdf", "--lang=en"), PdfKnife.withLanguage(listOf("doc-info", "/a.pdf"), "en"))
        assertEquals(listOf("doc-info", "--lang=en", "/a.pdf"), PdfKnife.withLanguage(listOf("doc-info", "--lang=en", "/a.pdf"), "fa"))
        assertEquals(listOf("--lang", "en", "doc-info"), PdfKnife.withLanguage(listOf("--lang", "en", "doc-info"), "fa"))
    }

    @Test
    fun errorLinesInBothLanguages() {
        assertTrue(PdfKnife.isErrorLine("خطا: صفحهٔ 9 خارج از بازه است"))
        assertTrue(PdfKnife.isErrorLine("Error: page 9 is out of range"))
        assertTrue(PdfKnife.isErrorLine("PANIC (هستهٔ بومی): boom"))
        assertFalse(PdfKnife.isErrorLine("✅ صفحهٔ 1 هیچ حاشیه‌نویسی‌ای ندارد."))
    }
}
