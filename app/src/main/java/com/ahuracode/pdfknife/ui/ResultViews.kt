package com.ahuracode.pdfknife.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.core.BidiText
import com.ahuracode.pdfknife.core.FileStore
import com.ahuracode.pdfknife.core.PickedFile
import com.ahuracode.pdfknife.log.AppLog
import androidx.compose.ui.platform.testTag
import java.io.File

/** SAF "save as" launcher: call [SaveLauncher.save] with a source file and suggested name. */
class SaveLauncher(private val launch: (Pair<String, String>) -> Unit, private val setPending: (File) -> Unit) {
    fun save(src: File, name: String = src.name) {
        setPending(src)
        launch(name to FileStore.mimeFor(name))
    }
}

@Composable
fun rememberSaveLauncher(): SaveLauncher {
    val ctx = LocalContext.current
    var pending by remember { mutableStateOf<File?>(null) }
    val savedMsg = stringResource(R.string.saved)
    val failFmt = stringResource(R.string.save_failed)
    val launcher = rememberLauncherForActivityResult(CreateDocumentWithMime()) { uri ->
        val src = pending
        if (uri != null && src != null) {
            try {
                FileStore.saveTo(ctx, src, uri)
                AppLog.i("File saved", "${src.name} (${src.length()} B) → $uri")
                Toast.makeText(ctx, savedMsg, Toast.LENGTH_SHORT).show()
            } catch (e: Exception) {
                AppLog.e("Could not save file", e, src.name)
                Toast.makeText(ctx, String.format(failFmt, e.message ?: e.toString()), Toast.LENGTH_LONG).show()
            }
        }
        pending = null
    }
    return remember(launcher) { SaveLauncher({ launcher.launch(it) }, { pending = it }) }
}

fun copyToClipboard(ctx: Context, text: String) {
    val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
    cm.setPrimaryClip(ClipData.newPlainText("pdf-knife", text.take(900_000)))
}

fun formatDuration(ms: Long): String = if (ms < 1000) "$ms ms" else String.format("%.1f s", ms / 1000.0)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun RunResultCard(run: ToolRun, saver: SaveLauncher, onViewFull: () -> Unit, onUseAsInput: ((PickedFile) -> Unit)?) {
    val ctx = LocalContext.current
    val r = run.result
    val ok = r.exitCode == 0
    val copied = stringResource(R.string.copied)
    Card(
        colors = CardDefaults.cardColors(
            containerColor = if (ok) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.errorContainer,
        ),
        modifier = Modifier.fillMaxWidth().testTag(if (ok) "result-ok" else "result-fail"),
    ) {
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                if (ok) stringResource(R.string.result_ok, formatDuration(r.durationMs))
                else stringResource(R.string.result_fail, r.exitCode, formatDuration(r.durationMs)),
                style = MaterialTheme.typography.titleSmall,
            )
            val produced = run.outputs.filter { it.file.exists() }
            if (produced.isNotEmpty()) {
                Text(stringResource(R.string.result_files), style = MaterialTheme.typography.labelLarge)
                produced.forEach { o ->
                    Column {
                        Text("📄 ${o.name}  (${o.file.length()} B)", fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodyMedium)
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = { saver.save(o.file, o.name) }, modifier = Modifier.testTag("save-output")) { Text(stringResource(R.string.save)) }
                            OutlinedButton(onClick = { FileStore.share(ctx, o.file) }) { Text(stringResource(R.string.share)) }
                            if (onUseAsInput != null && o.name.endsWith(".pdf", ignoreCase = true)) {
                                OutlinedButton(onClick = { onUseAsInput(PickedFile(o.name, o.file.absolutePath)) }) {
                                    Text(stringResource(R.string.use_as_input))
                                }
                            }
                        }
                    }
                }
                HorizontalDivider()
            }
            Text(stringResource(R.string.output), style = MaterialTheme.typography.labelLarge)
            val preview = remember(r) { BidiText.forDisplay(r.output.lineSequence().take(60).joinToString("\n")) }
            // reports are left-to-right; Persian page text inside them is isolated (BidiText) and laid
            // out right to left per line by the Unicode Bidi algorithm
            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                SelectionContainer {
                    Text(
                        preview.ifEmpty { stringResource(R.string.no_output) },
                        fontFamily = FontFamily.Monospace,
                        fontSize = 12.sp,
                        softWrap = false,
                        style = LocalTextStyle.current.copy(textDirection = TextDirection.Content),
                        modifier = Modifier.horizontalScroll(rememberScrollState()).testTag("output-preview"),
                    )
                }
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                AssistChip(onClick = onViewFull, label = { Text(stringResource(R.string.view_full)) })
                AssistChip(onClick = {
                    copyToClipboard(ctx, r.output)
                    Toast.makeText(ctx, copied, Toast.LENGTH_SHORT).show()
                }, label = { Text(stringResource(R.string.copy)) })
                AssistChip(onClick = { FileStore.share(ctx, r.logFile, "text/plain") }, label = { Text(stringResource(R.string.share)) })
                AssistChip(onClick = { saver.save(r.logFile, "pdf-knife-report.txt") }, label = { Text(stringResource(R.string.save_report)) })
            }
        }
    }
}

@Composable
fun CommandPreview(text: String) {
    val ctx = LocalContext.current
    val copied = stringResource(R.string.copied)
    Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant), modifier = Modifier.fillMaxWidth()) {
        Column(Modifier.padding(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(stringResource(R.string.command_line), style = MaterialTheme.typography.labelLarge, modifier = Modifier.weight(1f))
                TextButton(onClick = {
                    copyToClipboard(ctx, text)
                    Toast.makeText(ctx, copied, Toast.LENGTH_SHORT).show()
                }) { Text(stringResource(R.string.copy)) }
            }
            SelectionContainer {
                Text(text, fontFamily = FontFamily.Monospace, fontSize = 12.sp)
            }
        }
    }
}
