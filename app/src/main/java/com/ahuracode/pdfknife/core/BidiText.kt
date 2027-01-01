package com.ahuracode.pdfknife.core

/**
 * Display helper for core reports that mix English (left-to-right) with Persian/Arabic page text
 * (right-to-left). The core already returns page text in logical order (0.3.1); here every
 * right-to-left stretch of a report line is wrapped in Unicode FIRST STRONG ISOLATE … POP
 * DIRECTIONAL ISOLATE (U+2068 … U+2069), so the Unicode Bidi algorithm lays it out right to left
 * without reordering the surrounding coordinates, quotes and labels. Only for display: copy,
 * share and save keep the original text.
 */
object BidiText {
    const val FSI = '\u2068'
    const val PDI = '\u2069'

    fun isRtl(c: Char): Boolean {
        val u = c.code
        return u in 0x0590..0x08FF || u in 0xFB1D..0xFDFF || u in 0xFE70..0xFEFE
    }

    fun hasRtl(s: CharSequence): Boolean = s.any { isRtl(it) }

    /** Wrap the right-to-left parts of every line of [text] in FSI … PDI. */
    fun forDisplay(text: String): String {
        if (!hasRtl(text)) return text
        return text.split('\n').joinToString("\n") { isolateLine(it) }
    }

    fun isolateLine(line: String): String {
        if (!hasRtl(line) || line.indexOf(FSI) >= 0) return line
        val sb = StringBuilder(line.length + 8)
        var i = 0
        var quoted = false
        // 1) text between double quotes: isolate the whole quoted content
        while (i < line.length) {
            val q = line.indexOf('"', i)
            if (q < 0) break
            val end = line.indexOf('"', q + 1)
            if (end < 0) break
            val inner = line.substring(q + 1, end)
            sb.append(line, i, q + 1)
            if (hasRtl(inner)) {
                sb.append(FSI).append(inner).append(PDI)
                quoted = true
            } else {
                sb.append(inner)
            }
            sb.append('"')
            i = end + 1
        }
        if (quoted) {
            sb.append(line, i, line.length)
            return sb.toString()
        }
        // 2) no quotes: isolate from the first to the last right-to-left letter (with the digits
        //    and punctuation between them, and trailing digits such as "… دوپامین 50")
        val first = line.indexOfFirst { isRtl(it) }
        var last = line.indexOfLast { isRtl(it) }
        var j = last + 1
        while (j < line.length && (line[j] == ' ' || line[j].isDigit() || line[j] in ".,:%٫٬")) j++
        while (j > last + 1 && line[j - 1] == ' ') j--
        if (j > last + 1 && line.substring(last + 1, j).any { it.isDigit() }) last = j - 1
        return line.substring(0, first) + FSI + line.substring(first, last + 1) + PDI + line.substring(last + 1)
    }
}
