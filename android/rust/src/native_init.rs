//! The one JNI entry point Kotlin calls at startup, before any UniFFI call.
//!
//! A library loaded through JNA (UniFFI's Kotlin bindings) gets no JVM handle
//! of its own, yet two dependencies need one:
//!
//! - cpal's AAudio backend reads `ndk_context::android_context()` from
//!   `devices()` and `get_frames_per_buffer()`, and panics without it.
//! - reqwest's `rustls` feature verifies certificates through
//!   rustls-platform-verifier, which calls Android's own verifier over JNI
//!   (its Kotlin half ships as an AAR, added by the Gradle build). Without
//!   init, every HTTPS request the core makes (lrclib, NetEase, SoundCloud,
//!   YouTube Music) panics.
//!
//! jni 0.22, the version rustls-platform-verifier takes its `Env` from.
//! ndk-context only wants raw pointers, so cpal's own jni 0.21 stays inside
//! cpal.

use std::fmt;
use std::os::raw::c_void;
use std::sync::OnceLock;

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::{JClass, JObject};
use jni::{Env, EnvUnowned};

/// The first call's outcome. Later calls (the activity and the service both
/// call init) repeat it rather than initialising twice, which ndk-context
/// rejects with a panic.
static INIT: OnceLock<Result<(), String>> = OnceLock::new();

#[no_mangle]
pub extern "system" fn Java_com_kiza2_musicapp_NativeInit_init<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    context: JObject<'caller>,
) {
    // A failure is thrown into Kotlin as a RuntimeException carrying the
    // message: a core without audio or HTTPS is not one worth starting.
    unowned_env
        .with_env(|env| -> Result<(), InitError> {
            INIT.get_or_init(|| init(env, &context).map_err(|e| e.to_string()))
                .clone()
                .map_err(InitError)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

#[derive(Debug)]
struct InitError(String);

impl fmt::Display for InitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "music-core native init failed: {}", self.0)
    }
}

impl std::error::Error for InitError {}

impl From<jni::errors::Error> for InitError {
    fn from(e: jni::errors::Error) -> Self {
        InitError(e.to_string())
    }
}

fn init(env: &mut Env, context: &JObject) -> Result<(), jni::errors::Error> {
    let verifier_context = env.new_local_ref(context)?;
    rustls_platform_verifier::android::init_with_env(env, verifier_context)?;

    let vm_ptr = env.get_java_vm()?.get_raw() as *mut c_void;
    // Must outlive this call: ndk-context keeps the raw pointer for the life
    // of the process, so the global ref is leaked on purpose (dropping it
    // would delete it on the JVM side).
    let context_ptr = env.new_global_ref(context)?.into_raw() as *mut c_void;
    unsafe {
        ndk_context::initialize_android_context(vm_ptr, context_ptr);
    }
    Ok(())
}
