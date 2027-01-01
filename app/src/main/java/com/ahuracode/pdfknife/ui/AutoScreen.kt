package com.ahuracode.pdfknife.ui

import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Info
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.auto.AutoCandidate
import com.ahuracode.pdfknife.auto.AutoController
import com.ahuracode.pdfknife.auto.AutoLabels
import com.ahuracode.pdfknife.auto.AutoPhase
import com.ahuracode.pdfknife.auto.AutoReport
import com.ahuracode.pdfknife.core.FileStore
import com.ahuracode.pdfknife.core.PickedFile
import java.util.Locale

@Composable
private fun isFa(): Boolean = LocalContext.current.resources.configuration.locales[0].language == "fa"

@Composable
fun AutoScreen(vm: AppViewModel) {
    val ctrl = vm.auto
    Scaffold(topBar = {
        AppTopBar(stringResource(R.string.auto_title), { vm.back() }) {
            IconButton(onClick = { vm.navigate(Screen.Help("smart-auto")) }, modifier = Modifier.testTag("auto-help")) {
                Icon(Icons.Filled.Info, stringResource(R.string.guide))
            }
        }
    }) { pad ->
        val contentPad = PaddingValues(start = 16.dp, end = 16.dp, top = pad.calculateTopPadding() + 4.dp, bottom = pad.calculateBottomPadding() + 32.dp)
        when (ctrl.phase) {
            AutoPhase.SETUP -> AutoSetup(vm, ctrl, contentPad)
            AutoPhase.ANALYZING -> AutoProgress(ctrl, stringResource(R.string.auto_analyzing), contentPad, "auto-analyzing")
            AutoPhase.RESULTS -> AutoResults(ctrl, contentPad)
            AutoPhase.APPLYING -> AutoProgress(ctrl, stringResource(R.string.auto_applying), contentPad, "auto-applying")
            AutoPhase.DONE -> AutoDone(vm, ctrl, contentPad)
        }
    }
}

@Composable
private fun ErrorCard(msg: String) {
    Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.errorContainer), modifier = Modifier.fillMaxWidth().testTag("auto-error")) {
        Text(stringResource(R.string.auto_error, msg), modifier = Modifier.padding(12.dp), fontFamily = FontFamily.Monospace, fontSize = 12.sp)
    }
}

@Composable
private fun AutoSetup(vm: AppViewModel, ctrl: AutoController, pad: PaddingValues) {
    var advanced by remember { mutableStateOf(false) }
    LazyColumn(Modifier.testTag("auto-setup"), contentPadding = pad, verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item { Text(stringResource(R.string.auto_home_desc), style = MaterialTheme.typography.bodyMedium) }
        item {
            FilePickerField(stringResource(R.string.auto_pick), ctrl.input, "application/pdf", vm) { ctrl.input = it }
        }
        item {
            TextArg(stringResource(R.string.auto_password), ctrl.password, null, secret = true) { ctrl.password = it }
        }
        item {
            SwitchRow(stringResource(R.string.auto_include_pn), ctrl.includePageNumbers, stringResource(R.string.auto_include_pn_help)) { ctrl.includePageNumbers = it }
        }
        item {
            TextButton(onClick = { advanced = !advanced }) { Text(stringResource(R.string.auto_advanced) + if (advanced) " ▲" else " ▼") }
        }
        if (advanced) {
            item { TextArg(stringResource(R.string.auto_threshold), ctrl.threshold, null) { ctrl.threshold = it } }
            item { TextArg(stringResource(R.string.auto_band), ctrl.band, null) { ctrl.band = it } }
            item { TextArg(stringResource(R.string.auto_keywords), ctrl.keywords, null) { ctrl.keywords = it } }
        }
        ctrl.error?.let { e -> item { ErrorCard(e) } }
        item {
            Button(
                onClick = { ctrl.startAnalysis() },
                enabled = ctrl.input != null,
                modifier = Modifier.fillMaxWidth().testTag("auto-analyze"),
            ) { Text(stringResource(R.string.auto_analyze)) }
        }
    }
}

@Composable
private fun AutoProgress(ctrl: AutoController, title: String, pad: PaddingValues, tag: String) {
    LazyColumn(Modifier.testTag(tag), contentPadding = pad, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        item {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                CircularProgressIndicator(Modifier.size(28.dp))
                Text(title, style = MaterialTheme.typography.titleMedium)
            }
        }
        item { LinearProgressIndicator(Modifier.fillMaxWidth()) }
        item { Text(ctrl.status, fontFamily = FontFamily.Monospace, fontSize = 12.sp) }
        if (ctrl.steps.isNotEmpty()) {
            item { Text(stringResource(R.string.auto_steps), style = MaterialTheme.typography.labelLarge) }
            items(ctrl.steps.toList()) { s ->
                val mark = when (s.exitCode) { null -> "…"; 0 -> "✓"; else -> "✗ ${s.exitCode}" }
                Text("$mark  ${s.label}  ${if (s.exitCode != null) formatDuration(s.durationMs) else ""}", fontFamily = FontFamily.Monospace, fontSize = 12.sp)
            }
        }
    }
}

@Composable
private fun bandLabel(b: String): String = when (b) {
    "auto" -> stringResource(R.string.auto_band_auto)
    "ask" -> stringResource(R.string.auto_band_ask)
    else -> stringResource(R.string.auto_band_keep)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun AutoResults(ctrl: AutoController, pad: PaddingValues) {
    val rep = ctrl.report ?: return
    val fa = isFa()
    val visible = rep.candidates.filter { it.band != "keep" || ctrl.showKept }
    val groups = visible.groupBy { it.group }
    val nSel = ctrl.selectedIds().size
    LazyColumn(Modifier.testTag("auto-results"), contentPadding = pad, verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item {
            ElevatedCard(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(stringResource(R.string.auto_results), style = MaterialTheme.typography.titleMedium)
                    Text(
                        stringResource(
                            R.string.auto_summary, rep.pages, rep.candidates.size,
                            rep.candidates.count { it.band == "auto" }, rep.candidates.count { it.band == "ask" }, rep.candidates.count { it.band == "keep" },
                        ),
                        modifier = Modifier.testTag("auto-summary"),
                    )
                    Text(rep.analysisSummary, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text(stringResource(R.string.auto_engine, String.format(Locale.US, "%.3f", rep.ahpCr)), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        AssistChip(onClick = { ctrl.selectRecommended() }, label = { Text(stringResource(R.string.auto_select_recommended)) }, modifier = Modifier.testTag("auto-select-recommended"))
                        AssistChip(onClick = { ctrl.showKept = !ctrl.showKept }, label = { Text(stringResource(R.string.auto_show_kept) + if (ctrl.showKept) " ✓" else "") }, modifier = Modifier.testTag("auto-show-kept"))
                    }
                }
            }
        }
        if (rep.candidates.none { it.band != "keep" }) {
            item { Text(stringResource(R.string.auto_nothing), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.testTag("auto-nothing")) }
        }
        ctrl.error?.let { e -> item { ErrorCard(e) } }
        groups.forEach { (g, list) ->
            item(key = "g-$g") {
                Text(AutoLabels.group(g, fa), style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(top = 6.dp))
            }
            items(list, key = { it.id }) { c -> CandidateCard(ctrl, rep, c, fa) }
        }
        item {
            Button(
                onClick = { ctrl.apply() },
                enabled = nSel > 0,
                modifier = Modifier.fillMaxWidth().padding(top = 8.dp).testTag("auto-apply"),
            ) { Text(stringResource(R.string.auto_apply, nSel)) }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CandidateCard(ctrl: AutoController, rep: AutoReport, c: AutoCandidate, fa: Boolean) {
    val checked = ctrl.selected[c.id] == true
    var thumb by remember(c.id) { mutableStateOf<Bitmap?>(null) }
    var before by remember(c.id) { mutableStateOf<Bitmap?>(null) }
    var after by remember(c.id) { mutableStateOf<Bitmap?>(null) }
    var previewAsked by remember(c.id) { mutableStateOf(false) }
    LaunchedEffect(c.id) { ctrl.thumbnail(c, 720) { thumb = it } }
    val color = when (c.band) {
        "auto" -> MaterialTheme.colorScheme.secondaryContainer
        "ask" -> MaterialTheme.colorScheme.tertiaryContainer
        else -> MaterialTheme.colorScheme.surfaceVariant
    }
    Card(colors = CardDefaults.cardColors(containerColor = color), modifier = Modifier.fillMaxWidth().testTag("auto-cand-${c.id}")) {
        Column(Modifier.padding(10.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Checkbox(checked = checked, onCheckedChange = { ctrl.selected[c.id] = it }, modifier = Modifier.testTag("auto-check-${c.id}"))
                Column(Modifier.weight(1f)) {
                    Text("${c.id} · ${AutoLabels.group(c.group, fa)}", style = MaterialTheme.typography.titleSmall)
                    Text(
                        stringResource(R.string.auto_confidence, (c.confidence * 100).toInt()) + " · " + bandLabel(c.band),
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.testTag("auto-conf-${c.id}"),
                    )
                }
            }
            Text(stringResource(R.string.auto_pages, AutoLabels.pageList(c.pages), c.pages.size, rep.pages), style = MaterialTheme.typography.bodySmall)
            if (c.text.isNotBlank()) {
                Text("“${c.text}”", style = MaterialTheme.typography.bodyMedium, maxLines = 2, overflow = TextOverflow.Ellipsis)
            }
            c.vetoed?.let { Text(stringResource(R.string.auto_protected, AutoLabels.veto(it, fa)), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
            thumb?.let { b ->
                Image(
                    b.asImageBitmap(), contentDescription = null, contentScale = ContentScale.Fit,
                    modifier = Modifier.fillMaxWidth().heightIn(max = 90.dp).border(1.dp, MaterialTheme.colorScheme.outlineVariant).testTag("auto-thumb-${c.id}"),
                )
            }
            Text(stringResource(R.string.auto_reasons), style = MaterialTheme.typography.labelMedium)
            c.reasons.take(4).forEach { r ->
                Text(
                    (if (r.contribution >= 0) "▲ " else "▼ ") + AutoLabels.feature(r.feature, fa) + String.format(Locale.US, "  %+.2f", r.contribution),
                    style = MaterialTheme.typography.bodySmall,
                    color = if (r.contribution >= 0) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.error,
                )
            }
            Text(String.format(Locale.US, "P %.2f · TOPSIS %.2f", c.pModel, c.topsis), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(verticalAlignment = Alignment.CenterVertically) {
                OutlinedButton(
                    onClick = {
                        previewAsked = true
                        ctrl.preview(c.id, c.pages.firstOrNull() ?: 1, 480) { b, a -> before = b; after = a }
                    },
                    enabled = ctrl.previewBusy[c.id] != true,
                    modifier = Modifier.testTag("auto-preview-${c.id}"),
                ) { Text(stringResource(R.string.auto_preview)) }
                if (ctrl.previewBusy[c.id] == true) CircularProgressIndicator(Modifier.padding(start = 8.dp).size(20.dp))
            }
            if (previewAsked && ctrl.previewBusy[c.id] != true) {
                if (before == null || after == null) {
                    Text(stringResource(R.string.auto_preview_unavailable), style = MaterialTheme.typography.bodySmall)
                } else {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(stringResource(R.string.auto_before), style = MaterialTheme.typography.labelSmall)
                            Image(before!!.asImageBitmap(), null, contentScale = ContentScale.Fit, modifier = Modifier.fillMaxWidth().border(1.dp, MaterialTheme.colorScheme.outlineVariant).testTag("auto-before-${c.id}"))
                        }
                        Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(stringResource(R.string.auto_after), style = MaterialTheme.typography.labelSmall)
                            Image(after!!.asImageBitmap(), null, contentScale = ContentScale.Fit, modifier = Modifier.fillMaxWidth().border(1.dp, MaterialTheme.colorScheme.outlineVariant).testTag("auto-after-${c.id}"))
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun AutoDone(vm: AppViewModel, ctrl: AutoController, pad: PaddingValues) {
    val rep = ctrl.final ?: return
    val fa = isFa()
    val ctx = LocalContext.current
    val saver = rememberSaveLauncher()
    val v = rep.result.verification
    LazyColumn(Modifier.testTag("auto-report"), contentPadding = pad, verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item {
            val ok = v?.passed == true && (ctrl.pixel?.ok ?: true)
            Card(
                colors = CardDefaults.cardColors(containerColor = if (ok) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.errorContainer),
                modifier = Modifier.fillMaxWidth().testTag(if (ok) "auto-verified" else "auto-verify-failed"),
            ) {
                Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(stringResource(R.string.auto_report), style = MaterialTheme.typography.titleMedium)
                    Text(if (ok) "✅ " + stringResource(R.string.auto_verified_ok) else "⚠ " + stringResource(R.string.auto_verified_fail), style = MaterialTheme.typography.titleSmall)
                    Text(stringResource(R.string.auto_passes, rep.result.passes))
                    if (rep.result.rolledBack.isNotEmpty()) Text(stringResource(R.string.auto_rolled_back, rep.result.rolledBack.joinToString(", ")))
                    if (v != null) {
                        Text((if (v.pagesBefore == v.pagesAfter) "✓ " else "✗ ") + stringResource(R.string.auto_check_pages, v.pagesBefore, v.pagesAfter))
                        Text((if (v.parses) "✓ " else "✗ ") + stringResource(R.string.auto_check_parses))
                        Text((if (v.bodyTextIntact) "✓ " else "✗ ") + stringResource(R.string.auto_check_body, v.bodyBlocksChanged, v.bodyTextRunsChanged))
                        if (v.removedStrings.isNotEmpty()) Text(stringResource(R.string.auto_check_removed, v.removedStrings.take(8).joinToString(" · ")), style = MaterialTheme.typography.bodySmall)
                        v.unexpected.take(10).forEach { Text("✗ $it", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
                    }
                    val px = ctrl.pixel
                    if (px != null) {
                        Text(
                            (if (px.ok) "✓ " else "✗ ") + stringResource(R.string.auto_check_pixels, String.format(Locale.US, "%.3f", px.worstShare * 100), px.worstPage),
                            modifier = Modifier.testTag("auto-pixel"),
                        )
                    } else if (ctrl.pixelUnavailable) {
                        Text(stringResource(R.string.auto_check_pixels_na), style = MaterialTheme.typography.bodySmall)
                    }
                }
            }
        }
        item {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                ctrl.output?.let { out ->
                    Button(onClick = { saver.save(out, out.name) }, modifier = Modifier.testTag("auto-save")) { Text(stringResource(R.string.auto_save_pdf)) }
                    OutlinedButton(onClick = { FileStore.share(ctx, out) }) { Text(stringResource(R.string.auto_share_pdf)) }
                    OutlinedButton(onClick = { vm.selectCurrentPdf(PickedFile(out.name, out.absolutePath)) }) { Text(stringResource(R.string.auto_use_output)) }
                }
                ctrl.reportMd?.let { md ->
                    OutlinedButton(onClick = { FileStore.share(ctx, md) }) { Text(stringResource(R.string.auto_share_report)) }
                    OutlinedButton(onClick = { saver.save(md, md.name) }) { Text(stringResource(R.string.auto_save_report)) }
                }
                TextButton(onClick = { ctrl.reset() }, modifier = Modifier.testTag("auto-new")) { Text(stringResource(R.string.auto_new)) }
            }
        }
        item { Text(stringResource(R.string.auto_removed_per_page), style = MaterialTheme.typography.titleSmall) }
        items(rep.result.removedPerPage.entries.toList()) { (page, ids) ->
            Text(
                stringResource(R.string.auto_page_n, page) + ": " + ids.joinToString(", ") { id -> rep.byId(id)?.let { "$id (${AutoLabels.group(it.group, fa)})" } ?: id },
                style = MaterialTheme.typography.bodySmall,
            )
        }
        item { HorizontalDivider() }
        item { Text(stringResource(R.string.auto_strategies), style = MaterialTheme.typography.titleSmall) }
        items(rep.result.chosen) { s ->
            Text("#${s.pass} · ${s.candidate} · ${AutoLabels.strategy(s.strategy, fa)}", style = MaterialTheme.typography.bodySmall, fontFamily = FontFamily.Monospace)
        }
    }
}
