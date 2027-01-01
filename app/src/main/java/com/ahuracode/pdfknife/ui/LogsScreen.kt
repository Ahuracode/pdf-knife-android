package com.ahuracode.pdfknife.ui

import android.widget.Toast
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.core.FileStore
import com.ahuracode.pdfknife.log.AppLog
import com.ahuracode.pdfknife.log.DateFilter
import com.ahuracode.pdfknife.log.LogEntry
import com.ahuracode.pdfknife.log.LogFilter
import com.ahuracode.pdfknife.log.LogKind
import com.ahuracode.pdfknife.log.LogLevel
import com.ahuracode.pdfknife.log.LogMarkdown
import com.ahuracode.pdfknife.log.StatusFilter
import java.text.DateFormat
import java.util.Date
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.material3.LocalTextStyle
import com.ahuracode.pdfknife.core.BidiText

@Composable
fun levelColor(l: LogLevel): Color = when (l) {
    LogLevel.DEBUG -> MaterialTheme.colorScheme.outline
    LogLevel.INFO -> Color(0xFF2E7D32)
    LogLevel.WARN -> Color(0xFFEF6C00)
    LogLevel.ERROR -> MaterialTheme.colorScheme.error
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun LogsScreen(vm: AppViewModel) {
    val ctx = LocalContext.current
    val saver = rememberSaveLauncher()
    val f = vm.logFilter
    val all = AppLog.entries
    val shown = remember(all.size, all.firstOrNull()?.id, f) { vm.filteredLogs() }
    var menu by remember { mutableStateOf(false) }
    var confirmClear by remember { mutableStateOf(false) }
    var toolMenu by remember { mutableStateOf(false) }
    val tools = remember(all.size) { all.mapNotNull { it.tool }.distinct().sorted() }

    fun export(entries: List<LogEntry>, isAll: Boolean, share: Boolean) {
        val file = vm.exportMarkdown(entries, if (isAll) "none (all entries)" else f.describe(), vm.exportName(if (isAll) "-all" else "-filtered"))
        if (share) FileStore.share(ctx, file, "text/markdown") else saver.save(file, file.name)
    }

    Scaffold(topBar = {
        AppTopBar(stringResource(R.string.logs), { vm.back() }) {
            IconButton(onClick = { vm.navigate(Screen.Settings) }) { Icon(Icons.Filled.Settings, stringResource(R.string.settings)) }
            Box {
                IconButton(onClick = { menu = true }, modifier = Modifier.testTag("logs-menu")) { Icon(Icons.Filled.MoreVert, stringResource(R.string.more)) }
                DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                    DropdownMenuItem(text = { Text(stringResource(R.string.export_filtered_save)) }, onClick = { menu = false; export(shown, false, false) }, modifier = Modifier.testTag("export-filtered-save"))
                    DropdownMenuItem(text = { Text(stringResource(R.string.export_filtered_share)) }, onClick = { menu = false; export(shown, false, true) })
                    DropdownMenuItem(text = { Text(stringResource(R.string.export_all_save)) }, onClick = { menu = false; export(all.toList(), true, false) })
                    DropdownMenuItem(text = { Text(stringResource(R.string.export_all_share)) }, onClick = { menu = false; export(all.toList(), true, true) })
                    HorizontalDivider()
                    DropdownMenuItem(text = { Text(stringResource(R.string.delete_filtered)) }, onClick = { menu = false; AppLog.delete(shown.map { it.id }) })
                    DropdownMenuItem(text = { Text(stringResource(R.string.clear_all_logs)) }, onClick = { menu = false; confirmClear = true })
                }
            }
        }
    }) { pad ->
        LazyColumn(
            contentPadding = PaddingValues(start = 12.dp, end = 12.dp, top = pad.calculateTopPadding(), bottom = pad.calculateBottomPadding() + 24.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
            modifier = Modifier.testTag("logs-list"),
        ) {
            item {
                OutlinedTextField(
                    value = f.query, onValueChange = { vm.logFilter = f.copy(query = it) }, singleLine = true,
                    leadingIcon = { Icon(Icons.Filled.Search, null) },
                    trailingIcon = if (f.query.isEmpty()) null else { { IconButton(onClick = { vm.logFilter = f.copy(query = "") }) { Icon(Icons.Filled.Close, null) } } },
                    placeholder = { Text(stringResource(R.string.search_logs)) },
                    modifier = Modifier.fillMaxWidth().testTag("logs-search"),
                )
            }
            item {
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        LogLevel.entries.forEach { l ->
                            FilterChip(
                                selected = l in f.levels,
                                onClick = { vm.logFilter = f.copy(levels = if (l in f.levels) f.levels - l else f.levels + l) },
                                label = { Text(l.name, color = levelColor(l)) },
                                modifier = Modifier.testTag("level-" + l.name),
                            )
                        }
                    }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        StatusFilter.entries.forEach { s ->
                            FilterChip(selected = f.status == s, onClick = { vm.logFilter = f.copy(status = s) }, label = {
                                Text(stringResource(when (s) { StatusFilter.ALL -> R.string.status_all; StatusFilter.SUCCESS -> R.string.status_success; StatusFilter.FAILED -> R.string.status_failed }))
                            }, modifier = Modifier.testTag("status-" + s.name))
                        }
                    }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        DateFilter.entries.forEach { d ->
                            FilterChip(selected = f.date == d, onClick = { vm.logFilter = f.copy(date = d) }, label = {
                                Text(stringResource(when (d) { DateFilter.ALL -> R.string.date_all; DateFilter.TODAY -> R.string.date_today; DateFilter.WEEK -> R.string.date_week; DateFilter.MONTH -> R.string.date_month }))
                            })
                        }
                        Box {
                            AssistChip(onClick = { toolMenu = true }, label = { Text(f.tool ?: stringResource(R.string.all_tools), maxLines = 1) })
                            DropdownMenu(expanded = toolMenu, onDismissRequest = { toolMenu = false }) {
                                DropdownMenuItem(text = { Text(stringResource(R.string.all_tools)) }, onClick = { vm.logFilter = f.copy(tool = null); toolMenu = false })
                                tools.forEach { t -> DropdownMenuItem(text = { Text(t, fontFamily = FontFamily.Monospace) }, onClick = { vm.logFilter = f.copy(tool = t); toolMenu = false }) }
                            }
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(stringResource(R.string.logs_count, shown.size, all.size), style = MaterialTheme.typography.labelMedium, modifier = Modifier.weight(1f).testTag("logs-count"))
                        if (!f.isDefault) TextButton(onClick = { vm.logFilter = LogFilter() }) { Text(stringResource(R.string.reset_filters)) }
                    }
                }
            }
            if (shown.isEmpty()) item { Text(stringResource(R.string.no_logs), color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(16.dp)) }
            items(shown, key = { it.id }) { e -> LogRow(e) { vm.navigate(Screen.LogDetail(e.id)) } }
        }
    }
    if (confirmClear) {
        AlertDialog(
            onDismissRequest = { confirmClear = false },
            title = { Text(stringResource(R.string.clear_all_logs)) },
            text = { Text(stringResource(R.string.clear_all_confirm, all.size)) },
            confirmButton = { TextButton(onClick = { AppLog.clear(); confirmClear = false; Toast.makeText(ctx, R.string.logs_cleared, Toast.LENGTH_SHORT).show() }) { Text(stringResource(R.string.delete)) } },
            dismissButton = { TextButton(onClick = { confirmClear = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

fun shortTime(t: Long): String = DateFormat.getDateTimeInstance(DateFormat.SHORT, DateFormat.MEDIUM).format(Date(t))

@Composable
private fun LogRow(e: LogEntry, onClick: () -> Unit) {
    Card(Modifier.fillMaxWidth().clickable(onClick = onClick).testTag("log-" + (e.tool ?: e.kind.name))) {
        Row(Modifier.padding(10.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(e.level.name.take(1), color = levelColor(e.level), style = MaterialTheme.typography.titleLarge, modifier = Modifier.width(26.dp))
            Column(Modifier.weight(1f)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(e.tool ?: e.title, style = MaterialTheme.typography.titleSmall, fontFamily = if (e.tool != null) FontFamily.Monospace else null,
                        maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                    e.exitCode?.let { Text(if (it == 0) "✅" else "❌ $it", fontSize = 13.sp) }
                }
                if (e.kind != LogKind.RUN || e.tool == null) Text(e.title, style = MaterialTheme.typography.bodySmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                Text(shortTime(e.time) + (e.durationMs?.let { " · " + LogMarkdown.duration(it) } ?: ""), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun LogDetailScreen(vm: AppViewModel, id: String) {
    val ctx = LocalContext.current
    val saver = rememberSaveLauncher()
    val e = AppLog.entries.firstOrNull { it.id == id }
    var confirm by remember { mutableStateOf(false) }
    Scaffold(topBar = {
        AppTopBar(stringResource(R.string.log_entry), { vm.back() }) {
            if (e != null) {
                IconButton(onClick = { FileStore.share(ctx, vm.exportMarkdown(listOf(e), "single entry", vm.exportName("-" + (e.tool ?: "event").replace(' ', '_').replace(':', '_'))), "text/markdown") }) {
                    Icon(Icons.Filled.Share, stringResource(R.string.share_md))
                }
                IconButton(onClick = { confirm = true }) { Icon(Icons.Filled.Delete, stringResource(R.string.delete)) }
            }
        }
    }) { pad ->
        if (e == null) {
            Text(stringResource(R.string.no_logs), Modifier.padding(pad).padding(16.dp))
            return@Scaffold
        }
        Column(Modifier.padding(pad).verticalScroll(rememberScrollState()).padding(12.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text("${e.level.name} · ${e.tool ?: e.kind.name.lowercase()}", style = MaterialTheme.typography.titleLarge, color = levelColor(e.level))
            Text(e.title, style = MaterialTheme.typography.bodyLarge)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = {
                    val f = vm.exportMarkdown(listOf(e), "single entry", vm.exportName("-entry"))
                    saver.save(f, f.name)
                }, modifier = Modifier.testTag("save-md")) { Text(stringResource(R.string.save_md)) }
                OutlinedButton(onClick = { FileStore.share(ctx, vm.exportMarkdown(listOf(e), "single entry", vm.exportName("-entry")), "text/markdown") }) { Text(stringResource(R.string.share_md)) }
                OutlinedButton(onClick = { copyToClipboard(ctx, LogMarkdown.entry(e)); Toast.makeText(ctx, R.string.copied, Toast.LENGTH_SHORT).show() }) { Text(stringResource(R.string.copy_md)) }
            }
            Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                Column(Modifier.padding(10.dp)) {
                    MetaRow(R.string.meta_time, LogMarkdown.time(e.time))
                    MetaRow(R.string.meta_level, e.level.name)
                    MetaRow(R.string.meta_kind, e.kind.name.lowercase())
                    e.exitCode?.let { MetaRow(R.string.meta_exit, it.toString()) }
                    e.durationMs?.let { MetaRow(R.string.meta_duration, LogMarkdown.duration(it)) }
                    MetaRow(R.string.meta_app, e.env.appVersion + " · core " + e.env.coreVersion)
                    MetaRow(R.string.meta_device, e.env.device + " · " + e.env.android + " · " + e.env.abi)
                    MetaRow(R.string.meta_locale, e.env.locale)
                }
            }
            if (e.argv.isNotEmpty()) {
                Text(stringResource(R.string.command_line), style = MaterialTheme.typography.titleSmall)
                CodeBox("pdf-knife " + LogMarkdown.shellJoin(e.argv))
            }
            if (e.files.isNotEmpty()) {
                Text(stringResource(R.string.meta_files), style = MaterialTheme.typography.titleSmall)
                e.files.forEach { fi -> Text("• ${fi.role}: ${fi.name}  (${LogMarkdown.size(fi.size)})", fontFamily = FontFamily.Monospace, fontSize = 13.sp) }
            }
            if (!e.report.isNullOrEmpty()) {
                Text(stringResource(R.string.auto_report_section), style = MaterialTheme.typography.titleSmall)
                CodeBox(e.report.take(60_000))
            }
            if (!e.output.isNullOrEmpty()) {
                Text(stringResource(R.string.output) + if (e.outputTruncated) " (…)" else "", style = MaterialTheme.typography.titleSmall)
                CodeBox(e.output.take(60_000) + if (e.output.length > 60_000) "\n…" else "")
            }
            if (!e.error.isNullOrEmpty()) {
                Text(stringResource(R.string.meta_error), style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.error)
                CodeBox(e.error)
            }
            Spacer(Modifier.height(24.dp))
        }
    }
    if (confirm && e != null) {
        AlertDialog(
            onDismissRequest = { confirm = false },
            title = { Text(stringResource(R.string.delete)) },
            text = { Text(e.title) },
            confirmButton = { TextButton(onClick = { confirm = false; AppLog.delete(listOf(e.id)); vm.back() }) { Text(stringResource(R.string.delete)) } },
            dismissButton = { TextButton(onClick = { confirm = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

@Composable
private fun MetaRow(label: Int, value: String) {
    Row(Modifier.padding(vertical = 2.dp)) {
        Text(stringResource(label), style = MaterialTheme.typography.labelMedium, modifier = Modifier.width(96.dp))
        Text(value, style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
fun CodeBox(text: String) {
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant), modifier = Modifier.fillMaxWidth()) {
            SelectionContainer {
                Text(BidiText.forDisplay(text), fontFamily = FontFamily.Monospace, fontSize = 12.sp, softWrap = false,
                    style = LocalTextStyle.current.copy(textDirection = TextDirection.Content),
                    modifier = Modifier.horizontalScroll(rememberScrollState()).padding(10.dp))
            }
        }
    }
}

@Suppress("unused")
private val keepImports = Modifier.fillMaxSize()
