//! JNI entry point Kotlin calls once at startup, before any UniFFI call.
//!
//! cpal 0.17.3's AAudio backend reads `ndk_context::android_context()` (set
//! here) from `devices()` and `get_frames_per_buffer()`; without it, both
//! panic. A library loaded through JNA (UniFFI's Kotlin bindings) never
//! triggers this on its own, so a plain JNI function does it instead.

use jni::objects::{JClass, JObject};
use jni::JNIEnv;
use std::os::raw::c_void;
use std::sync::Once;

static INIT: Once = Once::new();

#[no_mangle]
pub extern "system" fn Java_com_kiza2_musicspike_NativeInit_init<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
    context: JObject<'local>,
) {
    INIT.call_once(|| {
        let vm = env
            .get_java_vm()
            .expect("a JavaVM handle for the calling thread");
        let vm_ptr = vm.get_java_vm_pointer() as *mut c_void;

        // Must outlive this call for cpal to use it later; ndk-context holds
        // the raw pointer for the life of the process, so the ref is leaked
        // on purpose rather than dropped (which would delete it on the JVM
        // side).
        let global_context = env
            .new_global_ref(context)
            .expect("a global ref to the application Context");
        let context_ptr = global_context.as_obj().as_raw() as *mut c_void;
        std::mem::forget(global_context);

        unsafe {
            ndk_context::initialize_android_context(vm_ptr, context_ptr);
        }
    });
}
