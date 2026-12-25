use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use cpui::{Bitmap, Waker};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{
    Icon as TrayIconImage, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

use crate::assets::AppAssets;
use crate::icons::{render_tray_stand_rgba, render_tray_water_rgba, tray_template_rgba};
use crate::state::{CatBreed, TrayVisualKind};

#[derive(Debug, Clone)]
pub enum TrayCommand {
    /// Physical pixel coordinates of the tray icon (center X, top Y, bottom Y).
    TogglePopover {
        phys_x: f64,
        phys_top: f64,
        phys_bottom: f64,
    },
    OpenPopover,
    OpenSettings,
    RecordWater,
    RecordStand,
    TogglePause,
    PauseOneHour,
    Quit,
}

pub struct TrayController {
    tray: TrayIcon,
    pause_item: MenuItem,
    paused_icon: TrayIconImage,
    paused_is_template: bool,
    cup_icons: [Option<TrayIconImage>; 4],
    cat_icons: [[Option<TrayIconImage>; 3]; 7],
    last_title: String,
    last_visual: TrayVisualKind,
    last_bucket: u8,
    last_breed: CatBreed,
}

impl TrayController {
    pub fn new(
        tx: Sender<TrayCommand>,
        waker: Waker,
        initial_title: &str,
        initial_visual: TrayVisualKind,
        initial_progress: f32,
        initial_breed: CatBreed,
        assets: &AppAssets,
    ) -> Result<Self, String> {
        let menu = Menu::new();

        let id_open = MenuId::new("still.open");
        let id_water = MenuId::new("still.water");
        let id_stand = MenuId::new("still.stand");
        let id_pause = MenuId::new("still.pause");
        let id_pause_1h = MenuId::new("still.pause_1h");
        let id_settings = MenuId::new("still.settings");
        let id_quit = MenuId::new("still.quit");

        let open_item = MenuItem::with_id(id_open.clone(), "打开 Still", true, None);
        let water_item = MenuItem::with_id(id_water.clone(), "记录喝水", true, None);
        let stand_item = MenuItem::with_id(id_stand.clone(), "开始起身活动", true, None);
        let pause_item = MenuItem::with_id(id_pause.clone(), "暂停提醒", true, None);
        let pause_1h_item = MenuItem::with_id(id_pause_1h.clone(), "暂停 1 小时", true, None);
        let settings_item = MenuItem::with_id(id_settings.clone(), "偏好设置…", true, None);
        let quit_item = MenuItem::with_id(id_quit.clone(), "退出 Still", true, None);

        let _ = menu.append(&open_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&water_item);
        let _ = menu.append(&stand_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&pause_item);
        let _ = menu.append(&pause_1h_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&settings_item);
        let _ = menu.append(&quit_item);

        let (paused_icon, paused_is_template) = match assets
            .tray_paused
            .as_ref()
            .and_then(bitmap_to_tray_icon)
        {
            Some(icon) => (icon, false),
            None => {
                let (rgba, w, h) = tray_template_rgba();
                let fallback =
                    TrayIconImage::from_rgba(rgba, w, h).map_err(|e| e.to_string())?;
                (fallback, true)
            }
        };
        let cup_icons = [
            assets.tray_cups[0].as_ref().and_then(bitmap_to_tray_icon),
            assets.tray_cups[1].as_ref().and_then(bitmap_to_tray_icon),
            assets.tray_cups[2].as_ref().and_then(bitmap_to_tray_icon),
            assets.tray_cups[3].as_ref().and_then(bitmap_to_tray_icon),
        ];
        let cat_icons: [[Option<TrayIconImage>; 3]; 7] = std::array::from_fn(|i| {
            let set = &assets.cats[i];
            [
                set.tray_sit.as_ref().and_then(bitmap_to_tray_icon),
                set.tray_mid.as_ref().and_then(bitmap_to_tray_icon),
                set.tray_stretch.as_ref().and_then(bitmap_to_tray_icon),
            ]
        });

        let bucket = progress_bucket(initial_progress);
        let (start_icon, is_template) = build_dynamic_icon(
            initial_visual,
            bucket,
            &cup_icons,
            &cat_icons[initial_breed.index()],
            &paused_icon,
            paused_is_template,
        );

        let mut builder = TrayIconBuilder::new()
            .with_tooltip("Still — 喝水与久坐提醒")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false);

        #[cfg(target_os = "macos")]
        {
            builder = if is_template {
                builder.with_icon_templated(start_icon)
            } else {
                builder.with_icon(start_icon)
            };
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = is_template;
            builder = builder.with_icon(start_icon);
        }

        let tray = builder.build().map_err(|e| e.to_string())?;
        apply_tray_title(&tray, initial_title);

        let tx_click = tx.clone();
        let waker_click = waker.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                let phys_x = rect.position.x + rect.size.width as f64 * 0.5;
                let phys_top = rect.position.y;
                let phys_bottom = rect.position.y + rect.size.height as f64;
                let _ = tx_click.send(TrayCommand::TogglePopover {
                    phys_x,
                    phys_top,
                    phys_bottom,
                });
                waker_click.wake();
            }
        }));

        let tx_menu = Mutex::new(tx);
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            let cmd = if event.id == id_open {
                Some(TrayCommand::OpenPopover)
            } else if event.id == id_water {
                Some(TrayCommand::RecordWater)
            } else if event.id == id_stand {
                Some(TrayCommand::RecordStand)
            } else if event.id == id_pause {
                Some(TrayCommand::TogglePause)
            } else if event.id == id_pause_1h {
                Some(TrayCommand::PauseOneHour)
            } else if event.id == id_settings {
                Some(TrayCommand::OpenSettings)
            } else if event.id == id_quit {
                Some(TrayCommand::Quit)
            } else {
                None
            };
            if let Some(cmd) = cmd {
                if let Ok(sender) = tx_menu.lock() {
                    let _ = sender.send(cmd);
                }
                waker.wake();
            }
        })));

        Ok(Self {
            tray,
            pause_item,
            paused_icon,
            paused_is_template,
            cup_icons,
            cat_icons,
            last_title: initial_title.to_string(),
            last_visual: initial_visual,
            last_bucket: bucket,
            last_breed: initial_breed,
        })
    }

    pub fn update_status(
        &mut self,
        title: &str,
        paused: bool,
        visual: TrayVisualKind,
        progress: f32,
        breed: CatBreed,
    ) {
        if self.last_title != title {
            apply_tray_title(&self.tray, title);
            self.last_title = title.to_string();
        }
        let bucket = progress_bucket(progress);
        if self.last_visual != visual || self.last_bucket != bucket || self.last_breed != breed {
            let (icon, is_template) = build_dynamic_icon(
                visual,
                bucket,
                &self.cup_icons,
                &self.cat_icons[breed.index()],
                &self.paused_icon,
                self.paused_is_template,
            );
            #[cfg(target_os = "macos")]
            {
                if is_template {
                    let _ = self.tray.set_icon_templated(Some(icon));
                } else {
                    let _ = self.tray.set_icon(Some(icon));
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = is_template;
                let _ = self.tray.set_icon(Some(icon));
            }
            self.last_visual = visual;
            self.last_bucket = bucket;
            self.last_breed = breed;
        }
        self.pause_item
            .set_text(if paused { "恢复提醒" } else { "暂停提醒" });
    }
}

fn progress_bucket(progress: f32) -> u8 {
    (progress.clamp(0.0, 1.0) * 16.0).round() as u8
}

fn bitmap_to_tray_icon(bmp: &Bitmap) -> Option<TrayIconImage> {
    let (w, h) = bmp.size();
    TrayIconImage::from_rgba(bmp.rgba().to_vec(), w, h).ok()
}

fn build_dynamic_icon(
    visual: TrayVisualKind,
    bucket: u8,
    cup_icons: &[Option<TrayIconImage>; 4],
    cat_icons: &[Option<TrayIconImage>; 3],
    paused_icon: &TrayIconImage,
    paused_is_template: bool,
) -> (TrayIconImage, bool) {
    let progress = bucket as f32 / 16.0;
    match visual {
        TrayVisualKind::Water => {
            // Select Nano Banana 3D crystal glass water level dynamically: 0% -> 35% -> 68% -> 92%
            let idx = if progress < 0.15 {
                0
            } else if progress < 0.50 {
                1
            } else if progress < 0.85 {
                2
            } else {
                3
            };
            if let Some(cup) = &cup_icons[idx] {
                return (cup.clone(), false);
            }
            let (rgba, w, h) = render_tray_water_rgba(progress);
            match TrayIconImage::from_rgba(rgba, w, h) {
                Ok(img) => (img, false),
                Err(_) => (paused_icon.clone(), paused_is_template),
            }
        }
        TrayVisualKind::Stand => {
            // Select cat pose dynamically by stand progress: loafing (<34%) -> standing (34..75%) -> stretching (>=75%)
            let idx = if progress < 0.34 {
                0
            } else if progress < 0.75 {
                1
            } else {
                2
            };
            if let Some(cat) = &cat_icons[idx] {
                return (cat.clone(), false);
            }
            let (rgba, w, h) = render_tray_stand_rgba(progress);
            match TrayIconImage::from_rgba(rgba, w, h) {
                Ok(img) => (img, false),
                Err(_) => (paused_icon.clone(), paused_is_template),
            }
        }
        TrayVisualKind::Paused => (paused_icon.clone(), paused_is_template),
    }
}

fn apply_tray_title(tray: &TrayIcon, title: &str) {
    #[cfg(target_os = "macos")]
    {
        if title.is_empty() {
            tray.set_attributed_title(None);
            tray.set_title(Some(""));
        } else {
            let attr = crate::macos::menu_bar_attributed_title(title);
            tray.set_attributed_title(Some(&attr));
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        if title.is_empty() {
            let _ = tray.set_tooltip(Some("Still — 喝水与久坐提醒"));
        } else {
            let _ = tray.set_tooltip(Some(format!("Still · {title}")));
        }
    }
}
