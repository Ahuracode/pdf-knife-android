package com.ahuracode.pdfknife.tools

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.ahuracode.pdfknife.core.PickedFile
import java.io.File

/** Editable value of one argument. */
class ArgState(val spec: ArgSpec) {
    var text by mutableStateOf(spec.default ?: "")
    var checked by mutableStateOf(false)
    var file by mutableStateOf<PickedFile?>(null)
    val files = mutableStateListOf<PickedFile>()
    val list = mutableStateListOf<String>()
    val fixed = mutableStateListOf<String>().apply { repeat(spec.n) { add("") } }
}

/** All values of one tool form (kept in the ViewModel, survives navigation and rotation). */
class FormState(val tool: ToolSpec) {
    val args: List<ArgState> = tool.args.map { ArgState(it) }
    val globals: List<ArgState> = ToolSpecs.globalArgs.map { ArgState(it) }

    /** Fill empty PDF input pickers with the app-wide "current PDF". */
    fun applyDefaultInput(current: PickedFile?) {
        if (current == null) return
        args.firstOrNull { it.spec.kind == ArgKind.IN_FILE && it.spec.mime == "application/pdf" }?.let {
            if (it.file == null) it.file = current
        }
        args.firstOrNull { it.spec.kind == ArgKind.IN_FILES }?.let {
            if (it.files.isEmpty()) it.files.add(current)
        }
    }
}

/** A file the command is expected to write. */
data class OutputTarget(val file: File, val name: String)

sealed class BuildResult {
    data class Ok(val args: List<String>, val outputs: List<OutputTarget>) : BuildResult()

    /** [message] is a string resource with one or two format args. */
    data class Error(val message: Int, val labelRes: Int, val n: Int = 0) : BuildResult()
}
