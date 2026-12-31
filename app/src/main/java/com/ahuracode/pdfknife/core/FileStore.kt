package com.ahuracode.pdfknife.core

import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import androidx.core.content.FileProvider
import java.io.File
import java.util.UUID

/** A file copied into the app cache so the native core can open it by path. */
data class PickedFile(val name: String, val path: String) {
    val file: File get() = File(path)
}

object FileStore {
    private const val MAX_AGE_MS = 24L * 60 * 60 * 1000

    fun inputsDir(ctx: Context) = File(ctx.cacheDir, "in").apply { mkdirs() }
    fun outputsDir(ctx: Context) = File(ctx.cacheDir, "out").apply { mkdirs() }
    fun rawDir(ctx: Context) = File(ctx.cacheDir, "raw").apply { mkdirs() }

    /** New empty directory for one tool run. */
    fun newRunDir(ctx: Context): File =
        File(outputsDir(ctx), "${System.currentTimeMillis()}-${UUID.randomUUID().toString().take(6)}").apply { mkdirs() }

    fun displayName(ctx: Context, uri: Uri): String {
        var name: String? = null
        try {
            ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) name = c.getString(0)
            }
        } catch (_: Exception) {
        }
        if (name.isNullOrBlank()) name = uri.lastPathSegment?.substringAfterLast('/')
        return sanitize(name ?: "file")
    }

    /** Copy a SAF document into the cache. */
    fun import(ctx: Context, uri: Uri): PickedFile {
        val name = displayName(ctx, uri)
        val dir = File(inputsDir(ctx), UUID.randomUUID().toString().take(8)).apply { mkdirs() }
        val dest = File(dir, name)
        ctx.contentResolver.openInputStream(uri).use { input ->
            requireNotNull(input) { "cannot open $uri" }
            dest.outputStream().use { input.copyTo(it) }
        }
        return PickedFile(name, dest.absolutePath)
    }

    fun saveTo(ctx: Context, src: File, dest: Uri) {
        ctx.contentResolver.openOutputStream(dest, "wt").use { out ->
            requireNotNull(out) { "cannot write $dest" }
            src.inputStream().use { it.copyTo(out) }
        }
    }

    fun share(ctx: Context, file: File, mime: String = mimeFor(file.name)) {
        val uri = FileProvider.getUriForFile(ctx, ctx.packageName + ".files", file)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = mime
            putExtra(Intent.EXTRA_STREAM, uri)
            clipData = ClipData.newRawUri(file.name, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        ctx.startActivity(Intent.createChooser(send, file.name).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    }

    fun mimeFor(name: String): String {
        val ext = name.substringAfterLast('.', "").lowercase()
        return when (ext) {
            "pdf" -> "application/pdf"
            "txt", "log" -> "text/plain"
            "md" -> "text/markdown"
            "" -> "application/octet-stream"
            else -> MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "application/octet-stream"
        }
    }

    fun sanitize(name: String): String {
        val cleaned = name.replace(Regex("[\\\\/:*?\"<>|\\u0000-\\u001f]"), "_").trim().trimStart('-', '.')
        return cleaned.ifBlank { "file" }.take(120)
    }

    /** Remove cached inputs/outputs/logs older than a day. */
    fun cleanup(ctx: Context) {
        val now = System.currentTimeMillis()
        listOf("in", "out", "logs", "exports").forEach { sub ->
            File(ctx.cacheDir, sub).listFiles()?.forEach { f ->
                if (now - f.lastModified() > MAX_AGE_MS) f.deleteRecursively()
            }
        }
    }
}
