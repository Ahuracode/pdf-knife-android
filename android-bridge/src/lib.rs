//! JNI bridge for PDF Knife (Android port of https://github.com/zeromoul/pdf-knife).
//!
//! Exposes one generic entry point: the app passes the subcommand name plus its
//! argument vector, exactly as on the command line. The arguments are parsed by
//! the *original* clap definition (`pdf_knife::cli`), so every command, flag and
//! default behaves identically to the desktop CLI. Everything the command writes
//! to stdout/stderr is captured into a log file that the app then displays.

use std::fs::File;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::sync::Mutex;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

/// Commands share the process-wide stdout/stderr, so runs are serialized.
static RUN_LOCK: Mutex<()> = Mutex::new(());

/// Same stack size the original `main` uses for its worker thread.
const STACK_SIZE: usize = 8 * 1024 * 1024;

/// Exit code for a panic inside a command (same as Rust's default panic exit code).
pub const EXIT_PANIC: i32 = 101;

/// Verbose mode (app setting "verbose logging"): panics also print a full backtrace.
static VERBOSE: AtomicBool = AtomicBool::new(false);
static PANIC_HOOK: Once = Once::new();

pub fn set_verbose(on: bool) {
    VERBOSE.store(on, Ordering::Relaxed);
}

/// A panic inside a command is caught (the worker thread's `join` fails → exit code 101).
/// This hook writes the panic message — and in verbose mode a backtrace — to stderr, which is
/// redirected into the run's log file, so the app can show and log it.
fn install_panic_hook() {
    PANIC_HOOK.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            // "PANIC" stays untranslated: the app recognizes failed runs by it.
            eprintln!("PANIC ({}): {info}", pdf_knife::i18n::t("native core"));
            if VERBOSE.load(Ordering::Relaxed) {
                eprintln!("{}:\n{}", pdf_knife::i18n::t("Backtrace"), std::backtrace::Backtrace::force_capture());
            } else {
                eprintln!("{}", pdf_knife::i18n::t("(enable verbose logging in Settings to capture a native backtrace)"));
            }
        }));
    });
}

/// Run `pdf-knife <args...>` and capture everything written to stdout/stderr into `log_path`.
///
/// Output language: `--lang fa|en` in `args`, else `PDFKNIFE_LANG`, else Persian (see
/// `pdf_knife::i18n`). Returns 0 on success, 1 on error (message printed as `خطا: …` /
/// `Error: …`, like the CLI),
/// 101 on panic, -1 if the log file could not be created.
pub fn run_captured(args: Vec<String>, log_path: &str) -> i32 {
    let mut argv = Vec::with_capacity(args.len() + 1);
    argv.push("pdf-knife".to_string());
    argv.extend(args);
    run_captured_with(move || pdf_knife::run_from_args(argv), log_path)
}

/// Run `job` on an 8 MB worker thread with stdout/stderr captured into `log_path`.
pub fn run_captured_with<F>(job: F, log_path: &str) -> i32
where
    F: FnOnce() -> anyhow::Result<()> + Send + 'static,
{
    install_panic_hook();
    let _guard = RUN_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let log = match File::create(log_path) {
        Ok(f) => f,
        Err(_) => return -1,
    };
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();

    let fd = log.as_raw_fd();
    // SAFETY: plain POSIX fd juggling; fds are restored below.
    let (saved_out, saved_err) = unsafe {
        let so = libc::dup(1);
        let se = libc::dup(2);
        libc::dup2(fd, 1);
        libc::dup2(fd, 2);
        (so, se)
    };

    let handle = std::thread::Builder::new().stack_size(STACK_SIZE).spawn(job);

    let code = match handle {
        Ok(h) => match h.join() {
            Ok(Ok(())) => 0,
            Ok(Err(e)) => {
                eprintln!("{}", pdf_knife::i18n::error_text(&e));
                1
            }
            Err(_) => EXIT_PANIC, // panic message already printed by the panic hook
        },
        Err(e) => {
            eprintln!("{}: {}: {e}", pdf_knife::i18n::t("Error"), pdf_knife::i18n::t("cannot start worker thread"));
            1
        }
    };

    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    unsafe {
        if saved_out >= 0 {
            libc::dup2(saved_out, 1);
            libc::close(saved_out);
        }
        if saved_err >= 0 {
            libc::dup2(saved_err, 2);
            libc::close(saved_err);
        }
    }
    drop(log);
    code
}

#[allow(non_snake_case)]
mod jni_api {
    use jni::JNIEnv;
    use jni::objects::{JClass, JObjectArray, JString};
    use jni::sys::{jint, jstring};

    fn collect_args(env: &mut JNIEnv, args: &JObjectArray) -> jni::errors::Result<Vec<String>> {
        let n = env.get_array_length(args)?;
        let mut out = Vec::with_capacity(n as usize);
        for i in 0..n {
            let obj = env.get_object_array_element(args, i)?;
            let js = JString::from(obj);
            let s: String = env.get_string(&js)?.into();
            out.push(s);
        }
        Ok(out)
    }

    /// `external fun run(args: Array<String>, logPath: String): Int`
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_ahuracode_pdfknife_core_NativeBridge_run<'l>(
        mut env: JNIEnv<'l>,
        _class: JClass<'l>,
        args: JObjectArray<'l>,
        log_path: JString<'l>,
    ) -> jint {
        let args = match collect_args(&mut env, &args) {
            Ok(a) => a,
            Err(_) => return -2,
        };
        let log: String = match env.get_string(&log_path) {
            Ok(s) => s.into(),
            Err(_) => return -2,
        };
        super::run_captured(args, &log)
    }

    /// `external fun setVerbose(on: Boolean)`
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_ahuracode_pdfknife_core_NativeBridge_setVerbose<'l>(
        _env: JNIEnv<'l>,
        _class: JClass<'l>,
        on: jni::sys::jboolean,
    ) {
        super::set_verbose(on != 0);
    }

    /// `external fun version(): String`
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_ahuracode_pdfknife_core_NativeBridge_version<'l>(
        env: JNIEnv<'l>,
        _class: JClass<'l>,
    ) -> jstring {
        env.new_string(env!("CARGO_PKG_VERSION"))
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }
}
