package com.ahuracode.pdfknife.core

/** JNI entry points of libpdfknife.so (android-bridge crate). */
object NativeBridge {
    val loadError: Throwable? = try {
        System.loadLibrary("pdfknife")
        null
    } catch (t: Throwable) {
        t
    }

    /**
     * Runs `pdf-knife <args…>` with the original clap parser.
     * All stdout/stderr output is written to [logPath].
     * Returns the exit code (0 ok, 1 error, 101 panic, negative = bridge failure).
     */
    @JvmStatic
    external fun run(args: Array<String>, logPath: String): Int

    @JvmStatic
    external fun version(): String

    /** Verbose mode: native panics also write a backtrace into the run log. */
    @JvmStatic
    external fun setVerbose(on: Boolean)
}
