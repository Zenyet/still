use crate::state::ActiveNudge;

/// Sets macOS activation policy to Accessory so Still lives cleanly in the menu bar
/// without showing a Dock icon.
#[cfg(target_os = "macos")]
pub fn set_accessory_activation_policy() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if !app.is_null() {
            // NSApplicationActivationPolicyAccessory = 1
            let _: bool = msg_send![app, setActivationPolicy: 1_isize];
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_accessory_activation_policy() {}

/// Creates a native macOS `NSAttributedString` using Apple's SF Pro tabular-digit system font
/// (`NSFont.monospacedDigitSystemFontOfSize:weight:`), giving menu bar countdowns crisp Apple-native
/// typography with zero horizontal jitter as digits tick.
#[cfg(target_os = "macos")]
pub fn menu_bar_attributed_title(text: &str) -> objc2::rc::Retained<objc2_foundation::NSAttributedString> {
    use objc2::AnyThread;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{NSFont, NSFontAttributeName, NSFontWeightMedium};
    use objc2_foundation::{NSAttributedString, NSDictionary, NSString};

    let ns_text = NSString::from_str(text);

    unsafe {
        let font = NSFont::monospacedDigitSystemFontOfSize_weight(13.0, NSFontWeightMedium);
        let key: &NSString = NSFontAttributeName;
        let obj: &AnyObject = &font;
        let attrs = NSDictionary::from_slices(&[key], &[obj]);
        NSAttributedString::initWithString_attributes(
            NSAttributedString::alloc(),
            &ns_text,
            Some(&attrs),
        )
    }
}

/// Plays a subtle, native macOS system sound on a detached thread.
pub fn play_gentle_sound(kind: ActiveNudge) {
    #[cfg(target_os = "macos")]
    {
        let sound_path = match kind {
            ActiveNudge::Water => "/System/Library/Sounds/Glass.aiff",
            ActiveNudge::Stand => "/System/Library/Sounds/Tink.aiff",
            ActiveNudge::BreakDone => "/System/Library/Sounds/Hero.aiff",
        };
        std::thread::spawn(move || {
            let _ = std::process::Command::new("/usr/bin/afplay")
                .arg("-v")
                .arg("0.45")
                .arg(sound_path)
                .status();
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = kind;
    }
}

/// Sends a native macOS user notification (optional, controlled by settings).
pub fn send_system_notification(title: &str, body: &str) {
    #[cfg(target_os = "macos")]
    {
        let title = title.replace('"', "\\\"");
        let body = body.replace('"', "\\\"");
        let script = format!("display notification \"{body}\" with title \"{title}\"");
        std::thread::spawn(move || {
            let _ = std::process::Command::new("/usr/bin/osascript")
                .arg("-e")
                .arg(script)
                .status();
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, body);
    }
}
