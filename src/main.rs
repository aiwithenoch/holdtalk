//! HoldTalk: hold a key, speak, let go; the text is typed where you are working.
mod fnkey;
mod mic;
mod paste;
mod pill;
mod press;
mod smart;
mod speech;
mod store;
mod text;
mod window;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject, Sel};
use objc2::{MainThreadMarker, class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSEvent, NSEventMask, NSEventType, NSImage, NSMenu, NSMenuItem, NSPasteboard, NSPasteboardTypeString, NSStatusBar, NSStatusItem, NSWorkspace};
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSTimer, ns_string};
use pill::{Mode, Pill};
use press::{Act, Press};
use std::cell::RefCell;
use std::ffi::c_void;
use std::path::PathBuf;
use std::process::Command;
use std::ptr::NonNull;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;
use store::{Pair, Store};
use window::{Bridge, Window};

const MIN_SAMPLES: usize = 16_000 * 3 / 10; // ignore taps shorter than 0.3 s

/// Id, key code, and the modifier bit that is set while that exact key is down.
const SHORTCUTS: [(&str, u16, usize); 3] = [("right-option", 61, 0x40), ("right-command", 54, 0x10), ("fn", 63, 0x80_0000)];
const LANGUAGES: [&str; 4] = ["en", "es", "it", "pt"];

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
}
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}
#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {}
unsafe extern "C" {
    static _dispatch_main_q: c_void;
    fn dispatch_async_f(queue: *const c_void, ctx: *mut c_void, work: extern "C" fn(*mut c_void));
    fn pthread_set_qos_class_self_np(class: u32, priority: i32) -> i32;
}

enum Key {
    Down,
    Up(String), // the language to recognize
    Cancel,
}

/// Everything on screen, and the saved data. Main thread only.
struct App {
    item: Retained<NSStatusItem>,
    status: Retained<NSMenuItem>,
    pill: Pill,
    window: Window,
    store: Store,
    problem: String,
    keys: Sender<Key>,
    _bridge: Retained<Bridge>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static PRESS: RefCell<Press> = RefCell::new(Press::default());
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with_borrow_mut(|a| a.as_mut().map(f))
}

/// Run `f` on the main thread.
fn on_main(f: impl FnOnce() + Send + 'static) {
    extern "C" fn run(ctx: *mut c_void) {
        let f = unsafe { Box::from_raw(ctx as *mut Box<dyn FnOnce() + Send>) };
        f();
    }
    let f: Box<Box<dyn FnOnce() + Send>> = Box::new(Box::new(f));
    unsafe { dispatch_async_f(&raw const _dispatch_main_q, Box::into_raw(f) as *mut c_void, run) };
}

fn every(seconds: f64, repeats: bool, f: impl Fn(&NSTimer) + 'static) {
    let b = RcBlock::new(move |t: NonNull<NSTimer>| f(unsafe { t.as_ref() }));
    unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(seconds, repeats, &b) };
}

impl App {
    fn icon(&self, symbol: &str) {
        let mtm = MainThreadMarker::new().expect("main thread");
        let img = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(symbol), Some(ns_string!("HoldTalk")));
        if let Some(b) = self.item.button(mtm) {
            b.setImage(img.as_deref());
        }
    }

    fn mode(&mut self, mode: Mode) {
        let was_animating = self.pill.animating();
        self.pill.set(mode);
        if self.pill.animating() && !was_animating {
            every(1.0 / 30.0, true, |t| {
                let go_on = with_app(|a| {
                    a.pill.step(mic::level());
                    a.pill.animating()
                });
                if go_on != Some(true) {
                    t.invalidate();
                }
            });
        }
        self.icon(match mode {
            Mode::Idle => "waveform",
            Mode::Listening => "mic.fill",
            Mode::Writing => "ellipsis",
        });
    }

    fn save(&mut self) {
        if let Err(e) = self.store.save() {
            self.problem = e;
        }
        self.refresh();
    }

    /// Bring the menu and the window up to date.
    fn refresh(&self) {
        fnkey::WANTED.store(self.store.shortcut == "fn", std::sync::atomic::Ordering::Relaxed);
        let ready = accessibility_allowed(false);
        let hint = match (self.problem.as_str(), ready) {
            ("", true) => "Ready",
            ("", false) => "Setup needed: open HoldTalk",
            (p, _) => p,
        };
        self.status.setTitle(&NSString::from_str(hint));
        self.window.send(&serde_json::json!({
            "shortcut": self.store.shortcut,
            "language": self.store.language,
            "history": self.store.history,
            "fillers": self.store.fillers,
            "smart": self.store.smart,
            "styles": self.store.styles,
            "dictionary": self.store.dictionary,
            "snippets": self.store.snippets,
            "scratchpad": self.store.scratchpad,
            "days": self.store.days,
            "apps": self.store.apps,
            "accessibility": ready,
            "microphone": microphone_allowed(),
            "problem": self.problem,
        }));
    }
}

/// Records while the key is held and hands each recording to the speech thread.
fn record_loop(keys: Receiver<Key>, audio: Sender<(String, Vec<f32>)>) {
    let mut rec = None;
    for k in keys {
        match k {
            Key::Down if rec.is_none() => match mic::Recording::start() {
                Ok(r) => {
                    rec = Some(r);
                    on_main(|| {
                        with_app(|a| a.mode(Mode::Listening));
                    });
                }
                Err(e) => report(e),
            },
            Key::Up(lang) => {
                if let Some(r) = rec.take() {
                    thread::sleep(Duration::from_millis(200)); // people let go on the last syllable
                    let pcm = r.stop();
                    on_main(|| {
                        with_app(|a| a.mode(Mode::Writing));
                    });
                    let _ = audio.send((lang, pcm));
                }
            }
            Key::Cancel => {
                if rec.take().is_some() {
                    on_main(|| {
                        with_app(|a| a.mode(Mode::Idle));
                    });
                }
            }
            Key::Down => {}
        }
    }
}

fn speech_loop(audio: Receiver<(String, Vec<f32>)>) {
    unsafe { pthread_set_qos_class_self_np(0x19, 0) }; // user-initiated: run on the fast cores
    let models = match speech::load(&models_dir()) {
        Ok(m) => m,
        Err(e) => return report(format!("Could not load the speech model: {e}")),
    };
    for (lang, pcm) in audio {
        let result = if pcm.len() < MIN_SAMPLES { Ok(String::new()) } else { speech::transcribe(&models, &lang, &pcm) };
        let seconds = pcm.len() as f32 / 16_000.0;
        match result {
            Ok(text) => on_main(move || finished(text, seconds)),
            Err(e) => report(e),
        }
    }
}

fn report(problem: String) {
    on_main(move || {
        PRESS.with_borrow_mut(|p| p.reset());
        with_app(|a| {
            a.mode(Mode::Idle);
            a.problem = problem;
            a.refresh();
        });
    });
}

fn finished(raw: String, seconds: f32) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().expect("main thread"));
    let front = NSWorkspace::sharedWorkspace().frontmostApplication();
    let name = front.as_ref().and_then(|a| a.localizedName()).map_or(String::new(), |n| n.to_string());
    let bundle = front.as_ref().and_then(|a| a.bundleIdentifier()).map_or(String::new(), |n| n.to_string());
    let here = app.isActive();
    let Some((text, fixes)) = with_app(|a| {
        let s = &a.store;
        text::polish(&raw, &text::Rules {
            fillers: s.fillers && s.language == "en", // "um" is a real word in Portuguese
            smart: s.smart && s.language == "en",
            style: s.style_for(&bundle),
            dictionary: &s.dictionary,
            snippets: &s.snippets,
        })
    }) else {
        return;
    };
    if !text.is_empty() && !here {
        let saved = RefCell::new(Some(paste::paste(&text)));
        every(0.6, false, move |_| {
            if let Some(s) = saved.take() {
                s.restore()
            }
        });
    }
    with_app(|a| {
        a.mode(Mode::Idle);
        a.problem.clear();
        if !text.is_empty() {
            if here {
                a.window.insert(&text); // into the field being edited in our own window
            }
            a.store.add(&text, seconds, name, fixes);
            a.save();
        }
    });
}

fn models_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("own path");
    exe.parent().unwrap().join("../Resources")
}

fn act(act: Option<Act>) {
    let Some(act) = act else { return };
    with_app(|a| {
        let _ = a.keys.send(match act {
            Act::Start => Key::Down,
            Act::Finish => Key::Up(a.store.language.clone()),
            Act::Cancel => Key::Cancel,
        });
    });
}

/// Our shortcut going down or up. `time` in seconds.
fn shortcut(down: bool, time: f64) {
    act(PRESS.with_borrow_mut(|p| if down { Some(p.down(time)) } else { p.up(time) }));
}

/// Any key on the keyboard, except Fn when `fnkey` catches it.
fn key_changed(e: &NSEvent) {
    if e.r#type() == NSEventType::KeyDown {
        return act(PRESS.with_borrow_mut(|p| p.other_key()));
    }
    let ours = with_app(|a| SHORTCUTS.iter().find(|s| s.0 == a.store.shortcut)).flatten();
    if let Some(&(_, code, bit)) = ours
        && e.keyCode() == code
    {
        shortcut(e.modifierFlags().0 as usize & bit != 0, e.timestamp());
    }
}

/// While HoldTalk's own window is in front. Needs no permission.
fn watch_key_here() {
    let here = RcBlock::new(|e: NonNull<NSEvent>| -> *mut NSEvent {
        key_changed(unsafe { e.as_ref() });
        e.as_ptr()
    });
    // kept for the life of the app
    std::mem::forget(unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::FlagsChanged | NSEventMask::KeyDown, &here) });
}

fn watch_key_elsewhere() {
    let elsewhere = RcBlock::new(|e: NonNull<NSEvent>| key_changed(unsafe { e.as_ref() }));
    std::mem::forget(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::FlagsChanged | NSEventMask::KeyDown, &elsewhere));
}

fn accessibility_allowed(ask: bool) -> bool {
    let options = NSDictionary::from_slices(&[ns_string!("AXTrustedCheckOptionPrompt")], &[&*NSNumber::new_bool(ask)]);
    unsafe { AXIsProcessTrustedWithOptions(&raw const *options as *const c_void) }
}

/// macOS only delivers key presses and accepts our paste once Accessibility is allowed.
fn wait_for_accessibility() {
    if accessibility_allowed(false) {
        watch_key_elsewhere();
        fnkey::catch();
        with_app(|a| a.refresh());
    } else {
        every(1.0, false, |_| wait_for_accessibility());
    }
}

fn microphone_allowed() -> bool {
    let status: isize = unsafe { msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: ns_string!("soun")] };
    status == 3
}

fn ask_for_microphone() {
    let done = RcBlock::new(|_: Bool| {
        on_main(|| {
            with_app(|a| a.refresh());
        });
    });
    let _: () = unsafe { msg_send![class!(AVCaptureDevice), requestAccessForMediaType: ns_string!("soun"), completionHandler: &*done] };
}

fn open_window() {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().expect("main thread"));
    with_app(|a| {
        a.refresh();
        a.window.window.makeKeyAndOrderFront(None);
    });
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
}

#[derive(serde::Deserialize)]
struct Request {
    action: String,
    #[serde(default)]
    value: String,
    #[serde(default)]
    id: u64,
    #[serde(default)]
    pairs: Vec<Pair>,
}

/// A click in the window.
fn from_page(message: &str) {
    let Ok(r) = serde_json::from_str::<Request>(message) else { return };
    let settings = |pane: &str| {
        let _ = Command::new("/usr/bin/open").arg(format!("x-apple.systempreferences:com.apple.preference.security?Privacy_{pane}")).spawn();
    };
    match r.action.as_str() {
        "accessibility" => {
            accessibility_allowed(true); // puts HoldTalk in the list
            settings("Accessibility");
        }
        "microphone" => {
            ask_for_microphone();
            let status: isize = unsafe { msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: ns_string!("soun")] };
            if status != 0 {
                settings("Microphone");
            }
        }
        _ => {
            with_app(|a| match r.action.as_str() {
                "ready" => a.refresh(),
                "copy" => {
                    if let Some(e) = a.store.history.iter().find(|e| e.id == r.id) {
                        let board = NSPasteboard::generalPasteboard();
                        board.clearContents();
                        board.setString_forType(&NSString::from_str(&e.text), unsafe { NSPasteboardTypeString });
                    }
                }
                "delete" => {
                    a.store.history.retain(|e| e.id != r.id);
                    a.save();
                }
                "clear" => {
                    a.store.history.clear();
                    a.save();
                }
                "shortcut" if SHORTCUTS.iter().any(|s| s.0 == r.value) => {
                    if PRESS.with_borrow_mut(|p| p.reset()) {
                        let _ = a.keys.send(Key::Up(a.store.language.clone()));
                    }
                    a.store.shortcut = r.value.clone();
                    a.save();
                }
                "scratchpad" => {
                    // no refresh: the page is being typed in
                    a.store.scratchpad = r.value.clone();
                    if let Err(e) = a.store.save() {
                        a.problem = e;
                        a.refresh();
                    }
                }
                "dictionary" => {
                    a.store.dictionary = r.pairs.clone();
                    a.save();
                }
                "snippets" => {
                    a.store.snippets = r.pairs.clone();
                    a.save();
                }
                "fillers" => {
                    a.store.fillers = r.value == "on";
                    a.save();
                }
                "smart" => {
                    a.store.smart = r.value == "on";
                    a.save();
                }
                "style" => {
                    if let Some((kind, style)) = r.value.split_once('=') {
                        a.store.styles.insert(kind.into(), style.into());
                        a.save();
                    }
                }
                "copy-text" => {
                    let board = NSPasteboard::generalPasteboard();
                    board.clearContents();
                    board.setString_forType(&NSString::from_str(&r.value), unsafe { NSPasteboardTypeString });
                }
                "language" if LANGUAGES.contains(&r.value.as_str()) => {
                    a.store.language = r.value.clone();
                    a.save();
                }
                _ => {}
            });
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 2 && args[1] == "--transcribe" {
        let m = speech::load(&models_dir()).expect("models");
        for f in &args[2..] {
            let pcm = speech::read_wav(f).expect("wav");
            let t = std::time::Instant::now();
            let text = speech::transcribe(&m, "en", &pcm).expect("transcribe");
            println!("{:.1}s audio, {} ms: {text}", pcm.len() as f32 / 16000.0, t.elapsed().as_millis());
            let rules = text::Rules { fillers: true, smart: true, style: "formal", dictionary: &[], snippets: &[] };
            println!("  typed as: {:?}", text::polish(&text, &rules).0);
        }
        return;
    }

    let mtm = MainThreadMarker::new().expect("main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let bridge = Bridge::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*bridge)));

    let item = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
    let menu = NSMenu::new(mtm);
    let status = NSMenuItem::new(mtm);
    let open = NSMenuItem::new(mtm);
    open.setTitle(ns_string!("Open HoldTalk"));
    let quit = NSMenuItem::new(mtm);
    quit.setTitle(ns_string!("Quit HoldTalk"));
    unsafe {
        open.setAction(Some(sel!(openWindow:)));
        open.setTarget(Some(&bridge));
        quit.setAction(Some(sel!(terminate:)));
    }
    menu.addItem(&status);
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&open);
    menu.addItem(&quit);
    item.setMenu(Some(&menu));

    // the menu bar shown while HoldTalk is in front
    let bar = NSMenu::new(mtm);
    let entry = |menu: &NSMenu, title: &str, action, key: &str| {
        let i = NSMenuItem::new(mtm);
        i.setTitle(&NSString::from_str(title));
        i.setKeyEquivalent(&NSString::from_str(key));
        unsafe { i.setAction(Some(action)) };
        menu.addItem(&i);
    };
    let main = NSMenu::new(mtm);
    entry(&main, "Hide HoldTalk", sel!(hide:), "h");
    entry(&main, "Quit HoldTalk", sel!(terminate:), "q");
    let edit = NSMenu::new(mtm);
    edit.setTitle(ns_string!("Edit"));
    entry(&edit, "Undo", Sel::register(c"undo:"), "z");
    entry(&edit, "Cut", sel!(cut:), "x");
    entry(&edit, "Copy", sel!(copy:), "c");
    entry(&edit, "Paste", sel!(paste:), "v");
    entry(&edit, "Select All", sel!(selectAll:), "a");
    let view = NSMenu::new(mtm);
    view.setTitle(ns_string!("Window"));
    entry(&view, "Close", sel!(performClose:), "w");
    entry(&view, "Minimize", sel!(performMiniaturize:), "m");
    for m in [&main, &edit, &view] {
        let i = NSMenuItem::new(mtm);
        i.setSubmenu(Some(m));
        bar.addItem(&i);
    }
    app.setMainMenu(Some(&bar));

    let (keys, key_rx) = channel();
    let (audio, audio_rx) = channel();
    let window = Window::new(mtm, &bridge);
    APP.set(Some(App { item, status, pill: Pill::new(mtm), window, store: Store::load(), problem: String::new(), keys, _bridge: bridge }));
    thread::spawn(move || record_loop(key_rx, audio));
    thread::spawn(move || speech_loop(audio_rx));

    with_app(|a| a.mode(Mode::Idle));
    open_window();
    ask_for_microphone();
    watch_key_here();
    wait_for_accessibility();
    app.run();
}
