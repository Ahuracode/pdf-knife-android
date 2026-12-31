package com.ahuracode.pdfknife.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ahuracode.pdfknife.R
import com.ahuracode.pdfknife.help.Block
import com.ahuracode.pdfknife.help.Guide
import com.ahuracode.pdfknife.help.Section
import kotlinx.coroutines.launch

/** Loaded once per language. */
private val guideCache = HashMap<String, List<Section>>()

@Composable
fun rememberGuide(): List<Section> {
    val ctx = LocalContext.current
    val lang = stringResource(R.string.guide_lang)
    return remember(lang) {
        guideCache.getOrPut(lang) {
            val text = try {
                ctx.assets.open("guide/$lang.md").bufferedReader(Charsets.UTF_8).use { it.readText() }
            } catch (e: Exception) {
                "# Guide\n\n" + e
            }
            Guide.parse(text)
        }
    }
}

@Composable
fun HelpScreen(vm: AppViewModel, anchor: String?) {
    val sections = rememberGuide()
    var query by rememberSaveable { mutableStateOf("") }
    var showToc by rememberSaveable { mutableStateOf(anchor == null) }
    val list = rememberLazyListState()
    val scope = rememberCoroutineScope()
    val visible = remember(sections, query) { sections.filter { it.matches(query) } }
    // index in the LazyColumn: item 0 = search hint / TOC, then one item per section
    LaunchedEffect(anchor, sections) {
        if (anchor != null) {
            val i = sections.indexOfFirst { it.anchor == anchor }
            if (i >= 0) list.scrollToItem(i + 1)
        }
    }
    // a new search shows its results from the top (result count first)
    LaunchedEffect(query) { if (query.isNotBlank()) list.scrollToItem(0) }
    Scaffold(topBar = { AppTopBar(stringResource(R.string.guide), { vm.back() }) }) { pad ->
        Column(Modifier.padding(pad).imePadding().fillMaxSize()) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                singleLine = true,
                leadingIcon = { Icon(Icons.Filled.Search, null) },
                trailingIcon = if (query.isEmpty()) null else {
                    { IconButton(onClick = { query = "" }) { Icon(Icons.Filled.Close, stringResource(R.string.clear)) } }
                },
                placeholder = { Text(stringResource(R.string.guide_search)) },
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp).testTag("help-search"),
            )
            LazyColumn(
                state = list,
                contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
                modifier = Modifier.testTag("help-list"),
            ) {
                item(key = "top") {
                    if (query.isNotBlank()) {
                        Text(
                            stringResource(R.string.guide_results, visible.size),
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(vertical = 4.dp).testTag("help-result-count"),
                        )
                    } else {
                        TocCard(sections, showToc, { showToc = it }) { idx -> scope.launch { list.animateScrollToItem(idx + 1) } }
                    }
                }
                val shown = if (query.isBlank()) sections else visible
                itemsIndexed(shown, key = { i, s -> (s.anchor ?: "s") + "-" + i }) { _, s ->
                    SectionView(s, query)
                }
            }
        }
    }
}

@Composable
private fun TocCard(sections: List<Section>, open: Boolean, onToggle: (Boolean) -> Unit, onGo: (Int) -> Unit) {
    Card(Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
        Column(Modifier.padding(12.dp)) {
            Row(Modifier.fillMaxWidth().clickable { onToggle(!open) }) {
                Text(stringResource(R.string.guide_toc), style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
                Text(if (open) "▲" else "▼")
            }
            if (open) sections.forEachIndexed { i, s ->
                if (i == 0) return@forEachIndexed
                val isGroup = s.level == 1
                Text(
                    inlineText(s.title, null),
                    style = if (isGroup) MaterialTheme.typography.titleSmall else MaterialTheme.typography.bodyMedium,
                    color = if (isGroup) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { onGo(i) }
                        .padding(start = if (isGroup) 0.dp else 14.dp, top = if (isGroup) 10.dp else 4.dp, bottom = 4.dp)
                        .testTag("toc-" + (s.anchor ?: i.toString())),
                )
            }
        }
    }
}

private val bodyStyle = TextStyle(fontSize = 16.sp, lineHeight = 27.sp)

@Composable
private fun SectionView(s: Section, query: String) {
    Column(Modifier.fillMaxWidth().testTag("help-section-" + (s.anchor ?: "x")), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (s.level == 1) {
            HorizontalDivider(Modifier.padding(top = 18.dp))
            Text(inlineText(s.title, query), style = MaterialTheme.typography.headlineSmall, color = MaterialTheme.colorScheme.primary)
        } else {
            Text(inlineText(s.title, query), style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(top = 14.dp))
        }
        SelectionContainer {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                s.blocks.forEach { b -> BlockView(b, query) }
            }
        }
    }
}

@Composable
private fun BlockView(b: Block, query: String) {
    when (b) {
        is Block.Heading -> Text(inlineText(b.text, query), style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.secondary, modifier = Modifier.padding(top = 8.dp))
        is Block.Para -> Text(inlineText(b.text, query), style = bodyStyle)
        is Block.Bullet -> Row {
            Text("•  ", style = bodyStyle, color = MaterialTheme.colorScheme.primary)
            Text(inlineText(b.text, query), style = bodyStyle)
        }
        is Block.Numbered -> Row {
            Text("${b.n}.  ", style = bodyStyle, color = MaterialTheme.colorScheme.primary)
            Text(inlineText(b.text, query), style = bodyStyle)
        }
        is Block.Note -> Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.tertiaryContainer),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(inlineText(b.text, query), style = bodyStyle, modifier = Modifier.padding(12.dp))
        }
        is Block.Code -> CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
            Text(
                b.text,
                fontFamily = FontFamily.Monospace,
                fontSize = 13.sp,
                softWrap = false,
                modifier = Modifier
                    .fillMaxWidth()
                    .background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(8.dp))
                    .horizontalScroll(rememberScrollState())
                    .padding(10.dp),
            )
        }
    }
}

/** Markdown inline spans → AnnotatedString; search matches are highlighted. Code is isolated LTR. */
@Composable
fun inlineText(text: String, query: String?): AnnotatedString {
    val codeBg = MaterialTheme.colorScheme.surfaceVariant
    val link = MaterialTheme.colorScheme.primary
    val base = buildAnnotatedString {
        for (sp in Guide.inline(text)) {
            when (sp) {
                is Guide.Span.Text -> append(sp.s)
                is Guide.Span.Bold -> withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append(sp.s) }
                is Guide.Span.Code -> withStyle(SpanStyle(fontFamily = FontFamily.Monospace, background = codeBg, fontSize = 14.sp)) {
                    append("\u2066"); append(sp.s); append("\u2069")
                }
                is Guide.Span.Link -> withLink(LinkAnnotation.Url(sp.url)) {
                    withStyle(SpanStyle(color = link, textDecoration = TextDecoration.Underline)) { append(sp.s) }
                }
            }
        }
    }
    val q = query?.trim().orEmpty()
    if (q.isEmpty()) return base
    val hay = Guide.fold(base.text)
    val needle = Guide.fold(q)
    if (needle.isEmpty() || hay.length != base.text.length) return base
    return buildAnnotatedString {
        append(base)
        var i = hay.indexOf(needle)
        while (i >= 0) {
            addStyle(SpanStyle(background = Color(0x66FFD54F)), i, i + needle.length)
            i = hay.indexOf(needle, i + needle.length)
        }
    }
}

@Suppress("unused")
private val spacer = Modifier.width(1.dp)
