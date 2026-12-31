package com.ahuracode.pdfknife.tools

import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.core.FileStore
import java.io.File

/**
 * Turns a filled form into the exact argument vector of the original CLI:
 *   pdf-knife <cmd> <positionals…> --flag=value … --switch … --list=a --list=b … --fixed a b c d
 * Values are attached with `=` so that values beginning with '-' (e.g. "-1-3", "-10")
 * and values containing spaces are passed verbatim to clap.
 */
object ArgBuilder {

    /** Arguments without file paths resolved (for the command preview). */
    fun preview(form: FormState): String {
        val tokens = mutableListOf("pdf-knife", form.tool.cmd)
        val pos = mutableListOf<String>()
        val opt = mutableListOf<String>()
        (form.args + form.globals).forEach { a ->
            val s = a.spec
            when (s.kind) {
                ArgKind.IN_FILE -> a.file?.let { put(s, it.name, pos, opt) } ?: if (s.required) put(s, "<${s.id}>", pos, opt) else Unit
                ArgKind.IN_FILES -> if (a.files.isEmpty()) pos += "<${s.id}…>" else a.files.forEach { pos += it.name }
                ArgKind.OUT_FILE -> put(s, outName(a), pos, opt)
                ArgKind.OUT_FILE_OPT -> if (a.checked) put(s, outName(a), pos, opt)
                ArgKind.INT, ArgKind.FLOAT -> a.text.trim().takeIf { it.isNotEmpty() }?.let { opt += "${s.flag}=$it" }
                ArgKind.TEXT -> if (a.text.isNotEmpty()) opt += "${s.flag}=" + (if (s.secret) "••••" else a.text)
                ArgKind.SWITCH -> if (a.checked) opt += s.flag!!
                ArgKind.LIST -> a.list.filter { it.isNotEmpty() }.forEach { opt += "${s.flag}=$it" }
                ArgKind.FIXED -> if (a.fixed.any { it.isNotBlank() }) {
                    opt += s.flag!!
                    opt += a.fixed.map { it.trim() }
                }
            }
        }
        return (tokens + pos + opt).joinToString(" ") { quote(it) }
    }

    fun build(form: FormState, runDir: File): BuildResult {
        val pos = mutableListOf<String>()
        val opt = mutableListOf<String>()
        val outputs = mutableListOf<OutputTarget>()
        for (a in form.args + form.globals) {
            val s = a.spec
            when (s.kind) {
                ArgKind.IN_FILE -> {
                    val f = a.file
                    if (f == null) {
                        if (s.required) return BuildResult.Error(R.string.missing_value, s.label)
                    } else put(s, f.path, pos, opt)
                }
                ArgKind.IN_FILES -> {
                    if (a.files.isEmpty() && s.required) return BuildResult.Error(R.string.missing_value, s.label)
                    a.files.forEach { pos += it.path }
                }
                ArgKind.OUT_FILE, ArgKind.OUT_FILE_OPT -> {
                    if (s.kind == ArgKind.OUT_FILE || a.checked) {
                        val name = outName(a)
                        val f = File(runDir, name)
                        outputs += OutputTarget(f, name)
                        put(s, f.absolutePath, pos, opt)
                    }
                }
                ArgKind.INT, ArgKind.FLOAT -> {
                    val t = a.text.trim()
                    if (t.isEmpty()) {
                        if (s.required) return BuildResult.Error(R.string.missing_value, s.label)
                    } else {
                        val ok = if (s.kind == ArgKind.INT) t.toLongOrNull() != null else t.toDoubleOrNull() != null
                        if (!ok) return BuildResult.Error(R.string.invalid_number, s.label)
                        opt += "${s.flag}=$t"
                    }
                }
                ArgKind.TEXT -> {
                    if (a.text.isEmpty()) {
                        if (s.required && !s.allowEmpty) return BuildResult.Error(R.string.missing_value, s.label)
                    } else opt += "${s.flag}=${a.text}"
                }
                ArgKind.SWITCH -> if (a.checked) opt += s.flag!!
                ArgKind.LIST -> {
                    for (v in a.list) {
                        if (v.isEmpty()) continue
                        if (s.number == NumberType.INT && v.trim().toLongOrNull() == null)
                            return BuildResult.Error(R.string.invalid_number, s.label)
                        opt += "${s.flag}=" + (if (s.number != null) v.trim() else v)
                    }
                }
                ArgKind.FIXED -> {
                    val vals = a.fixed.map { it.trim() }
                    if (vals.any { it.isNotEmpty() }) {
                        if (vals.any { it.isEmpty() }) return BuildResult.Error(R.string.fixed_incomplete, s.label, s.n)
                        val ok = vals.all { if (s.number == NumberType.INT) it.toLongOrNull() != null else it.toDoubleOrNull() != null }
                        if (!ok) return BuildResult.Error(R.string.invalid_number, s.label)
                        opt += s.flag!!
                        opt += vals
                    }
                }
            }
        }
        return BuildResult.Ok(listOf(form.tool.cmd) + pos + opt, outputs)
    }

    private fun put(s: ArgSpec, value: String, pos: MutableList<String>, opt: MutableList<String>) {
        if (s.positional) pos += value else opt += "${s.flag}=$value"
    }

    fun outName(a: ArgState): String {
        val raw = a.text.trim().ifEmpty { a.spec.default ?: "output" }
        var name = FileStore.sanitize(raw)
        if (a.spec.ext.isNotEmpty() && !name.contains('.')) name += "." + a.spec.ext
        return name
    }

    fun quote(s: String): String =
        if (s.isEmpty()) "\"\"" else if (s.any { it.isWhitespace() || it in "\"'\\|&;<>()$`*?" }) "\"" + s.replace("\\", "\\\\").replace("\"", "\\\"") + "\"" else s

    /** Shell-like split for the raw-command screen: whitespace separates, '…' and "…" group, \ escapes. */
    fun splitArgs(line: String): List<String> {
        val out = mutableListOf<String>()
        val cur = StringBuilder()
        var inToken = false
        var quote: Char? = null
        var i = 0
        while (i < line.length) {
            val c = line[i]
            when {
                quote == '\'' -> if (c == '\'') quote = null else cur.append(c)
                quote == '"' -> when (c) {
                    '"' -> quote = null
                    '\\' -> if (i + 1 < line.length && line[i + 1] in "\"\\$`") { cur.append(line[i + 1]); i++ } else cur.append(c)
                    else -> cur.append(c)
                }
                c == '\'' || c == '"' -> { quote = c; inToken = true }
                c == '\\' && i + 1 < line.length -> { cur.append(line[i + 1]); i++; inToken = true }
                c.isWhitespace() -> if (inToken) { out += cur.toString(); cur.clear(); inToken = false }
                else -> { cur.append(c); inToken = true }
            }
            i++
        }
        if (inToken) out += cur.toString()
        if (out.firstOrNull() == "pdf-knife") out.removeAt(0)
        return out
    }
}
