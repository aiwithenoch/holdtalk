//! Paste text into the app in front, then put the user's clipboard back.
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardTypeString, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSString, ns_string};
use std::ffi::c_void;
use std::ptr::null;

const KEY_V: u16 = 9;
const COMMAND: u64 = 1 << 20;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreateKeyboardEvent(src: *const c_void, key: u16, down: bool) -> *mut c_void;
    fn CGEventSetFlags(e: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, e: *mut c_void);
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(o: *const c_void);
}

type Item = Retained<ProtocolObject<dyn NSPasteboardWriting>>;

/// The clipboard as it was, to be put back once the paste has been read.
pub struct Saved {
    items: Vec<Item>,
    count: isize,
}

pub fn paste(text: &str) -> Saved {
    let board = NSPasteboard::generalPasteboard();
    let mut items: Vec<Item> = Vec::new();
    if let Some(old) = board.pasteboardItems() {
        for item in old.iter() {
            let copy = NSPasteboardItem::new();
            for t in item.types().iter() {
                if let Some(d) = item.dataForType(&t) {
                    copy.setData_forType(&d, &t);
                }
            }
            items.push(ProtocolObject::from_retained(copy));
        }
    }
    board.clearContents();
    board.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString });
    // asks clipboard managers not to keep this
    board.setString_forType(ns_string!(""), ns_string!("org.nspasteboard.TransientType"));
    let count = board.changeCount();
    unsafe {
        for down in [true, false] {
            let e = CGEventCreateKeyboardEvent(null(), KEY_V, down);
            if !e.is_null() {
                CGEventSetFlags(e, COMMAND);
                CGEventPost(0, e);
                CFRelease(e);
            }
        }
    }
    Saved { items, count }
}

impl Saved {
    /// Does nothing if something else was copied in the meantime.
    pub fn restore(self) {
        let board = NSPasteboard::generalPasteboard();
        if board.changeCount() == self.count {
            board.clearContents();
            if !self.items.is_empty() {
                board.writeObjects(&NSArray::from_retained_slice(&self.items));
            }
        }
    }
}
