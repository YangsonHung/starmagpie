use cpui::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use cpui::{Waker, t};
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSMenuItem, NSView, NSWindowButton, NSWindowStyleMask};
use objc2_foundation::{MainThreadMarker, NSObject, NSPoint, NSString, ns_string};
use std::cell::Cell;

/// Return the actual right edge of the zoom button in window points.
/// AppKit can reset the button frames on resize, so adjust only displaced frames.
pub(super) fn align_window_buttons(handle: &impl HasWindowHandle, height: f32) -> Option<f32> {
    let RawWindowHandle::AppKit(raw) = handle.window_handle().ok()?.as_raw() else {
        return None;
    };
    // SAFETY: CPUI lends the live winit content view for this main-thread frame.
    let view: &NSView = unsafe { raw.ns_view.cast().as_ref() };
    let window = view.window()?;
    if window.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return Some(0.);
    }
    let close = window.standardWindowButton(NSWindowButton::CloseButton)?;
    let minimize = window.standardWindowButton(NSWindowButton::MiniaturizeButton)?;
    let zoom = window.standardWindowButton(NSWindowButton::ZoomButton)?;
    if close.isHidden() {
        return Some(0.);
    }
    // SAFETY: The window and close button are retained for this entire call.
    let parent = unsafe { close.superview()? };
    let first = close.frame().origin.x;
    let left = 15.;
    let mid_y = window.frame().size.height - f64::from(height) / 2.;
    let start = parent.convertPoint_fromView(NSPoint::new(left, mid_y), None);
    for button in [&close, &minimize, &zoom] {
        let frame = button.frame();
        let origin = NSPoint::new(
            start.x + (frame.origin.x - first),
            (start.y - frame.size.height / 2.).round(),
        );
        if frame.origin != origin {
            button.setFrameOrigin(origin);
        }
    }
    let frame = zoom.convertRect_toView(zoom.bounds(), None);
    Some((frame.origin.x + frame.size.width) as f32)
}

struct MenuState {
    requested: Cell<bool>,
    wake: Waker,
}

define_class!(
    // SAFETY: NSObject imposes no additional subclass requirements. Menu
    // actions and their state are confined to the AppKit main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = MenuState]
    struct StarMagpieSettingsTarget;

    impl StarMagpieSettingsTarget {
        #[unsafe(method(showStarMagpieSettings:))]
        fn show_settings(&self, _sender: &NSMenuItem) {
            self.ivars().requested.set(true);
            self.ivars().wake.wake();
        }
    }
);

pub(super) struct SettingsMenu {
    item: Retained<NSMenuItem>,
    // NSMenuItem holds its target weakly.
    target: Retained<StarMagpieSettingsTarget>,
}

impl SettingsMenu {
    pub(super) fn install(wake: Waker) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let app = NSApplication::sharedApplication(mtm);
        let menu = app.mainMenu()?.itemAtIndex(0)?.submenu()?;
        let target = StarMagpieSettingsTarget::alloc(mtm).set_ivars(MenuState {
            requested: Cell::new(false),
            wake,
        });
        // SAFETY: The target inherits NSObject's init and implements the
        // selector with NSMenuItem's single-sender action signature.
        let (target, item) = unsafe {
            let target: Retained<StarMagpieSettingsTarget> = msg_send![super(target), init];
            let item = NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &menu_title(),
                Some(sel!(showStarMagpieSettings:)),
                ns_string!(","),
            );
            item.setTarget(Some(&target));
            (target, item)
        };
        // Keep winit's About, Services, Hide and Quit commands in place.
        let index = menu.numberOfItems().min(2);
        menu.insertItem_atIndex(&item, index);
        menu.insertItem_atIndex(&NSMenuItem::separatorItem(mtm), index + 1);
        Some(Self { item, target })
    }

    pub(super) fn localize(&self) {
        self.item.setTitle(&menu_title());
    }

    pub(super) fn take_request(&self) -> bool {
        self.target.ivars().requested.replace(false)
    }
}

fn menu_title() -> Retained<NSString> {
    NSString::from_str(&format!("{}…", t!("settings")))
}
