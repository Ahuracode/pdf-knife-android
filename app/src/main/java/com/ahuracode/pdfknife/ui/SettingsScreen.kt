package com.ahuracode.pdfknife.ui

import android.app.Activity
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.core.Settings
import com.ahuracode.pdfknife.log.AppLog

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SettingsScreen(vm: AppViewModel) {
    val ctx = LocalContext.current
    var verbose by remember { mutableStateOf(Settings.verbose(ctx)) }
    var retention by remember { mutableIntStateOf(Settings.retentionDays(ctx)) }
    val lang = remember { Settings.language(ctx) }
    Scaffold(topBar = { AppTopBar(stringResource(R.string.settings), { vm.back() }) }) { pad ->
        Column(
            Modifier.padding(pad).verticalScroll(rememberScrollState()).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(stringResource(R.string.language), style = MaterialTheme.typography.titleMedium)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("" to R.string.lang_system, "fa" to R.string.lang_fa, "en" to R.string.lang_en).forEach { (tag, label) ->
                    FilterChip(
                        selected = lang == tag,
                        onClick = {
                            if (tag != lang) {
                                Settings.setLanguage(ctx, tag)
                                AppLog.d("Language changed", tag.ifEmpty { "system" })
                                (ctx as? Activity)?.recreate()
                            }
                        },
                        label = { Text(stringResource(label)) },
                        modifier = Modifier.testTag("lang-" + tag.ifEmpty { "system" }),
                    )
                }
            }
            Text(stringResource(R.string.language_hint), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            HorizontalDivider()
            SwitchRow(stringResource(R.string.verbose_logging), verbose, stringResource(R.string.verbose_logging_hint)) {
                verbose = it
                Settings.setVerbose(ctx, it)
                AppLog.applyVerbose()
                AppLog.i("Verbose logging " + if (it) "on" else "off")
            }
            HorizontalDivider()
            Text(stringResource(R.string.log_retention), style = MaterialTheme.typography.titleMedium)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Settings.RETENTION_CHOICES.forEach { d ->
                    FilterChip(
                        selected = retention == d,
                        onClick = { retention = d; Settings.setRetentionDays(ctx, d); AppLog.prune() },
                        label = { Text(if (d == 0) stringResource(R.string.retention_forever) else stringResource(R.string.retention_days, d)) },
                    )
                }
            }
            Text(stringResource(R.string.log_retention_hint, AppLog.MAX_ENTRIES), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}
