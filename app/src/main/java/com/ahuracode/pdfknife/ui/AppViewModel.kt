package com.ahuracode.pdfknife.ui

import android.app.Application
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.ahuracode.pdfknife.auto.AutoController
import com.ahuracode.pdfknife.auto.AutoPhase
import com.ahuracode.pdfknife.core.FileStore
import com.ahuracode.pdfknife.core.PdfKnife
import com.ahuracode.pdfknife.core.PickedFile
import com.ahuracode.pdfknife.core.RunResult
import com.ahuracode.pdfknife.tools.BuildResult
import com.ahuracode.pdfknife.tools.FormState
import com.ahuracode.pdfknife.tools.OutputTarget
import com.ahuracode.pdfknife.tools.ArgBuilder
import com.ahuracode.pdfknife.tools.ArgKind
import com.ahuracode.pdfknife.tools.ToolSpecs
import com.ahuracode.pdfknife.log.AppLog
import com.ahuracode.pdfknife.log.FileInfo
import com.ahuracode.pdfknife.log.LogEntry
import com.ahuracode.pdfknife.log.LogFilter
import com.ahuracode.pdfknife.log.LogMarkdown
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

sealed class Screen {
    data object Home : Screen()
    data class Tool(val cmd: String) : Screen()
    data object Raw : Screen()
    data object About : Screen()
    data class Output(val key: String) : Screen()
    data class Help(val anchor: String? = null) : Screen()
    data object Logs : Screen()
    data class LogDetail(val id: String) : Screen()
    data object Settings : Screen()
    data object Auto : Screen()
}

/** Result of a run plus the files it was expected to produce. */
data class ToolRun(val result: RunResult, val outputs: List<OutputTarget>)

class AppViewModel(app: Application) : AndroidViewModel(app) {
    val backStack = mutableStateListOf<Screen>(Screen.Home)
    val current: Screen get() = backStack.last()

    var currentPdf by mutableStateOf<PickedFile?>(null)
        private set
    var busyKey by mutableStateOf<String?>(null)
    val runs = mutableStateMapOf<String, ToolRun>()
    var message by mutableStateOf<String?>(null)

    var rawArgs by mutableStateOf("")
    val rawFiles = mutableStateListOf<File>()

    private val forms = HashMap<String, FormState>()

    /** Smart Auto Remove flow state. */
    val auto = AutoController(app, viewModelScope)

    /** Open Smart Auto Remove, starting from the current PDF. */
    fun openAuto() {
        if (auto.input == null || auto.phase == AutoPhase.SETUP) auto.input = currentPdf ?: auto.input
        navigate(Screen.Auto)
    }

    /** Filters of the Logs screen (kept while navigating). */
    var logFilter by mutableStateOf(LogFilter())

    init {
        AppLog.init(app)
        FileStore.cleanup(app)
        refreshRawFiles()
    }

    fun navigate(s: Screen) { backStack.add(s) }
    fun back(): Boolean = if (backStack.size > 1) { backStack.removeAt(backStack.lastIndex); true } else false

    fun form(cmd: String): FormState = forms.getOrPut(cmd) {
        FormState(ToolSpecs.byCmd(cmd)!!)
    }.also { it.applyDefaultInput(currentPdf) }

    fun importFile(uri: Uri, onDone: (PickedFile) -> Unit) {
        viewModelScope.launch {
            try {
                val f = withContext(Dispatchers.IO) { FileStore.import(getApplication(), uri) }
                AppLog.d("File opened", "${f.name} (${LogMarkdown.size(f.file.length())})")
                onDone(f)
            } catch (e: Exception) {
                AppLog.e("Could not open file", e, uri.toString())
                message = "⚠ ${e.message ?: e}"
            }
        }
    }

    fun selectCurrentPdf(f: PickedFile?) {
        val old = currentPdf
        currentPdf = f
        // Replace the old default input in every form that still uses it.
        forms.values.forEach { form ->
            form.args.forEach { a ->
                if (a.spec.kind == ArgKind.IN_FILE && a.spec.mime == "application/pdf" && (a.file == null || a.file == old)) {
                    a.file = f
                }
            }
        }
    }

    fun runTool(cmd: String, onError: (BuildResult.Error) -> Unit) {
        val form = form(cmd)
        val ctx = getApplication<Application>()
        val runDir = FileStore.newRunDir(ctx)
        when (val b = ArgBuilder.build(form, runDir)) {
            is BuildResult.Error -> onError(b)
            is BuildResult.Ok -> execute(cmd, b.args, b.outputs)
        }
    }

    fun runHelp(cmd: String) = execute(cmd, listOf(cmd, "--help"), emptyList())

    fun runRaw() {
        val args = ArgBuilder.splitArgs(rawArgs)
        execute(RAW_KEY, args, emptyList()) { refreshRawFiles() }
    }

    private fun execute(key: String, args: List<String>, outputs: List<OutputTarget>, after: () -> Unit = {}) {
        if (busyKey != null) return
        busyKey = key
        viewModelScope.launch {
            try {
                val before = withContext(Dispatchers.IO) { referencedFiles(args).filter { it.isFile }.map { it to it.length() } }
                val r = PdfKnife.run(getApplication(), args)
                runs[key] = ToolRun(r, outputs)
                withContext(Dispatchers.IO) {
                    val inputs = before.map { (f, size) -> FileInfo("input", f.name, size, f.absolutePath) }
                    val declared = outputs.map { it.file }
                    val created = referencedFiles(args).filter { f -> f.isFile && before.none { it.first == f } && f !in declared }
                    val outs = (declared + created).distinct().map { f ->
                        if (f.isFile) FileInfo("output", f.name, f.length(), f.absolutePath)
                        else FileInfo(if (r.exitCode == 0) "output (missing)" else "output (not written)", f.name, null, f.absolutePath)
                    }
                    val tool = if (key == RAW_KEY) "raw: " + (args.firstOrNull { !it.startsWith("-") } ?: "pdf-knife") else key
                    AppLog.run(tool, args, r.exitCode, r.output, r.truncated, r.durationMs, inputs + outs)
                }
            } catch (t: Throwable) {
                AppLog.e("Run failed: $key", t)
                message = "⚠ ${t.message ?: t}"
            } finally {
                busyKey = null
                after()
            }
        }
    }

    /** Absolute paths mentioned in an argument vector (`/x`, `--flag=/x`). */
    private fun referencedFiles(args: List<String>): List<File> = args.mapNotNull { a ->
        val v = if (a.startsWith("-") && a.contains('=')) a.substringAfter('=') else a
        if (v.startsWith("/")) File(v) else null
    }.distinct()

    // ------------------------------------------------------------ logs ----

    fun filteredLogs(): List<LogEntry> {
        val now = System.currentTimeMillis()
        return AppLog.entries.filter { logFilter.matches(it, now) }
    }

    /** Write a Markdown export into the cache (for Share / Save). */
    fun exportMarkdown(entries: List<LogEntry>, filter: String, name: String): File {
        val dir = File(getApplication<Application>().cacheDir, "exports").apply { mkdirs() }
        val f = File(dir, FileStore.sanitize(name))
        f.writeText(LogMarkdown.document(entries, filter, AppLog.env))
        AppLog.i("Logs exported", "${entries.size} entries → ${f.name}")
        return f
    }

    fun exportName(suffix: String): String =
        "pdf-knife-log-" + java.text.SimpleDateFormat("yyyyMMdd-HHmmss", java.util.Locale.US).format(java.util.Date()) + suffix + ".md"

    fun refreshRawFiles() {
        val dir = FileStore.rawDir(getApplication())
        rawFiles.clear()
        rawFiles.addAll(dir.listFiles()?.filter { it.isFile }?.sortedByDescending { it.lastModified() } ?: emptyList())
    }

    fun rawOutputPath(name: String): String = File(FileStore.rawDir(getApplication()), FileStore.sanitize(name)).absolutePath

    fun deleteRawFile(f: File) { f.delete(); refreshRawFiles() }

    companion object {
        const val RAW_KEY = "__raw__"
    }
}
