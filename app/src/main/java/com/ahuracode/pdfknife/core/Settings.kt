package com.ahuracode.pdfknife.core

import android.content.Context
import android.content.res.Configuration
import java.util.Locale

/** App settings (SharedPreferences). */
object Settings {
    private const val PREFS = "settings"
    const val KEY_VERBOSE = "verbose_logging"
    const val KEY_RETENTION = "log_retention_days"
    const val KEY_LANGUAGE = "language"

    /** Choices for log retention in days; 0 = keep forever (still capped at AppLog.MAX_ENTRIES). */
    val RETENTION_CHOICES = listOf(7, 30, 90, 365, 0)

    private fun prefs(ctx: Context) = (ctx.applicationContext ?: ctx).getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun verbose(ctx: Context) = prefs(ctx).getBoolean(KEY_VERBOSE, false)
    fun setVerbose(ctx: Context, on: Boolean) = prefs(ctx).edit().putBoolean(KEY_VERBOSE, on).apply()

    fun retentionDays(ctx: Context) = prefs(ctx).getInt(KEY_RETENTION, 30)
    fun setRetentionDays(ctx: Context, d: Int) = prefs(ctx).edit().putInt(KEY_RETENTION, d).apply()

    /** "" = follow the system, otherwise a language tag ("fa", "en"). */
    fun language(ctx: Context): String = prefs(ctx).getString(KEY_LANGUAGE, "") ?: ""
    fun setLanguage(ctx: Context, tag: String) = prefs(ctx).edit().putString(KEY_LANGUAGE, tag).commit()

    /**
     * Output language of the native core (`--lang`): Persian unless English was chosen as the
     * in-app language (the system default also gives Persian core reports).
     */
    fun coreLanguage(ctx: Context): String = if (language(ctx) == "en") "en" else "fa"

    /** Context whose resources use the in-app language (if one is chosen). */
    fun wrap(base: Context): Context {
        val tag = language(base)
        if (tag.isEmpty()) return base
        val locale = Locale.forLanguageTag(tag)
        Locale.setDefault(locale)
        val conf = Configuration(base.resources.configuration)
        conf.setLocale(locale)
        conf.setLayoutDirection(locale)
        return base.createConfigurationContext(conf)
    }
}
