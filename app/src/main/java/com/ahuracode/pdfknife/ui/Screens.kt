package com.ahuracode.pdfknife.ui

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContract
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.filled.Build
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.core.FileStore
import com.ahuracode.pdfknife.core.NativeBridge
import com.ahuracode.pdfknife.core.PdfKnife
import com.ahuracode.pdfknife.tools.ArgBuilder
import com.ahuracode.pdfknife.tools.ToolSpecs
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.material3.LocalTextStyle
import com.ahuracode.pdfknife.core.BidiText

/** ACTION_CREATE_DOCUMENT with a per-call MIME type. Input: (suggested name, mime). */
class CreateDocumentWithMime : ActivityResultContract<Pair<String, String>, Uri?>() {
    override fun createIntent(context: Context, input: Pair<String, String>): Intent =
        Intent(Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType(input.second)
            .putExtra(Intent.EXTRA_TITLE, input.first)

    override fun parseResult(resultCode: Int, intent: Intent?): Uri? =
        if (resultCode == Activity.RESULT_OK) intent?.data else null
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AppTopBar(title: String, onBack: (() -> Unit)?, actions: @Composable () -> Unit = {}) {
    TopAppBar(
        title = { Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        navigationIcon = {
            if (onBack != null) IconButton(onClick = onBack) {
                Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back))
            }
        },
        actions = { actions() },
    )
}

// ---------------------------------------------------------------- Home ------

@Composable
fun HomeScreen(vm: AppViewModel) {
    var query by remember { mutableStateOf("") }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) vm.importFile(uri) { vm.selectCurrentPdf(it) }
    }
    val ctx = LocalContext.current
    var menu by remember { mutableStateOf(false) }
    Scaffold(topBar = {
        AppTopBar(stringResource(R.string.app_name), null) {
            IconButton(onClick = { vm.navigate(Screen.Help()) }, modifier = Modifier.testTag("home-help")) { Icon(Icons.Filled.Info, stringResource(R.string.guide)) }
            IconButton(onClick = { vm.navigate(Screen.Logs) }, modifier = Modifier.testTag("home-logs")) { Icon(Icons.AutoMirrored.Filled.List, stringResource(R.string.logs)) }
            IconButton(onClick = { vm.navigate(Screen.Raw) }, modifier = Modifier.testTag("home-raw")) { Icon(Icons.Filled.Build, stringResource(R.string.raw_command)) }
            Box {
                IconButton(onClick = { menu = true }, modifier = Modifier.testTag("home-menu")) { Icon(Icons.Filled.MoreVert, stringResource(R.string.more)) }
                DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                    DropdownMenuItem(text = { Text(stringResource(R.string.guide)) }, onClick = { menu = false; vm.navigate(Screen.Help()) })
                    DropdownMenuItem(text = { Text(stringResource(R.string.logs)) }, onClick = { menu = false; vm.navigate(Screen.Logs) })
                    DropdownMenuItem(text = { Text(stringResource(R.string.settings)) }, onClick = { menu = false; vm.navigate(Screen.Settings) }, modifier = Modifier.testTag("menu-settings"))
                    DropdownMenuItem(text = { Text(stringResource(R.string.about)) }, onClick = { menu = false; vm.navigate(Screen.About) })
                }
            }
        }
    }) { pad ->
        LazyColumn(
            modifier = Modifier.testTag("home-list"),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = pad.calculateTopPadding() + 4.dp, bottom = pad.calculateBottomPadding() + 24.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            item {
                Text(stringResource(R.string.home_subtitle), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.testTag("home-subtitle"))
            }
            NativeBridge.loadError?.let { err ->
                item { Text(stringResource(R.string.native_missing, err.toString()), color = MaterialTheme.colorScheme.error) }
            }
            item {
                ElevatedCard(Modifier.fillMaxWidth()) {
                    Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(stringResource(R.string.current_file), style = MaterialTheme.typography.titleSmall)
                            Text(vm.currentPdf?.name ?: stringResource(R.string.no_file), style = MaterialTheme.typography.bodyMedium)
                            Text(stringResource(R.string.current_file_hint), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        Column(horizontalAlignment = Alignment.End) {
                            Button(onClick = { pick.launch(arrayOf("application/pdf", "application/octet-stream")) }) {
                                Text(stringResource(if (vm.currentPdf == null) R.string.choose else R.string.change))
                            }
                            vm.currentPdf?.let { f ->
                                Row {
                                    TextButton(onClick = { FileStore.share(ctx, f.file) }) { Text(stringResource(R.string.share)) }
                                    TextButton(onClick = { vm.selectCurrentPdf(null) }) { Text(stringResource(R.string.clear)) }
                                }
                            }
                        }
                    }
                }
            }
            item {
                ElevatedCard(
                    colors = androidx.compose.material3.CardDefaults.elevatedCardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
                    modifier = Modifier.fillMaxWidth().testTag("home-auto-card"),
                ) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text("✨ " + stringResource(R.string.auto_title), style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.onPrimaryContainer)
                        Text(stringResource(R.string.auto_home_desc), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onPrimaryContainer)
                        Button(onClick = { vm.openAuto() }, modifier = Modifier.fillMaxWidth().testTag("home-auto")) {
                            Text(stringResource(R.string.auto_start))
                        }
                    }
                }
            }
            item {
                OutlinedTextField(
                    value = query, onValueChange = { query = it }, singleLine = true,
                    leadingIcon = { Icon(Icons.Filled.Search, null) },
                    placeholder = { Text(stringResource(R.string.search_tools)) },
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            ToolSpecs.groups.forEach { g ->
                item(key = "g-" + g.id) {
                    Text(stringResource(g.title), style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(top = 12.dp))
                }
                items(g.cmds, key = { g.id + "-" + it }) { cmd ->
                    val t = ToolSpecs.byCmd(cmd)!!
                    val title = stringResource(t.title)
                    val desc = stringResource(t.desc)
                    if (query.isBlank() || listOf(title, desc, cmd).any { it.contains(query.trim(), ignoreCase = true) }) {
                        Card(Modifier.fillMaxWidth().testTag("tool-$cmd").clickable { vm.navigate(Screen.Tool(cmd)) }) {
                            Column(Modifier.padding(12.dp)) {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Text(title, style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
                                    Text(cmd, fontFamily = FontFamily.Monospace, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                                Text(desc, style = MaterialTheme.typography.bodySmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- Tool ------

@Composable
fun ToolScreen(vm: AppViewModel, cmd: String) {
    val form = remember(cmd) { vm.form(cmd) }
    val tool = form.tool
    val ctx = LocalContext.current
    val saver = rememberSaveLauncher()
    val busy = vm.busyKey != null
    val run = vm.runs[cmd]
    var error by remember { mutableStateOf<String?>(null) }
    val scroll = rememberScrollState()
    LaunchedEffect(run) { if (run != null) scroll.animateScrollTo(scroll.maxValue) }

    Scaffold(topBar = {
        AppTopBar(stringResource(tool.title), { vm.back() }) {
            IconButton(onClick = { vm.navigate(Screen.Help(cmd)) }, modifier = Modifier.testTag("tool-help")) { Icon(Icons.Filled.Info, stringResource(R.string.guide)) }
        }
    }) { pad ->
        Column(
            Modifier
                .padding(pad)
                .imePadding()
                .testTag("tool-form")
                .verticalScroll(scroll)
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(tool.cmd, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.primary, modifier = Modifier.testTag("tool-cmd"))
            Text(stringResource(tool.desc), style = MaterialTheme.typography.bodyMedium)
            form.args.forEach { ArgControl(it, vm) }
            HorizontalDivider()
            Text(stringResource(R.string.options), style = MaterialTheme.typography.titleSmall)
            form.globals.forEach { ArgControl(it, vm) }
            CommandPreview(ArgBuilder.preview(form))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Button(enabled = !busy, modifier = Modifier.testTag("run-button"), onClick = {
                    error = null
                    vm.runTool(cmd) { e ->
                        val label = ctx.getString(e.labelRes)
                        error = if (e.n > 0) ctx.getString(e.message, e.n, label) else ctx.getString(e.message, label)
                    }
                }) { Text(stringResource(R.string.run)) }
                OutlinedButton(enabled = !busy, modifier = Modifier.testTag("cli-help-button"), onClick = { vm.runHelp(cmd) }) { Text("--help") }
                TextButton(onClick = { vm.navigate(Screen.Help(cmd)) }) { Text(stringResource(R.string.guide)) }
                if (busy) {
                    CircularProgressIndicator(Modifier.size(24.dp), strokeWidth = 3.dp)
                    Text(stringResource(R.string.running))
                }
            }
            if (busy) LinearProgressIndicator(Modifier.fillMaxWidth())
            error?.let { Text(it, color = MaterialTheme.colorScheme.error, modifier = Modifier.testTag("form-error")) }
            run?.let {
                RunResultCard(it, saver, onViewFull = { vm.navigate(Screen.Output(cmd)) }) { f ->
                    vm.selectCurrentPdf(f)
                    Toast.makeText(ctx, f.name, Toast.LENGTH_SHORT).show()
                }
            }
            Spacer(Modifier.height(24.dp))
        }
    }
}

// ---------------------------------------------------------------- Output ----

@Composable
fun OutputScreen(vm: AppViewModel, key: String) {
    val run = vm.runs[key]
    var wrap by remember { mutableStateOf(false) }
    var size by remember { mutableIntStateOf(12) }
    val ctx = LocalContext.current
    val saver = rememberSaveLauncher()
    Scaffold(topBar = {
        AppTopBar(stringResource(R.string.output), { vm.back() }) {
            TextButton(onClick = { if (size > 7) size-- }) { Text(stringResource(R.string.font_smaller)) }
            TextButton(onClick = { if (size < 24) size++ }) { Text(stringResource(R.string.font_larger)) }
        }
    }) { pad ->
        if (run == null) {
            Box(Modifier.padding(pad))
            return@Scaffold
        }
        val r = run.result
        Column(Modifier.padding(pad).fillMaxSize()) {
            FlowRowActions(
                wrap = wrap, onWrap = { wrap = it },
                onCopy = { copyToClipboard(ctx, r.output); Toast.makeText(ctx, ctx.getString(R.string.copied), Toast.LENGTH_SHORT).show() },
                onShare = { FileStore.share(ctx, r.logFile, "text/plain") },
                onSave = { saver.save(r.logFile, "pdf-knife-report.txt") },
            )
            if (r.truncated) Text(stringResource(R.string.output_truncated), color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(horizontal = 12.dp))
            HorizontalDivider()
            val shown = remember(r) { BidiText.forDisplay(r.output) }
            val lines = remember(shown) { shown.lines() }
            val hScroll = rememberScrollState()
            val style = LocalTextStyle.current.copy(textDirection = TextDirection.Content)
            // a left-to-right report; Persian page text in it is isolated and shown right to left
            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                SelectionContainer(Modifier.weight(1f)) {
                    if (wrap) {
                        LazyColumn(Modifier.fillMaxSize().padding(8.dp)) {
                            items(lines) { line -> Text(line, fontFamily = FontFamily.Monospace, fontSize = size.sp, lineHeight = (size + 4).sp, style = style) }
                        }
                    } else {
                        Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).horizontalScroll(hScroll).padding(8.dp)) {
                            Text(shown, fontFamily = FontFamily.Monospace, fontSize = size.sp, lineHeight = (size + 4).sp, softWrap = false, style = style)
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FlowRowActions(wrap: Boolean, onWrap: (Boolean) -> Unit, onCopy: () -> Unit, onShare: () -> Unit, onSave: () -> Unit) {
    FlowRow(Modifier.padding(horizontal = 8.dp), horizontalArrangement = Arrangement.spacedBy(4.dp), verticalArrangement = Arrangement.Center) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            androidx.compose.material3.Checkbox(checked = wrap, onCheckedChange = onWrap)
            Text(stringResource(R.string.wrap_lines))
        }
        TextButton(onClick = onCopy) { Text(stringResource(R.string.copy)) }
        TextButton(onClick = onShare) { Text(stringResource(R.string.share)) }
        TextButton(onClick = onSave) { Text(stringResource(R.string.save_report)) }
    }
}

// ---------------------------------------------------------------- Raw -------

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun RawScreen(vm: AppViewModel) {
    val ctx = LocalContext.current
    val saver = rememberSaveLauncher()
    val busy = vm.busyKey != null
    var askName by remember { mutableStateOf(false) }
    var outName by remember { mutableStateOf("output.pdf") }
    fun append(token: String) {
        val q = ArgBuilder.quote(token)
        vm.rawArgs = if (vm.rawArgs.isBlank() || vm.rawArgs.endsWith(" ")) vm.rawArgs + q else vm.rawArgs + " " + q
    }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) vm.importFile(uri) { append(it.path) }
    }
    Scaffold(topBar = { AppTopBar(stringResource(R.string.raw_command), { vm.back() }) }) { pad ->
        Column(
            Modifier.padding(pad).imePadding().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(stringResource(R.string.raw_command_desc), style = MaterialTheme.typography.bodyMedium)
            OutlinedTextField(
                value = vm.rawArgs, onValueChange = { vm.rawArgs = it },
                label = { Text(stringResource(R.string.raw_args)) },
                modifier = Modifier.fillMaxWidth().testTag("raw-input"),
                prefix = { Text("pdf-knife ", fontFamily = FontFamily.Monospace) },
                textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
                minLines = 3,
            )
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = { pick.launch(arrayOf("*/*")) }) { Text(stringResource(R.string.insert_input)) }
                OutlinedButton(onClick = { askName = true }) { Text(stringResource(R.string.insert_output)) }
                vm.currentPdf?.let { f -> OutlinedButton(onClick = { append(f.path) }) { Text(f.name, maxLines = 1, overflow = TextOverflow.Ellipsis) } }
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("--help", "--version").forEach { a -> TextButton(onClick = { vm.rawArgs = a }) { Text(a, fontFamily = FontFamily.Monospace) } }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Button(enabled = !busy && vm.rawArgs.isNotBlank(), onClick = { vm.runRaw() }, modifier = Modifier.testTag("raw-run")) { Text(stringResource(R.string.run)) }
                if (busy) { CircularProgressIndicator(Modifier.size(24.dp), strokeWidth = 3.dp); Text(stringResource(R.string.running)) }
            }
            vm.runs[AppViewModel.RAW_KEY]?.let {
                RunResultCard(it, saver, onViewFull = { vm.navigate(Screen.Output(AppViewModel.RAW_KEY)) }, onUseAsInput = null)
            }
            if (vm.rawFiles.isNotEmpty()) {
                Text(stringResource(R.string.raw_files), style = MaterialTheme.typography.titleSmall)
                vm.rawFiles.forEach { f ->
                    Card(Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(10.dp)) {
                            Text("${f.name}  (${f.length()} B)", fontFamily = FontFamily.Monospace)
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                TextButton(onClick = { saver.save(f) }) { Text(stringResource(R.string.save)) }
                                TextButton(onClick = { FileStore.share(ctx, f) }) { Text(stringResource(R.string.share)) }
                                TextButton(onClick = { append(f.absolutePath) }) { Text(stringResource(R.string.insert)) }
                                if (f.name.endsWith(".pdf", true)) TextButton(onClick = {
                                    vm.selectCurrentPdf(com.ahuracode.pdfknife.core.PickedFile(f.name, f.absolutePath))
                                }) { Text(stringResource(R.string.use_as_input)) }
                                TextButton(onClick = { vm.deleteRawFile(f) }) { Text(stringResource(R.string.remove)) }
                            }
                        }
                    }
                }
            }
            Spacer(Modifier.height(24.dp))
        }
    }
    if (askName) {
        AlertDialog(
            onDismissRequest = { askName = false },
            title = { Text(stringResource(R.string.insert_output)) },
            text = {
                OutlinedTextField(value = outName, onValueChange = { outName = it }, singleLine = true, label = { Text(stringResource(R.string.output_name)) })
            },
            confirmButton = { TextButton(onClick = { append(vm.rawOutputPath(outName)); askName = false }) { Text(stringResource(R.string.insert)) } },
            dismissButton = { TextButton(onClick = { askName = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

// ---------------------------------------------------------------- About -----

private const val MIT_TEXT = """MIT License

Copyright (c) 2026 molin (original pdf-knife)
Copyright (c) 2026 Ahura (Ahuracode) (Android port)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

Built with lopdf (MIT) and clap (MIT/Apache-2.0)."""

@Composable
fun AboutScreen(vm: AppViewModel) {
    val uri = LocalUriHandler.current
    Scaffold(topBar = { AppTopBar(stringResource(R.string.about), { vm.back() }) }) { pad ->
        Column(
            Modifier.padding(pad).verticalScroll(rememberScrollState()).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(stringResource(R.string.app_name), style = MaterialTheme.typography.headlineSmall)
            Text(stringResource(R.string.about_text))
            Text(stringResource(R.string.about_core_version, PdfKnife.coreVersion()), fontFamily = FontFamily.Monospace)
            Text(stringResource(R.string.about_output_lang), style = MaterialTheme.typography.bodySmall)
            Text(stringResource(R.string.about_original), style = MaterialTheme.typography.titleSmall)
            TextButton(onClick = { uri.openUri("https://github.com/zeromoul/pdf-knife") }) { Text("github.com/zeromoul/pdf-knife — © 2026 molin") }
            Text(stringResource(R.string.about_port), style = MaterialTheme.typography.titleSmall)
            TextButton(onClick = { uri.openUri("https://github.com/Ahuracode/pdf-knife-android") }) { Text("github.com/Ahuracode/pdf-knife-android") }
            Text(stringResource(R.string.about_license), style = MaterialTheme.typography.titleSmall)
            Text(MIT_TEXT, fontSize = 12.sp)
            Spacer(Modifier.width(1.dp))
        }
    }
}
