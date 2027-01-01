package com.ahuracode.pdfknife

import com.ahuracode.pdfknife.core.PickedFile
import com.ahuracode.pdfknife.tools.ArgBuilder
import com.ahuracode.pdfknife.tools.ArgKind
import com.ahuracode.pdfknife.tools.ArgState
import com.ahuracode.pdfknife.tools.BuildResult
import com.ahuracode.pdfknife.tools.FormState
import com.ahuracode.pdfknife.tools.NumberType
import com.ahuracode.pdfknife.tools.ToolSpecs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import java.io.File

/**
 * Fills EVERY option of EVERY tool form the way a user would, builds the argument vector with
 * the app's real ArgBuilder and writes it to build/ui-argv/samples.json together with the value
 * each clap argument must receive. CI then parses every sample with the original clap definition
 * (android-bridge/tests/ui_argv.rs) — proving each of the 166 options + --password is reachable
 * from the UI and lands in the right clap argument with the right value.
 */
class ArgBuilderAllOptionsTest {

    private fun fill(cmd: String, a: ArgState, runDir: File, expect: MutableMap<String, List<String>>) {
        val s = a.spec
        when (s.kind) {
            ArgKind.IN_FILE -> {
                val p = "/samples/$cmd/${s.id} file.pdf"
                a.file = PickedFile("${s.id}.pdf", p); expect[s.id] = listOf(p)
            }
            ArgKind.IN_FILES -> {
                val ps = listOf("/samples/$cmd/a.pdf", "/samples/$cmd/-b.pdf")
                ps.forEach { a.files.add(PickedFile(File(it).name, it)) }; expect[s.id] = ps
            }
            ArgKind.OUT_FILE, ArgKind.OUT_FILE_OPT -> {
                a.checked = true; a.text = "${s.id} out"
                expect[s.id] = listOf(File(runDir, ArgBuilder.outName(a)).absolutePath)
            }
            ArgKind.INT -> { val v = s.choices.lastOrNull() ?: "7"; a.text = v; expect[s.id] = listOf(v) }
            ArgKind.FLOAT -> { a.text = "0.25"; expect[s.id] = listOf("0.25") }
            ArgKind.TEXT -> {
                val v = when {
                    s.secret -> "pw -secret"
                    s.choices.isNotEmpty() -> s.choices.last()
                    else -> "-v ${s.id} | x"
                }
                a.text = v; expect[s.id] = listOf(v)
            }
            ArgKind.SWITCH -> { a.checked = true; expect[s.id] = listOf("true") }
            ArgKind.LIST -> {
                val vs = if (s.number == NumberType.INT) listOf("3", "1") else listOf("-a b", "c")
                a.list.addAll(vs); expect[s.id] = vs
            }
            ArgKind.FIXED -> {
                val vs = if (s.number == NumberType.INT) listOf("4", "9") else listOf("-1.5", "2", "3.25", "4").take(s.n)
                vs.forEachIndexed { i, v -> a.fixed[i] = v }; expect[s.id] = vs
            }
        }
    }

    @Test
    fun everyOptionOfEveryToolBuildsTheExpectedArgv() {
        val runDir = File("/samples/run")
        val samples = StringBuilder("{\"samples\":[\n")
        var options = 0
        ToolSpecs.tools.forEachIndexed { ti, tool ->
            val form = FormState(tool)
            val expect = linkedMapOf<String, List<String>>()
            (form.args + form.globals).forEach { fill(tool.cmd, it, runDir, expect); options++ }
            when (val b = ArgBuilder.build(form, runDir)) {
                is BuildResult.Error -> fail("${tool.cmd}: build error ${b.message}")
                is BuildResult.Ok -> {
                    assertEquals(tool.cmd, b.args.first())
                    // every option appears in the argv
                    (form.args + form.globals).forEach { a ->
                        val s = a.spec
                        if (!s.positional) assertTrue("${tool.cmd}: ${s.flag} missing in ${b.args}", b.args.any { it == s.flag || it.startsWith(s.flag + "=") })
                        else assertTrue("${tool.cmd}: positional ${s.id}", expect[s.id]!!.all { it in b.args })
                    }
                    samples.append("{\"cmd\":").append(q(tool.cmd)).append(",\"argv\":[")
                    samples.append(b.args.joinToString(",") { q(it) }).append("],\"expect\":{")
                    samples.append(expect.entries.joinToString(",") { (k, v) -> q(k) + ":[" + v.joinToString(",") { q(it) } + "]" })
                    samples.append("}}").append(if (ti < ToolSpecs.tools.lastIndex) ",\n" else "\n")
                }
            }
        }
        samples.append("]}\n")
        assertEquals(28, ToolSpecs.tools.size) // 27 upstream commands + auto-clean
        assertEquals(182 + 2 * 28, options) // 166 upstream + 16 auto-clean options + the globals --password and --lang (0.3.2) on each form
        val out = File("build/ui-argv/samples.json")
        out.parentFile.mkdirs()
        out.writeText(samples.toString())
    }

    @Test
    fun blankOptionalFieldsAreOmitted() {
        val form = FormState(ToolSpecs.byCmd("remove-watermark")!!)
        form.args.first { it.spec.id == "input" }.file = PickedFile("a.pdf", "/x/a.pdf")
        val b = ArgBuilder.build(form, File("/r")) as BuildResult.Ok
        // page has a default of 1 in the form, everything else is untouched
        assertEquals(listOf("remove-watermark", "--input=/x/a.pdf", "--output=/r/clean.pdf", "--page=1", "--opacity-threshold=0.8"), b.args)
    }

    @Test
    fun requiredValuesAreEnforced() {
        val form = FormState(ToolSpecs.byCmd("replace")!!)
        form.args.first { it.spec.id == "input" }.file = PickedFile("a.pdf", "/x/a.pdf")
        assertTrue(ArgBuilder.build(form, File("/r")) is BuildResult.Error) // --old missing
        val fixed = FormState(ToolSpecs.byCmd("page-info")!!)
        fixed.args.first { it.spec.id == "input" }.file = PickedFile("a.pdf", "/x/a.pdf")
        fixed.args.first { it.spec.id == "rect" }.fixed[0] = "1"
        assertTrue(ArgBuilder.build(fixed, File("/r")) is BuildResult.Error) // 1 of 4 values
    }

    @Test
    fun rawCommandSplitting() {
        assertEquals(listOf("analyze", "/a b.pdf", "--pages=1,2"), ArgBuilder.splitArgs("pdf-knife analyze \"/a b.pdf\" --pages=1,2"))
        assertEquals(listOf("x", "it's", "a\\b"), ArgBuilder.splitArgs("x 'it'\\''s' a\\\\b"))
        assertEquals(listOf("--stream-search=/Im* Do"), ArgBuilder.splitArgs("'--stream-search=/Im* Do'"))
        val tokens = listOf("a b", "c\"d", "e'f", "--x=-1", "\$HOME")
        assertEquals(tokens, ArgBuilder.splitArgs(tokens.joinToString(" ") { ArgBuilder.quote(it) }))
    }

    private fun q(s: String): String = buildString {
        append('"')
        for (c in s) when (c) {
            '"' -> append("\\\""); '\\' -> append("\\\\"); '\n' -> append("\\n")
            else -> if (c < ' ') append(String.format("\\u%04x", c.code)) else append(c)
        }
        append('"')
    }
}
