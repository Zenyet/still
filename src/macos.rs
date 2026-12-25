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

/// Returns seconds since the last user keyboard/mouse input on macOS & Windows.
/// Returns `None` on platforms where direct idle query is unavailable (falls back to sleep-gap detection).
pub fn system_idle_seconds() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        #[link(name = "CoreGraphics", kind = "framework")]
        unsafe extern "C" {
            fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
        }
        // kCGEventSourceStateCombinedSessionState = 0, kCGAnyInputEventType = !0u32
        let secs = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
        if secs.is_finite() && secs >= 0.0 {
            Some(secs.floor() as u64)
        } else {
            None
        }
    }
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct LastInputInfo {
            cb_size: u32,
            dw_time: u32,
        }
        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetTickCount() -> u32;
        }
        let mut info = LastInputInfo {
            cb_size: std::mem::size_of::<LastInputInfo>() as u32,
            dw_time: 0,
        };
        let ok = unsafe { GetLastInputInfo(&mut info) };
        if ok != 0 {
            let now_ms = unsafe { GetTickCount() };
            let elapsed_ms = now_ms.wrapping_sub(info.dw_time);
            Some(u64::from(elapsed_ms / 1000))
        } else {
            None
        }
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        None
    }
}

/// Checks whether Still is currently configured to launch automatically at OS login.
pub fn is_launch_at_login_enabled() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos_launch_agent_path().is_some_and(|p| p.exists())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "Still",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        linux_autostart_path().is_some_and(|p| p.exists())
    }
}

/// Enables or disables launching Still automatically when the user logs in.
pub fn set_launch_at_login(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let path = macos_launch_agent_path()
            .ok_or_else(|| "无法定位 LaunchAgents 目录".to_string())?;
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe_str = exe.to_string_lossy();
            let escaped = exe_str
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let plist = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.zenyet.still</string>
    <key>ProgramArguments</key>
    <array>
        <string>{escaped}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
</dict>
</plist>
"#
            );
            std::fs::write(&path, plist).map_err(|e| e.to_string())?;
        } else if path.exists() {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let status = if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let quoted = format!("\"{}\"", exe.to_string_lossy());
            std::process::Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "Still",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &quoted,
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .map_err(|e| e.to_string())?
        } else {
            std::process::Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "Still",
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .map_err(|e| e.to_string())?
        };
        if status.success() || !enabled {
            Ok(())
        } else {
            Err("写入 Windows 开机自启注册表失败".to_string())
        }
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let path = linux_autostart_path()
            .ok_or_else(|| "无法定位 autostart 目录".to_string())?;
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let desktop = format!(
                "[Desktop Entry]\nType=Application\nName=Still\nComment=喝水与久坐提醒\nExec=\"{}\"\nIcon=still\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
                exe.to_string_lossy()
            );
            std::fs::write(&path, desktop).map_err(|e| e.to_string())?;
        } else if path.exists() {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn macos_launch_agent_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    let mut p = std::path::PathBuf::from(home);
    p.push("Library");
    p.push("LaunchAgents");
    p.push("com.zenyet.still.plist");
    Some(p)
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
fn linux_autostart_path() -> Option<std::path::PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        let mut p = std::path::PathBuf::from(xdg);
        p.push("autostart");
        p.push("still.desktop");
        return Some(p);
    }
    let home = std::env::var_os("HOME")?;
    let mut p = std::path::PathBuf::from(home);
    p.push(".config");
    p.push("autostart");
    p.push("still.desktop");
    Some(p)
}
