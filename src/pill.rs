//! The small pill at the bottom of the screen: a quiet line when idle, moving bars while you speak.
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, class, msg_send};
use objc2_app_kit::{NSBackingStoreType, NSColor, NSEvent, NSPanel, NSScreen, NSWindowCollectionBehavior, NSWindowStyleMask};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};

const W: f64 = 200.0;
const H: f64 = 48.0;
const BARS: usize = 15;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Idle,
    Listening,
    Writing,
}

pub struct Pill {
    panel: Retained<NSPanel>,
    body: Retained<AnyObject>,
    bars: Vec<Retained<AnyObject>>,
    levels: [f64; BARS],
    mode: Mode,
    tick: f64,
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}

fn layer(color: &NSColor) -> Retained<AnyObject> {
    unsafe {
        let l: Retained<AnyObject> = msg_send![class!(CALayer), layer];
        paint(&l, color);
        l
    }
}

fn paint(l: &AnyObject, color: &NSColor) {
    unsafe {
        let c: *const AnyObject = msg_send![color, CGColor];
        let _: () = msg_send![l, setBackgroundColor: CgColor(c.cast())];
    }
}

/// CGColorRef, so that the Objective-C type check passes.
#[repr(transparent)]
struct CgColor(*const std::ffi::c_void);
unsafe impl objc2::Encode for CgColor {
    const ENCODING: objc2::Encoding = objc2::Encoding::Pointer(&objc2::Encoding::Struct("CGColor", &[]));
}

impl Pill {
    pub fn new(mtm: MainThreadMarker) -> Pill {
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            rect(0.0, 0.0, W, H),
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        panel.setIgnoresMouseEvents(true);
        panel.setHidesOnDeactivate(false);
        panel.setLevel(25); // above normal windows and the Dock
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary | NSWindowCollectionBehavior::Stationary,
        );
        let body = layer(&NSColor::colorWithSRGBRed_green_blue_alpha(0.07, 0.07, 0.08, 0.96));
        let edge = NSColor::colorWithSRGBRed_green_blue_alpha(1.0, 1.0, 1.0, 0.28);
        let view = panel.contentView().expect("content view");
        view.setWantsLayer(true);
        let bars: Vec<_> = (0..BARS).map(|_| layer(&NSColor::whiteColor())).collect();
        unsafe {
            let root: Retained<AnyObject> = msg_send![&view, layer];
            let c: *const AnyObject = msg_send![&edge, CGColor];
            let _: () = msg_send![&body, setBorderColor: CgColor(c.cast())];
            let _: () = msg_send![&body, setBorderWidth: 1.0f64];
            let _: () = msg_send![&root, addSublayer: &*body];
            for b in &bars {
                let _: () = msg_send![b, setCornerRadius: 1.5f64];
                let _: () = msg_send![&root, addSublayer: &**b];
            }
        }
        let mut p = Pill { panel, body, bars, levels: [0.0; BARS], mode: Mode::Idle, tick: 0.0 };
        p.set(Mode::Idle);
        p
    }

    /// On the screen the mouse is on.
    fn place(&self) {
        let mtm = MainThreadMarker::from(&*self.panel);
        let m = NSEvent::mouseLocation();
        let under_mouse = NSScreen::screens(mtm).iter().find(|s| {
            let f = s.frame();
            m.x >= f.origin.x && m.x < f.origin.x + f.size.width && m.y >= f.origin.y && m.y <= f.origin.y + f.size.height
        });
        if let Some(s) = under_mouse.or_else(|| NSScreen::mainScreen(mtm)) {
            let v = s.visibleFrame();
            self.panel.setFrameOrigin(CGPoint::new(v.origin.x + (v.size.width - W) / 2.0, v.origin.y + 6.0));
        }
        self.panel.orderFrontRegardless();
    }

    pub fn set(&mut self, mode: Mode) {
        self.mode = mode;
        self.levels = [0.0; BARS];
        self.tick = 0.0;
        self.place();
        let (w, h) = if mode == Mode::Idle { (44.0, 9.0) } else { (124.0, 36.0) };
        unsafe {
            // the size change animates by itself
            let _: () = msg_send![&self.body, setFrame: rect((W - w) / 2.0, 6.0, w, h)];
            let _: () = msg_send![&self.body, setCornerRadius: h / 2.0];
            for b in &self.bars {
                let _: () = msg_send![b, setHidden: mode == Mode::Idle];
            }
        }
        self.draw();
    }

    pub fn animating(&self) -> bool {
        self.mode != Mode::Idle
    }

    /// `level`: loudness, 0 to 1. Called about 30 times a second.
    pub fn step(&mut self, level: f64) {
        self.tick += 1.0;
        if self.mode == Mode::Listening {
            self.levels.rotate_left(1);
            self.levels[BARS - 1] = level;
        }
        self.draw();
    }

    fn draw(&self) {
        if self.mode == Mode::Idle {
            return;
        }
        unsafe {
            let _: () = msg_send![class!(CATransaction), begin];
            let _: () = msg_send![class!(CATransaction), setDisableActions: true];
            for (i, b) in self.bars.iter().enumerate() {
                let (h, alpha) = match self.mode {
                    Mode::Listening => (3.0 + 19.0 * self.levels[i], 1.0),
                    _ => (3.0, 0.3 + 0.7 * (0.5 + 0.5 * (self.tick * 0.35 - i as f64 * 0.6).sin())),
                };
                let x = W / 2.0 + (i as f64 - (BARS as f64 - 1.0) / 2.0) * 6.0 - 1.5;
                let _: () = msg_send![b, setFrame: rect(x, 24.0 - h / 2.0, 3.0, h)];
                let _: () = msg_send![b, setOpacity: alpha as f32];
            }
            let _: () = msg_send![class!(CATransaction), commit];
        }
    }
}
