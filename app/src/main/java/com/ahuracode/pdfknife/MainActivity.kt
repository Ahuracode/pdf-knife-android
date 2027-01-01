package com.ahuracode.pdfknife

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.platform.LocalContext
import com.ahuracode.pdfknife.core.Settings
import com.ahuracode.pdfknife.ui.AboutScreen
import com.ahuracode.pdfknife.ui.AutoScreen
import com.ahuracode.pdfknife.ui.HelpScreen
import com.ahuracode.pdfknife.ui.LogDetailScreen
import com.ahuracode.pdfknife.ui.LogsScreen
import com.ahuracode.pdfknife.ui.SettingsScreen
import com.ahuracode.pdfknife.ui.AppViewModel
import com.ahuracode.pdfknife.ui.HomeScreen
import com.ahuracode.pdfknife.ui.OutputScreen
import com.ahuracode.pdfknife.ui.PdfKnifeTheme
import com.ahuracode.pdfknife.ui.RawScreen
import com.ahuracode.pdfknife.ui.Screen
import com.ahuracode.pdfknife.ui.ToolScreen

class MainActivity : ComponentActivity() {
    /** Public for instrumented tests. */
    val vm: AppViewModel by viewModels()

    override fun attachBaseContext(newBase: Context) {
        super.attachBaseContext(Settings.wrap(newBase))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) handleIntent(intent)
        setContent {
            PdfKnifeTheme {
                val ctx = LocalContext.current
                LaunchedEffect(vm.message) {
                    vm.message?.let { Toast.makeText(ctx, it, Toast.LENGTH_LONG).show(); vm.message = null }
                }
                BackHandler(enabled = vm.backStack.size > 1) { vm.back() }
                when (val s = vm.current) {
                    Screen.Home -> HomeScreen(vm)
                    is Screen.Tool -> ToolScreen(vm, s.cmd)
                    Screen.Raw -> RawScreen(vm)
                    Screen.About -> AboutScreen(vm)
                    is Screen.Output -> OutputScreen(vm, s.key)
                    is Screen.Help -> HelpScreen(vm, s.anchor)
                    Screen.Logs -> LogsScreen(vm)
                    is Screen.LogDetail -> LogDetailScreen(vm, s.id)
                    Screen.Settings -> SettingsScreen(vm)
                    Screen.Auto -> AutoScreen(vm)
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleIntent(intent)
    }

    /** "Open with" / "Share to" PDF Knife: the PDF becomes the current input. */
    private fun handleIntent(intent: Intent?) {
        val uri: Uri? = when (intent?.action) {
            Intent.ACTION_VIEW -> intent.data
            Intent.ACTION_SEND -> if (Build.VERSION.SDK_INT >= 33) {
                intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                @Suppress("DEPRECATION")
                intent.getParcelableExtra(Intent.EXTRA_STREAM)
            }
            else -> null
        }
        if (uri != null) vm.importFile(uri) { vm.selectCurrentPdf(it) }
    }
}
