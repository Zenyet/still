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

/// Plays a subtle, native system sound on a detached thread.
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
    #[cfg(target_os = "windows")]
    {
        let sound_path = match kind {
            ActiveNudge::Water => r"C:\Windows\Media\Windows Notify System Generic.wav",
            ActiveNudge::Stand => r"C:\Windows\Media\Windows Notify.wav",
            ActiveNudge::BreakDone => r"C:\Windows\Media\chimes.wav",
        };
        std::thread::spawn(move || {
            #[link(name = "winmm")]
            unsafe extern "system" {
                fn PlaySoundW(
                    psz_sound: *const u16,
                    hmod: *mut std::ffi::c_void,
                    fdw_sound: u32,
                ) -> i32;
            }
            #[link(name = "user32")]
            unsafe extern "system" {
                fn MessageBeep(u_type: u32) -> i32;
            }
            const SND_FILENAME: u32 = 0x0002_0000;
            const SND_NODEFAULT: u32 = 0x0002;
            const MB_ICONASTERISK: u32 = 0x0000_0040;

            let wide: Vec<u16> = sound_path.encode_utf16().chain(std::iter::once(0)).collect();
            let ok = unsafe {
                PlaySoundW(
                    wide.as_ptr(),
                    std::ptr::null_mut(),
                    SND_FILENAME | SND_NODEFAULT,
                )
            };
            if ok == 0 {
                unsafe {
                    MessageBeep(MB_ICONASTERISK);
                }
            }
        });
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let sound_path = match kind {
            ActiveNudge::Water => "/usr/share/sounds/freedesktop/stereo/message.oga",
            ActiveNudge::Stand => "/usr/share/sounds/freedesktop/stereo/bell.oga",
            ActiveNudge::BreakDone => "/usr/share/sounds/freedesktop/stereo/complete.oga",
        };
        std::thread::spawn(move || {
            let played = std::process::Command::new("paplay")
                .arg(sound_path)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !played {
                let _ = std::process::Command::new("pw-play")
                    .arg(sound_path)
                    .status();
            }
        });
    }
}

/// Sends a native system user notification (optional, controlled by settings).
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
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        let escape_xml = |s: &str| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&apos;")
        };
        let t = escape_xml(title);
        let b = escape_xml(body);
        let script = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
             [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] > $null; \
             $xml = New-Object Windows.Data.Xml.Dom.XmlDocument; \
             $xml.LoadXml('<toast><visual><binding template=\"ToastText02\"><text id=\"1\">{t}</text><text id=\"2\">{b}</text></binding></visual></toast>'); \
             $toast = New-Object Windows.UI.Notifications.ToastNotification $xml; \
             [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Still').Show($toast)"
        );
        std::thread::spawn(move || {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let _ = std::process::Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        });
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let title = title.to_string();
        let body = body.to_string();
        std::thread::spawn(move || {
            let _ = std::process::Command::new("notify-send")
                .args(["-a", "Still", &title, &body])
                .status();
        });
    }
}
