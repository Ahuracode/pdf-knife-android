package com.ahuracode.pdfknife.auto

import org.json.JSONArray
import org.json.JSONObject

/** One feature's contribution (w·f) to a candidate's logistic score. */
data class AutoReason(val feature: String, val contribution: Double)

/** One occurrence box of a candidate, in PDF points (origin bottom-left). */
data class AutoBox(val page: Int, val x0: Double, val y0: Double, val x1: Double, val y1: Double)

data class AutoCandidate(
    val id: String,
    val group: String,
    val kind: String,
    val band: String,
    val confidence: Double,
    val pModel: Double,
    val topsis: Double,
    val selected: Boolean,
    val pages: List<Int>,
    val coverage: Double,
    val occurrences: Int,
    val text: String,
    val vetoed: String?,
    val reasons: List<AutoReason>,
    val boxes: List<AutoBox>,
) {
    val recommended: Boolean get() = band == "auto"
}

data class AutoVerification(
    val passed: Boolean,
    val parses: Boolean,
    val pagesBefore: Int,
    val pagesAfter: Int,
    val bodyBlocksChanged: Int,
    val bodyTextRunsChanged: Int,
    val bodyTextIntact: Boolean,
    val removedStrings: List<String>,
    val unexpected: List<String>,
)

data class AutoStep(val pass: Int, val candidate: String, val strategy: String)

data class AutoResult(
    val dryRun: Boolean,
    val nothingSelected: Boolean,
    val output: String?,
    val passes: Int,
    val rolledBack: List<Int>,
    val chosen: List<AutoStep>,
    val removedPerPage: Map<Int, List<String>>,
    val verification: AutoVerification?,
)

data class AutoReport(
    val pages: Int,
    val pageBoxes: List<DoubleArray>,
    val candidates: List<AutoCandidate>,
    val analysisSummary: String,
    val ahpCr: Double,
    val result: AutoResult,
) {
    fun byId(id: String) = candidates.firstOrNull { it.id == id }

    companion object {
        fun parse(json: String): AutoReport = parse(JSONObject(json))

        private fun JSONArray?.ints(): List<Int> = if (this == null) emptyList() else List(length()) { getInt(it) }
        private fun JSONArray?.strings(): List<String> = if (this == null) emptyList() else List(length()) { optString(it) }

        fun parse(o: JSONObject): AutoReport {
            val boxes = o.optJSONArray("page_boxes")
            val pageBoxes = List(boxes?.length() ?: 0) { i ->
                val b = boxes!!.optJSONArray(i)
                if (b == null || b.length() != 4) doubleArrayOf(0.0, 0.0, 612.0, 792.0) else DoubleArray(4) { b.getDouble(it) }
            }
            val ca = o.optJSONArray("candidates") ?: JSONArray()
            val cands = List(ca.length()) { i ->
                val c = ca.getJSONObject(i)
                val rs = c.optJSONArray("reasons") ?: JSONArray()
                val bx = c.optJSONArray("boxes") ?: JSONArray()
                AutoCandidate(
                    id = c.getString("id"),
                    group = c.optString("group"),
                    kind = c.optString("kind"),
                    band = c.optString("band"),
                    confidence = c.optDouble("confidence", 0.0),
                    pModel = c.optDouble("p_model", 0.0),
                    topsis = c.optDouble("topsis", 0.0),
                    selected = c.optBoolean("selected"),
                    pages = c.optJSONArray("pages").ints(),
                    coverage = c.optDouble("coverage", 0.0),
                    occurrences = c.optInt("occurrences"),
                    text = c.optString("text"),
                    vetoed = if (c.isNull("vetoed")) null else c.optString("vetoed"),
                    reasons = List(rs.length()) { r -> rs.getJSONObject(r).let { AutoReason(it.optString("feature"), it.optDouble("contribution")) } },
                    boxes = (0 until bx.length()).mapNotNull { k ->
                        val b = bx.getJSONObject(k)
                        val r = b.optJSONArray("bbox") ?: return@mapNotNull null
                        AutoBox(b.optInt("page"), r.getDouble(0), r.getDouble(1), r.getDouble(2), r.getDouble(3))
                    },
                )
            }
            val a = o.optJSONObject("analysis")
            val summary = if (a == null) "" else buildString {
                append("pages ${a.optInt("pages")} · operators ${a.optInt("operators")} · blocks ${a.optInt("blocks")} · ")
                append("text runs ${a.optInt("text_runs")} · fonts ${a.optJSONArray("fonts")?.length() ?: 0} · ")
                append("images ${a.optInt("images_drawn")} · annotations ${a.optInt("annotations")} · outline ${a.optInt("outline_entries")}")
            }
            val r = o.optJSONObject("result") ?: JSONObject()
            val v = r.optJSONObject("verification")
            val rpp = r.optJSONObject("removed_per_page")
            val removed = HashMap<Int, List<String>>()
            rpp?.keys()?.forEach { k -> removed[k.toIntOrNull() ?: 0] = rpp.optJSONArray(k).strings() }
            val ch = r.optJSONArray("chosen") ?: JSONArray()
            val result = AutoResult(
                dryRun = r.optBoolean("dry_run", true),
                nothingSelected = r.optBoolean("nothing_selected"),
                output = if (r.has("output")) r.optString("output") else null,
                passes = r.optInt("passes"),
                rolledBack = r.optJSONArray("rolled_back_passes").ints(),
                chosen = List(ch.length()) { i -> ch.getJSONObject(i).let { AutoStep(it.optInt("pass"), it.optString("candidate"), it.optString("strategy")) } },
                removedPerPage = removed.toSortedMap(),
                verification = v?.let {
                    AutoVerification(
                        passed = it.optBoolean("passed"),
                        parses = it.optBoolean("output_parses"),
                        pagesBefore = it.optInt("page_count_before"),
                        pagesAfter = it.optInt("page_count_after"),
                        bodyBlocksChanged = it.optInt("body_blocks_changed"),
                        bodyTextRunsChanged = it.optInt("body_text_runs_changed"),
                        bodyTextIntact = it.optBoolean("body_text_intact"),
                        removedStrings = it.optJSONArray("removed_strings").strings(),
                        unexpected = it.optJSONArray("unexpected_text_changes").strings(),
                    )
                },
            )
            return AutoReport(
                pages = o.optInt("pages"),
                pageBoxes = pageBoxes,
                candidates = cands,
                analysisSummary = summary,
                ahpCr = o.optJSONObject("engine")?.optDouble("ahp_consistency_ratio", 0.0) ?: 0.0,
                result = result,
            )
        }
    }
}

/** Persian / English labels for groups, bands and features (kept in code so the guide and UI agree). */
object AutoLabels {
    private val groups = mapOf(
        "repeated_form" to ("بلوک تکراری (Form XObject)" to "Repeated block (Form XObject)"),
        "repeated_image" to ("تصویر/لوگوی تکراری" to "Repeated image / logo"),
        "repeated_text" to ("متن تکراری" to "Repeated text"),
        "repeated_graphic" to ("گرافیک تکراری" to "Repeated graphic"),
        "repeated_block" to ("بلوک تکراری" to "Repeated block"),
        "page_number" to ("شماره صفحه" to "Page numbers"),
        "running_text" to ("متن متغیر سرصفحه/پاصفحه" to "Varying header/footer text"),
        "tagged_watermark" to ("واترمارک برچسب‌دار (Artifact/OCG)" to "Tagged watermark (Artifact/OCG)"),
        "annotation" to ("مهر / حاشیه‌نویسی" to "Stamp / annotation"),
        "transparent_or_rotated" to ("متن/شکل شفاف یا مورب" to "Transparent or rotated mark"),
        "single_mark" to ("نشانه تک‌صفحه‌ای" to "Single-page mark"),
    )
    private val features = mapOf(
        "coverage" to ("پوشش صفحات" to "page coverage"),
        "repeated" to ("تکرار در صفحات" to "repeated on pages"),
        "position_consistency" to ("ثبات موقعیت" to "same position"),
        "header_footer_band" to ("در نوار سرصفحه/پاصفحه" to "in header/footer band"),
        "area_share" to ("سهم مساحت" to "area share"),
        "transparency" to ("شفافیت" to "transparency"),
        "rotation" to ("چرخش مورب" to "diagonal rotation"),
        "artifact_tag" to ("برچسب Artifact/Watermark" to "Artifact/Watermark tag"),
        "ocg_watermark_layer" to ("لایه OCG واترمارک" to "watermark OCG layer"),
        "identical_stream" to ("محتوای یکسان" to "identical content"),
        "text_pattern" to ("الگوی URL/ایمیل/کلیدواژه" to "URL/e-mail/keyword pattern"),
        "color_contrast" to ("رنگ متفاوت با متن اصلی" to "colour differs from body"),
        "font_differs" to ("فونت متفاوت با متن اصلی" to "font differs from body"),
        "draw_order_extreme" to ("اول/آخر رسم شده" to "drawn first/last"),
        "inside_body_clip" to ("درون ناحیه متن اصلی" to "inside body region"),
        "varies_per_page" to ("در هر صفحه فرق دارد" to "varies per page"),
        "annotation_stamp" to ("مهر/حاشیه‌نویسی" to "stamp annotation"),
        "page_number" to ("شماره صفحه" to "page number"),
        "large_opaque_area" to ("ناحیه بزرگ مات" to "large opaque area"),
        "soft_mask" to ("ماسک نرم (SMask)" to "soft mask"),
    )
    private val vetoes = mapOf(
        "page_numbers_off" to ("شماره صفحه (کلید خاموش)" to "page numbers (switch off)"),
        "varies_per_page" to ("محتوای متغیر — محافظت از متن اصلی" to "varying content — body protected"),
        "inside_body_clip" to ("درون متن اصلی — محافظت‌شده" to "inside body — protected"),
        "large_opaque_area" to ("ناحیه بزرگ مات — محافظت‌شده" to "large opaque area — protected"),
    )
    private val strategies = mapOf(
        "drop-block" to ("حذف بلوک" to "drop block"),
        "strip-paint" to ("حذف عملگرهای رسم" to "strip painting operators"),
        "empty-xobject" to ("خالی کردن XObject" to "empty XObject"),
        "remove-annotation" to ("حذف حاشیه‌نویسی" to "remove annotation"),
        "core-stream-search" to ("جستجوی جریان (هسته)" to "core stream search"),
        "core-detectors" to ("آشکارسازهای هسته" to "core detectors"),
    )

    private fun pick(m: Map<String, Pair<String, String>>, k: String, fa: Boolean) = m[k]?.let { if (fa) it.first else it.second } ?: k
    fun group(k: String, fa: Boolean) = pick(groups, k, fa)
    fun feature(k: String, fa: Boolean) = pick(features, k, fa)
    fun veto(k: String, fa: Boolean) = pick(vetoes, k, fa)
    fun strategy(k: String, fa: Boolean) = pick(strategies, k, fa)

    /** "2-16" style page list. */
    fun pageList(p: List<Int>): String {
        val s = p.sorted()
        val out = ArrayList<String>()
        var i = 0
        while (i < s.size) {
            var j = i
            while (j + 1 < s.size && s[j + 1] == s[j] + 1) j++
            out += if (j > i) "${s[i]}–${s[j]}" else "${s[i]}"
            i = j + 1
        }
        return out.joinToString(", ")
    }
}
