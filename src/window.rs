//! The main window: a web page (ui.html) inside the app. It loads nothing from the internet.
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSBackingStoreType, NSColor, NSWindow, NSWindowStyleMask, NSWindowTitleVisibility};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString, ns_string};
use objc2_web_kit::{WKScriptMessage, WKScriptMessageHandler, WKUserContentController, WKWebView, WKWebViewConfiguration};

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "HoldTalkBridge"]
    pub struct Bridge;

    unsafe impl NSObjectProtocol for Bridge {}

    unsafe impl WKScriptMessageHandler for Bridge {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn received(&self, _: &WKUserContentController, m: &WKScriptMessage) {
            if let Ok(s) = unsafe { m.body() }.downcast::<NSString>() {
                crate::from_page(&s.to_string());
            }
        }
    }

    unsafe impl NSApplicationDelegate for Bridge {
        /// Opening the app again brings its window back.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopen(&self, _: &NSApplication, _: bool) -> bool {
            crate::open_window();
            false
        }
    }

    impl Bridge {
        #[unsafe(method(openWindow:))]
        fn open_window(&self, _: Option<&objc2::runtime::AnyObject>) {
            crate::open_window();
        }
    }
);

impl Bridge {
    pub fn new(mtm: MainThreadMarker) -> Retained<Bridge> {
        unsafe { msg_send![Bridge::alloc(mtm), init] }
    }
}

pub struct Window {
    pub window: Retained<NSWindow>,
    pub page: Retained<WKWebView>,
}

impl Window {
    pub fn new(mtm: MainThreadMarker, bridge: &Bridge) -> Window {
        let frame = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(1080.0, 720.0));
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                frame,
                NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable | NSWindowStyleMask::Resizable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(ns_string!("HoldTalk"));
        window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        window.setTitlebarAppearsTransparent(true);
        window.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(0.965, 0.957, 0.937, 1.0)));
        window.setContentMinSize(CGSize::new(860.0, 560.0));
        window.center();
        let page = unsafe {
            let config = WKWebViewConfiguration::new(mtm);
            config.userContentController().addScriptMessageHandler_name(ProtocolObject::from_ref(bridge), ns_string!("app"));
            let page = WKWebView::initWithFrame_configuration(WKWebView::alloc(mtm), frame, &config);
            page.loadHTMLString_baseURL(&NSString::from_str(include_str!("ui.html")), None);
            page
        };
        window.setContentView(Some(&page));
        Window { window, page }
    }

    pub fn send(&self, state: &serde_json::Value) {
        self.run(&format!("window.update && update({state})"));
    }

    pub fn insert(&self, text: &str) {
        self.run(&format!("window.insert && insert({})", serde_json::json!(text)));
    }

    fn run(&self, js: &str) {
        unsafe { self.page.evaluateJavaScript_completionHandler(&NSString::from_str(js), None) };
    }
}
