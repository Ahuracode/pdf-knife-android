package com.ahuracode.pdfknife.auto

import android.app.Application
import android.graphics.Bitmap
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.ahuracode.pdfknife.core.FileStore
import com.ahuracode.pdfknife.core.PdfKnife
import com.ahuracode.pdfknife.core.PickedFile
import com.ahuracode.pdfknife.log.AppLog
import com.ahuracode.pdfknife.log.FileInfo
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

enum class AutoPhase { SETUP, ANALYZING, RESULTS, APPLYING, DONE }

/** One step of the full analysis pass. */
data class AutoAnalysisStep(val label: String, val args: List<String>, var exitCode: Int? = null, var durationMs: Long = 0)

/**
 * Smart Auto Remove flow: full analysis with every core analysis tool + `auto-clean --dry-run`,
 * candidate selection, before/after previews, iterative removal (`auto-clean --select …`),
 * pixel verification outside the removed regions, and logging of everything.
 */
class AutoController(private val app: Application, private val scope: CoroutineScope) {
    var phase by mutableStateOf(AutoPhase.SETUP)
    var input by mutableStateOf<PickedFile?>(null)
    var password by mutableStateOf("")
    var includePageNumbers by mutableStateOf(false)
    var threshold by mutableStateOf("0.6")
    var band by mutableStateOf("0.12")
    var keywords by mutableStateOf("")
    var showKept by mutableStateOf(false)
    var status by mutableStateOf("")
    var error by mutableStateOf<String?>(null)
    val steps = mutableStateListOf<AutoAnalysisStep>()
    var report by mutableStateOf<AutoReport?>(null)
    val selected = mutableStateMapOf<String, Boolean>()
    var final by mutableStateOf<AutoReport?>(null)
    var output by mutableStateOf<File?>(null)
    var reportMd by mutableStateOf<File?>(null)
    var pixel by mutableStateOf<PdfRender.PixelCheck?>(null)
    var pixelUnavailable by mutableStateOf(false)
    /** candidate id → file with only that candidate removed (before/after preview) */
    private val previewFiles = HashMap<String, File>()
    val previewBusy = mutableStateMapOf<String, Boolean>()

    private var workDir: File? = null

    fun reset(keepInput: Boolean = true) {
        phase = AutoPhase.SETUP
        if (!keepInput) input = null
        steps.clear(); report = null; selected.clear(); final = null; output = null; reportMd = null
        pixel = null; pixelUnavailable = false; error = null; status = ""; previewFiles.clear(); previewBusy.clear()
    }

    private fun pw(): List<String> = if (password.isNotEmpty()) listOf("--password=$password") else emptyList()

    private fun engineArgs(): List<String> = buildList {
        threshold.trim().takeIf { it.isNotEmpty() }?.let { add("--threshold=$it") }
        band.trim().takeIf { it.isNotEmpty() }?.let { add("--band=$it") }
        if (includePageNumbers) add("--include-page-numbers")
        keywords.split(',', '\n').map { it.trim() }.filter { it.isNotEmpty() }.forEach { add("--keyword=$it") }
    }

    private suspend fun runCore(tool: String, args: List<String>, files: List<FileInfo> = emptyList(), report: String? = null): com.ahuracode.pdfknife.core.RunResult {
        val r = PdfKnife.run(app, args)
        withContext(Dispatchers.IO) {
            AppLog.run("auto: $tool", args, r.exitCode, r.output, r.truncated, r.durationMs, files, report = report)
        }
        return r
    }

    fun startAnalysis() {
        val f = input ?: return
        if (phase == AnalyzingGuard) return
        reset()
        phase = AutoPhase.ANALYZING
        val dir = FileStore.newRunDir(app).also { workDir = it }
        val p = f.path
        val all = listOf(
            AutoAnalysisStep("analyze", listOf("analyze", p, "--all-pages")),
            AutoAnalysisStep("doc-info", listOf("doc-info", p)),
            AutoAnalysisStep("list-res", listOf("list-res", p, "--all-pages")),
            AutoAnalysisStep("list-ops", listOf("list-ops", p, "--stats", "--all-pages")),
            AutoAnalysisStep("text-info", listOf("text-info", p, "--all-pages")),
            AutoAnalysisStep("page-info", listOf("page-info", p, "--rotate")),
            AutoAnalysisStep("outline", listOf("outline", p)),
            AutoAnalysisStep("list-annots", listOf("list-annots", p, "--all-pages")),
            AutoAnalysisStep("list-images", listOf("list-images", p, "--all-pages")),
            AutoAnalysisStep("font-info", listOf("font-info", p, "--all-pages")),
        )
        scope.launch {
            try {
                AppLog.i("Smart Auto Remove: analysis started", "${f.name}")
                for ((i, s) in all.withIndex()) {
                    status = "${i + 1}/${all.size + 1} · ${s.label}"
                    steps.add(s)
                    val r = runCore(s.label, s.args + pw(), listOf(FileInfo("input", f.name, f.file.length(), f.path)))
                    steps[steps.lastIndex] = s.copy(exitCode = r.exitCode, durationMs = r.durationMs)
                }
                status = "${all.size + 1}/${all.size + 1} · auto-clean --dry-run"
                val json = File(dir, "analysis.json")
                val args = listOf("auto-clean", p, "--dry-run", "--json=${json.absolutePath}") + engineArgs() + pw()
                val step = AutoAnalysisStep("auto-clean --dry-run", args)
                steps.add(step)
                val r = runCore("auto-clean (analysis)", args, listOf(FileInfo("input", f.name, f.file.length(), f.path)))
                steps[steps.lastIndex] = step.copy(exitCode = r.exitCode, durationMs = r.durationMs)
                if (r.exitCode != 0 || !json.isFile) {
                    error = r.output.lineSequence().filter { it.startsWith("Error") || it.startsWith("PANIC") }.joinToString("\n").ifEmpty { r.output.takeLast(600) }
                    phase = AutoPhase.SETUP
                    return@launch
                }
                val rep = withContext(Dispatchers.IO) { AutoReport.parse(json.readText()) }
                report = rep
                selected.clear()
                rep.candidates.forEach { selected[it.id] = it.recommended }
                phase = AutoPhase.RESULTS
            } catch (t: Throwable) {
                AppLog.e("Smart Auto Remove: analysis failed", t)
                error = t.message ?: t.toString()
                phase = AutoPhase.SETUP
            }
        }
    }

    fun selectRecommended() {
        report?.candidates?.forEach { selected[it.id] = it.recommended }
    }

    fun selectedIds(): List<String> = report?.candidates?.filter { selected[it.id] == true }?.map { it.id } ?: emptyList()

    /** Render the page [page] (1-based) of the input and of a copy with only candidate [id] removed. */
    fun preview(id: String, page: Int, width: Int, onDone: (Bitmap?, Bitmap?) -> Unit) {
        val f = input ?: return
        val dir = workDir ?: return
        scope.launch {
            previewBusy[id] = true
            try {
                val after = previewFiles[id] ?: kotlin.run {
                    val out = File(dir, "preview-$id.pdf")
                    val args = listOf("auto-clean", f.path, "-o", out.absolutePath, "--select=$id", "--max-passes=1") + engineArgs() + pw()
                    val r = runCore("auto-clean (preview $id)", args)
                    if (r.exitCode == 0 && out.isFile) out.also { previewFiles[id] = it } else null
                }
                val bmps = withContext(Dispatchers.Default) {
                    PdfRender.render(f.file, page - 1, width) to after?.let { PdfRender.render(it, page - 1, width) }
                }
                onDone(bmps.first, bmps.second)
            } catch (t: Throwable) {
                AppLog.e("Smart Auto Remove: preview failed", t, id)
                onDone(null, null)
            } finally {
                previewBusy[id] = false
            }
        }
    }

    fun thumbnail(c: AutoCandidate, width: Int, onDone: (Bitmap?) -> Unit) {
        val f = input ?: return
        val rep = report ?: return
        val box = c.boxes.firstOrNull() ?: return onDone(null)
        scope.launch {
            val bmp = withContext(Dispatchers.Default) {
                val page = rep.pageBoxes.getOrNull(box.page - 1) ?: doubleArrayOf(0.0, 0.0, 612.0, 792.0)
                PdfRender.render(f.file, box.page - 1, width)?.let { PdfRender.crop(it, box, page) }
            }
            onDone(bmp)
        }
    }

    fun apply() {
        val f = input ?: return
        val rep = report ?: return
        val ids = selectedIds()
        if (ids.isEmpty()) return
        val dir = workDir ?: FileStore.newRunDir(app).also { workDir = it }
        phase = AutoPhase.APPLYING
        status = ""
        scope.launch {
            try {
                val base = f.name.substringBeforeLast('.')
                val out = File(dir, FileStore.sanitize("$base-clean.pdf"))
                val json = File(dir, "result.json")
                val md = File(dir, FileStore.sanitize("$base-auto-report.md"))
                status = "auto-clean --select ${ids.joinToString(",")}"
                val args = listOf("auto-clean", f.path, "-o", out.absolutePath, "--select=${ids.joinToString(",")}", "--max-passes=5",
                    "--json=${json.absolutePath}", "--report=${md.absolutePath}") + engineArgs() + pw()
                val r = PdfKnife.run(app, args)
                val parsed = if (r.exitCode == 0 && json.isFile) withContext(Dispatchers.IO) { AutoReport.parse(json.readText()) } else null
                // pixel comparison outside the removed regions
                var pc: PdfRender.PixelCheck? = null
                if (parsed != null && out.isFile) {
                    status = "pixel check"
                    val removedBoxes = parsed.candidates.filter { it.id in ids }.flatMap { c ->
                        c.boxes.filter { b -> parsed.result.removedPerPage[b.page]?.contains(c.id) == true }
                    }
                    pc = withContext(Dispatchers.Default) { PdfRender.pixelCheck(f.file, out, removedBoxes, rep.pageBoxes) }
                }
                pixel = pc
                pixelUnavailable = pc == null
                val pixelLine = pc?.let {
                    "\n## Pixel check / مقایسه پیکسلی\n\n- Pages rendered: ${it.pagesChecked}\n- Changed pixels outside removed regions: ${it.changedOutside} of ${it.pixelsOutside} (worst page ${it.worstPage}: ${"%.4f".format(it.worstShare * 100)} %)\n- **OK: ${it.ok}**\n"
                } ?: "\n## Pixel check / مقایسه پیکسلی\n\n- Not available (the page could not be rendered, e.g. encrypted input).\n"
                if (md.isFile) md.appendText(pixelLine)
                val mdText = if (md.isFile) md.readText() else null
                withContext(Dispatchers.IO) {
                    val files = listOf(FileInfo("input", f.name, f.file.length(), f.path)) +
                        listOf(out, json, md).map { FileInfo(if (it.isFile) "output" else "output (not written)", it.name, if (it.isFile) it.length() else null, it.absolutePath) }
                    AppLog.run("auto-clean", args, r.exitCode, r.output, r.truncated, r.durationMs, files, report = mdText)
                }
                if (parsed == null) {
                    error = r.output.lineSequence().filter { it.startsWith("Error") || it.startsWith("PANIC") }.joinToString("\n").ifEmpty { r.output.takeLast(600) }
                    phase = AutoPhase.RESULTS
                    return@launch
                }
                final = parsed
                output = out.takeIf { it.isFile }
                reportMd = md.takeIf { it.isFile }
                phase = AutoPhase.DONE
            } catch (t: Throwable) {
                AppLog.e("Smart Auto Remove: removal failed", t)
                error = t.message ?: t.toString()
                phase = AutoPhase.RESULTS
            }
        }
    }

    companion object {
        private val AnalyzingGuard = AutoPhase.ANALYZING
    }
}
