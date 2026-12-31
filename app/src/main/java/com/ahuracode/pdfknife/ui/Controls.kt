package com.ahuracode.pdfknife.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.KeyboardArrowUp
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.core.PickedFile
import com.ahuracode.pdfknife.tools.ArgKind
import com.ahuracode.pdfknife.tools.ArgState
import com.ahuracode.pdfknife.tools.NumberType

private fun mimeArray(mime: String): Array<String> =
    if (mime == "*/*") arrayOf("*/*") else arrayOf(mime, "application/octet-stream")

@Composable
fun ArgControl(state: ArgState, vm: AppViewModel) {
    val s = state.spec
    val label = stringResource(s.label) + if (s.required) " *" else ""
    val help = s.help?.let { stringResource(it) }
    when (s.kind) {
        ArgKind.IN_FILE -> FilePickerField(label, state.file, s.mime, vm) { state.file = it }
        ArgKind.IN_FILES -> MultiFileField(label, state, vm)
        ArgKind.OUT_FILE -> TextArg(label, state.text, help ?: stringResource(R.string.written_after_run), monospace = true) { state.text = it }
        ArgKind.OUT_FILE_OPT -> Column {
            SwitchRow(label, state.checked) { state.checked = it }
            if (state.checked) {
                TextArg(stringResource(R.string.output_name), state.text, stringResource(R.string.written_after_run), monospace = true) { state.text = it }
            }
        }
        ArgKind.INT, ArgKind.FLOAT -> TextArg(
            label, state.text, help,
            keyboard = if (s.kind == ArgKind.INT) KeyboardType.Number else KeyboardType.Decimal,
            choices = s.choices,
            placeholder = s.default,
        ) { state.text = it }
        ArgKind.TEXT -> TextArg(label, state.text, help, choices = s.choices, secret = s.secret, monospace = true) { state.text = it }
        ArgKind.SWITCH -> SwitchRow(label, state.checked, help) { state.checked = it }
        ArgKind.LIST -> ListArg(label, help, state)
        ArgKind.FIXED -> FixedArg(label, help, state)
    }
}

@Composable
fun SwitchRow(label: String, checked: Boolean, help: String? = null, onChange: (Boolean) -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .toggleable(value = checked, role = Role.Switch, onValueChange = onChange)
            .padding(vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(label, style = MaterialTheme.typography.bodyLarge)
            if (help != null) Text(help, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Spacer(Modifier.width(12.dp))
        Switch(checked = checked, onCheckedChange = null)
    }
}

@Composable
fun TextArg(
    label: String,
    value: String,
    help: String?,
    keyboard: KeyboardType = KeyboardType.Text,
    choices: List<String> = emptyList(),
    secret: Boolean = false,
    monospace: Boolean = false,
    placeholder: String? = null,
    singleLine: Boolean = true,
    onChange: (String) -> Unit,
) {
    var menu by remember { mutableStateOf(false) }
    OutlinedTextField(
        value = value,
        onValueChange = onChange,
        label = { Text(label) },
        placeholder = placeholder?.let { { Text(it) } },
        supportingText = help?.let { { Text(it) } },
        singleLine = singleLine,
        visualTransformation = if (secret) PasswordVisualTransformation() else VisualTransformation.None,
        keyboardOptions = KeyboardOptions(keyboardType = if (secret) KeyboardType.Password else keyboard),
        textStyle = if (monospace) MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace) else MaterialTheme.typography.bodyLarge,
        trailingIcon = if (choices.isEmpty()) null else {
            {
                Box {
                    IconButton(onClick = { menu = true }) { Icon(Icons.Filled.ArrowDropDown, contentDescription = null) }
                    DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                        choices.forEach { c ->
                            DropdownMenuItem(text = { Text(c, fontFamily = FontFamily.Monospace) }, onClick = { onChange(c); menu = false })
                        }
                    }
                }
            }
        },
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
fun FilePickerField(label: String, file: PickedFile?, mime: String, vm: AppViewModel, onPicked: (PickedFile?) -> Unit) {
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) vm.importFile(uri) { onPicked(it) }
    }
    OutlinedCard(Modifier.fillMaxWidth()) {
        Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(label, style = MaterialTheme.typography.labelLarge)
                Text(
                    file?.name ?: stringResource(R.string.no_file),
                    style = MaterialTheme.typography.bodyMedium,
                    color = if (file == null) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface,
                )
            }
            OutlinedButton(onClick = { launcher.launch(mimeArray(mime)) }) {
                Text(stringResource(if (file == null) R.string.choose else R.string.change))
            }
        }
    }
}

@Composable
private fun MultiFileField(label: String, state: ArgState, vm: AppViewModel) {
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris ->
        uris.forEach { uri -> vm.importFile(uri) { state.files.add(it) } }
    }
    OutlinedCard(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(12.dp)) {
            Text(label, style = MaterialTheme.typography.labelLarge)
            if (state.files.isEmpty()) {
                Text(stringResource(R.string.no_file), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            state.files.forEachIndexed { i, f ->
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text("${i + 1}. ${f.name}", Modifier.weight(1f), style = MaterialTheme.typography.bodyMedium)
                    IconButton(enabled = i > 0, onClick = { state.files.add(i - 1, state.files.removeAt(i)) }) {
                        Icon(Icons.Filled.KeyboardArrowUp, stringResource(R.string.move_up))
                    }
                    IconButton(enabled = i < state.files.lastIndex, onClick = { state.files.add(i + 1, state.files.removeAt(i)) }) {
                        Icon(Icons.Filled.KeyboardArrowDown, stringResource(R.string.move_down))
                    }
                    IconButton(onClick = { state.files.removeAt(i) }) { Icon(Icons.Filled.Close, stringResource(R.string.remove)) }
                }
            }
            TextButton(onClick = { launcher.launch(arrayOf("application/pdf", "application/octet-stream")) }) {
                Icon(Icons.Filled.Add, null)
                Text(stringResource(R.string.add_files))
            }
        }
    }
}

@Composable
private fun ListArg(label: String, help: String?, state: ArgState) {
    val numeric = state.spec.number == NumberType.INT
    OutlinedCard(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(label, style = MaterialTheme.typography.labelLarge)
            if (help != null) Text(help, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            state.list.forEachIndexed { i, v ->
                Row(verticalAlignment = Alignment.CenterVertically) {
                    OutlinedTextField(
                        value = v,
                        onValueChange = { state.list[i] = it },
                        singleLine = true,
                        label = { Text("#${i + 1}") },
                        keyboardOptions = KeyboardOptions(keyboardType = if (numeric) KeyboardType.Number else KeyboardType.Text),
                        textStyle = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace),
                        modifier = Modifier.weight(1f),
                    )
                    IconButton(onClick = { state.list.removeAt(i) }) { Icon(Icons.Filled.Close, stringResource(R.string.remove)) }
                }
            }
            TextButton(onClick = { state.list.add("") }) {
                Icon(Icons.Filled.Add, null)
                Text(stringResource(R.string.add_value))
            }
        }
    }
}

@Composable
private fun FixedArg(label: String, help: String?, state: ArgState) {
    val n = state.spec.n
    val sub = label.substringAfter(':', "").trim().removeSuffix("*").trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
    val names = if (sub.size == n) sub else (1..n).map { "#$it" }
    OutlinedCard(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(12.dp)) {
            Text(label, style = MaterialTheme.typography.labelLarge)
            if (help != null) Text(help, style = MaterialTheme.typography.bodySmall)
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (i in 0 until n) {
                    OutlinedTextField(
                        value = state.fixed[i],
                        onValueChange = { state.fixed[i] = it },
                        singleLine = true,
                        label = { Text(names[i]) },
                        keyboardOptions = KeyboardOptions(
                            keyboardType = if (state.spec.number == NumberType.INT) KeyboardType.Number else KeyboardType.Decimal,
                        ),
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}
