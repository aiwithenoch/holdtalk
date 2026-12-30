//! Catches the Fn key before macOS and other apps see it, so it cannot also open the emoji window.
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::time::Instant;

const FN_KEY: i64 = 63;
const EMOJI_KEY: i64 = 179; // sent by itself after a tap on Fn; this is what opens the emoji window
const FN_FLAG: u64 = 0x80_0000;
const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const FLAGS_CHANGED: u32 = 12;
const KEY_CODE: u32 = 9;

type Callback = extern "C" fn(*const c_void, u32, *mut c_void, *mut c_void) -> *mut c_void;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGEventTapCreate(at: u32, place: u32, options: u32, mask: u64, cb: Callback, user: *mut c_void) -> *mut c_void;
    fn CGEventTapEnable(tap: *mut c_void, on: bool);
    fn CGEventGetIntegerValueField(e: *mut c_void, field: u32) -> i64;
    fn CGEventGetFlags(e: *mut c_void) -> u64;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopCommonModes: *const c_void;
    fn CFMachPortCreateRunLoopSource(alloc: *const c_void, port: *mut c_void, order: isize) -> *mut c_void;
    fn CFRunLoopGetMain() -> *mut c_void;
    fn CFRunLoopAddSource(l: *mut c_void, s: *mut c_void, mode: *const c_void);
}

/// Whether Fn is our shortcut. When it is not, the key is left alone.
pub static WANTED: AtomicBool = AtomicBool::new(false);
static TAP: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

extern "C" fn on_event(_: *const c_void, kind: u32, e: *mut c_void, _: *mut c_void) -> *mut c_void {
    static CLOCK: OnceLock<Instant> = OnceLock::new();
    if kind > 0xFFFF {
        // macOS switched us off for being slow, or for a password field: carry on
        unsafe { CGEventTapEnable(TAP.load(Ordering::Relaxed), true) };
        return e;
    }
    if !WANTED.load(Ordering::Relaxed) {
        return e;
    }
    match unsafe { CGEventGetIntegerValueField(e, KEY_CODE) } {
        EMOJI_KEY => return null_mut(),
        FN_KEY if kind == FLAGS_CHANGED => {}
        _ => return e,
    }
    let down = unsafe { CGEventGetFlags(e) } & FN_FLAG != 0;
    let time = CLOCK.get_or_init(Instant::now).elapsed().as_secs_f64();
    crate::on_main(move || crate::shortcut(down, time));
    null_mut() // nobody else gets it
}

/// Needs the Accessibility permission. Call once, on the main thread.
pub fn catch() -> bool {
    unsafe {
        for place in [0, 1] {
            // as early as macOS lets us
            let tap = CGEventTapCreate(place, 0, 0, 1 << KEY_DOWN | 1 << KEY_UP | 1 << FLAGS_CHANGED, on_event, null_mut());
            if !tap.is_null() {
                TAP.store(tap, Ordering::Relaxed);
                let source = CFMachPortCreateRunLoopSource(null(), tap, 0);
                CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
                CGEventTapEnable(tap, true);
                return true;
            }
        }
    }
    false
}
