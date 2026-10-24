//! Stands in for a yt-dlp executable, for music-core's `Command::new(yt_dlp)`.
//!
//! Two paths it needs: `libpython.so`, a sibling of this binary once AGP
//! extracts both into `nativeLibraryDir` (so `current_exe()` finds it with no
//! configuration); and the yt-dlp zipapp youtubedl-android already extracted
//! at `YoutubeDL.getInstance().init()`, which has no fixed relationship to
//! this binary's own location and arrives through `YTDLP_SCRIPT` instead --
//! set by the same Kotlin code that computes youtubedl-android's other paths.
//!
//! Spawned rather than exec'd: an exec'd process cannot log afterwards, and
//! the duration and resolved host are exactly what 0.6 has to prove. stdout is
//! captured, logged from, and then written back out unchanged -- music-core's
//! own parser reads the same bytes yt-dlp produced, oblivious to the detour.

use std::ffi::CString;
use std::io::{self, Read, Write};
use std::os::raw::{c_char, c_int};
use std::process::{Command, Stdio};
use std::time::Instant;

#[link(name = "log")]
extern "C" {
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

const ANDROID_LOG_INFO: c_int = 4;
const ANDROID_LOG_ERROR: c_int = 6;
const TAG: &str = "MusicSpike";

fn log(priority: c_int, message: &str) {
    let Ok(tag) = CString::new(TAG) else { return };
    let Ok(text) = CString::new(message) else { return };
    unsafe {
        __android_log_write(priority, tag.as_ptr(), text.as_ptr());
    }
}

/// The host of the first line that looks like a URL, never the whole line --
/// a resolved stream URL is signed and must not be logged.
fn host_only(stdout: &str) -> Option<&str> {
    let url = stdout.lines().find(|line| line.starts_with("http"))?;
    let rest = url.split_once("://")?.1;
    Some(rest.split(['/', '?', '#']).next().unwrap_or(rest))
}

fn fail(message: &str) -> ! {
    log(ANDROID_LOG_ERROR, message);
    eprintln!("{message}");
    std::process::exit(127);
}

fn main() {
    let python = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("libpython.so")))
        .unwrap_or_else(|| fail("ytdlp-shim: could not locate libpython.so beside this binary"));

    let Ok(ytdlp_script) = std::env::var("YTDLP_SCRIPT") else {
        fail("ytdlp-shim: YTDLP_SCRIPT is not set");
    };

    let forwarded: Vec<String> = std::env::args().skip(1).collect();

    log(
        ANDROID_LOG_INFO,
        &format!(
            "ytdlp-shim: running {} {} {}",
            python.display(),
            ytdlp_script,
            forwarded.join(" ")
        ),
    );

    let start = Instant::now();
    let spawned = Command::new(&python)
        .arg(&ytdlp_script)
        .args(&forwarded)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn();

    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => fail(&format!("ytdlp-shim: could not start {}: {e}", python.display())),
    };

    let mut stdout = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut stdout);
    }

    let status = match child.wait() {
        Ok(status) => status,
        Err(e) => fail(&format!("ytdlp-shim: wait failed: {e}")),
    };
    let elapsed = start.elapsed();

    log(
        ANDROID_LOG_INFO,
        &format!(
            "ytdlp-shim: resolved in {}ms exit={:?} host={}",
            elapsed.as_millis(),
            status.code(),
            host_only(&stdout).unwrap_or("<none>")
        ),
    );

    let _ = io::stdout().write_all(stdout.as_bytes());
    std::process::exit(status.code().unwrap_or(1));
}
