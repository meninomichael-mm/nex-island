#![cfg(target_os = "macos")]

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{ClassType, MainThreadMarker, MainThreadOnly, define_class};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationOptions, NSPanel, NSResponder, NSRunningApplication, NSScreen,
    NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::NSObject;
use tauri::WebviewWindow;

/// One above `NSMainMenuWindowLevel` (24): the island draws over the menu bar.
const ISLAND_LEVEL: isize = 25;
const NORMAL_LEVEL: isize = 0;

static ALLOW_KEY: AtomicBool = AtomicBool::new(false);
static PREVIOUS_APP: AtomicI32 = AtomicI32::new(0);

define_class!(
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NexIslandPanel"]
    struct NexIslandPanel;

    impl NexIslandPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            ALLOW_KEY.load(Ordering::SeqCst)
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

fn ns_window(window: &WebviewWindow) -> Option<&NSWindow> {
    MainThreadMarker::new()?;
    let ptr = window.ns_window().ok()?;
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { &*(ptr as *const NSWindow) })
}

/// Turns the island into a non-activating panel: clicking it never takes focus away from the app in front.
pub fn make_panel(window: &WebviewWindow) {
    let Some(ns) = ns_window(window) else { return };
    unsafe {
        let object = ns as *const NSWindow as *mut AnyObject;
        let class: &AnyClass = NexIslandPanel::class();
        objc2::ffi::object_setClass(object, class);
    }
    ns.setStyleMask(ns.styleMask() | NSWindowStyleMask::NonactivatingPanel);
}

/// Above the menu bar, on every desktop and over full-screen apps.
pub fn apply_level(window: &WebviewWindow) {
    let Some(ns) = ns_window(window) else { return };
    ns.setLevel(ISLAND_LEVEL);
    ns.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    ns.setHidesOnDeactivate(false);
}

pub fn normal_level(window: &WebviewWindow) {
    if let Some(ns) = ns_window(window) {
        ns.setLevel(NORMAL_LEVEL);
    }
}

fn frontmost_pid() -> Option<i32> {
    NSWorkspace::sharedWorkspace().frontmostApplication().map(|app| app.processIdentifier())
}

pub fn take_keyboard(window: &WebviewWindow) {
    let Some(ns) = ns_window(window) else { return };
    if ALLOW_KEY.swap(true, Ordering::SeqCst) {
        return;
    }
    let own = std::process::id() as i32;
    if let Some(pid) = frontmost_pid().filter(|&pid| pid != own) {
        PREVIOUS_APP.store(pid, Ordering::SeqCst);
    }
    if let Some(mtm) = MainThreadMarker::new() {
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    }
    ns.makeKeyAndOrderFront(None);
}

pub fn release_keyboard(window: &WebviewWindow) {
    if ns_window(window).is_none() || !ALLOW_KEY.swap(false, Ordering::SeqCst) {
        return;
    }
    let pid = PREVIOUS_APP.swap(0, Ordering::SeqCst);
    if pid == 0 {
        return;
    }
    let previous: Option<Retained<NSRunningApplication>> =
        NSRunningApplication::runningApplicationWithProcessIdentifier(pid);
    if let Some(app) = previous {
        app.activateWithOptions(NSApplicationActivationOptions(0));
    }
}

/// Top safe-area inset in points of the screen at this physical x/width (the notch on MacBooks), or 0.
pub fn safe_top_inset(x: f64, width: f64) -> f64 {
    let Some(mtm) = MainThreadMarker::new() else { return 0.0 };
    NSScreen::screens(mtm)
        .iter()
        .find(|screen| {
            let frame = screen.frame();
            let scale = screen.backingScaleFactor();
            (frame.origin.x * scale - x).abs() < 2.0 && (frame.size.width * scale - width).abs() < 2.0
        })
        .map(|screen| screen.safeAreaInsets().top)
        .unwrap_or(0.0)
}
