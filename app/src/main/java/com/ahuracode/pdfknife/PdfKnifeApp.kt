package com.ahuracode.pdfknife

import android.app.Application
import android.content.Context
import com.ahuracode.pdfknife.core.Settings
import com.ahuracode.pdfknife.log.AppLog

class PdfKnifeApp : Application() {
    override fun attachBaseContext(base: Context) {
        super.attachBaseContext(Settings.wrap(base))
    }

    override fun onCreate() {
        super.onCreate()
        AppLog.init(this)
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { t, e ->
            AppLog.crash(t, e)
            previous?.uncaughtException(t, e)
        }
        AppLog.d("App started", AppLog.env.toString())
    }
}
