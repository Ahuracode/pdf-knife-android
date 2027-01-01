package com.ahuracode.pdfknife.auto

import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import java.io.File

/** Page rendering with the platform PdfRenderer (previews, thumbnails, pixel verification). */
object PdfRender {
    /** Render page [index] (0-based) at [width] px; null if the file cannot be rendered (e.g. encrypted). */
    fun render(file: File, index: Int, width: Int): Bitmap? {
        var out: Bitmap? = null
        try {
            ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY).use { fd ->
                PdfRenderer(fd).use { r ->
                    if (index >= 0 && index < r.pageCount) {
                        r.openPage(index).use { p ->
                            val h = (width.toDouble() * p.height / p.width).toInt().coerceAtLeast(1)
                            val bmp = Bitmap.createBitmap(width, h, Bitmap.Config.ARGB_8888)
                            bmp.eraseColor(Color.WHITE)
                            p.render(bmp, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                            out = bmp
                        }
                    }
                }
            }
        } catch (t: Throwable) {
            out = null
        }
        return out
    }

    fun pageCount(file: File): Int = try {
        ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY).use { fd -> PdfRenderer(fd).use { it.pageCount } }
    } catch (t: Throwable) {
        -1
    }

    /** Pixel rectangle of a PDF box on a bitmap rendered from a page whose box is [page] (x0,y0,x1,y1). */
    fun toPixels(box: AutoBox, page: DoubleArray, bmp: Bitmap, pad: Int = 2): IntArray {
        val sx = bmp.width / (page[2] - page[0]).coerceAtLeast(1.0)
        val sy = bmp.height / (page[3] - page[1]).coerceAtLeast(1.0)
        val l = ((box.x0 - page[0]) * sx).toInt() - pad
        val r = ((box.x1 - page[0]) * sx).toInt() + pad
        val t = ((page[3] - box.y1) * sy).toInt() - pad
        val b = ((page[3] - box.y0) * sy).toInt() + pad
        return intArrayOf(l.coerceIn(0, bmp.width), t.coerceIn(0, bmp.height), r.coerceIn(0, bmp.width), b.coerceIn(0, bmp.height))
    }

    /** Crop the region of [box] (with some context) for a thumbnail. */
    fun crop(bmp: Bitmap, box: AutoBox, page: DoubleArray): Bitmap? {
        val r = toPixels(box, page, bmp, pad = 6)
        val w = r[2] - r[0]
        val h = r[3] - r[1]
        if (w < 2 || h < 2) return null
        return Bitmap.createBitmap(bmp, r[0], r[1], w, h)
    }

    data class PixelCheck(val pagesChecked: Int, val changedOutside: Long, val pixelsOutside: Long, val worstPage: Int, val worstShare: Double) {
        val share: Double get() = if (pixelsOutside == 0L) 0.0 else changedOutside.toDouble() / pixelsOutside
        /** Anti-aliasing at the edges of removed regions can flip a few pixels; more than 0.2 % is suspicious. */
        val ok: Boolean get() = worstShare <= 0.002
    }

    /**
     * Compare every page of [before] and [after] at [width] px and count pixels that changed
     * outside the removed regions ([removed] boxes, padded). Null when rendering is not possible.
     */
    fun pixelCheck(before: File, after: File, removed: List<AutoBox>, pageBoxes: List<DoubleArray>, width: Int = 360): PixelCheck? {
        val n = pageCount(before)
        if (n <= 0 || pageCount(after) != n) return null
        var changed = 0L
        var total = 0L
        var worst = 0.0
        var worstPage = 0
        for (i in 0 until n) {
            val a = render(before, i, width) ?: return null
            val b = render(after, i, width) ?: return null
            if (a.width != b.width || a.height != b.height) return null
            val page = pageBoxes.getOrNull(i) ?: doubleArrayOf(0.0, 0.0, 612.0, 792.0)
            val masks = removed.filter { it.page == i + 1 }.map { toPixels(it, page, a, pad = 4) }
            val pa = IntArray(a.width * a.height)
            val pb = IntArray(b.width * b.height)
            a.getPixels(pa, 0, a.width, 0, 0, a.width, a.height)
            b.getPixels(pb, 0, b.width, 0, 0, b.width, b.height)
            var pc = 0L
            var pt = 0L
            for (y in 0 until a.height) {
                for (x in 0 until a.width) {
                    if (masks.any { m -> x >= m[0] && x < m[2] && y >= m[1] && y < m[3] }) continue
                    pt++
                    val p = pa[y * a.width + x]
                    val q = pb[y * a.width + x]
                    val d = Math.abs(Color.red(p) - Color.red(q)) + Math.abs(Color.green(p) - Color.green(q)) + Math.abs(Color.blue(p) - Color.blue(q))
                    if (d > 48) pc++
                }
            }
            a.recycle(); b.recycle()
            changed += pc
            total += pt
            val s = if (pt == 0L) 0.0 else pc.toDouble() / pt
            if (s > worst) { worst = s; worstPage = i + 1 }
        }
        return PixelCheck(n, changed, total, worstPage, worst)
    }
}
