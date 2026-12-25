use std::path::PathBuf;

use cpui::Bitmap;

use crate::state::{CatBreed, CupStyle};

#[derive(Clone, Default)]
pub struct CupAssetSet {
    pub back: Option<Bitmap>,
    pub shell: Option<Bitmap>,
}

#[derive(Clone, Default)]
pub struct CatAssetSet {
    pub sit: Option<Bitmap>,
    pub mid: Option<Bitmap>,
    pub stretch: Option<Bitmap>,
    pub tray_sit: Option<Bitmap>,
    pub tray_mid: Option<Bitmap>,
    pub tray_stretch: Option<Bitmap>,
}

/// Visual assets generated via Nano Banana (loaded once and cached across frames).
#[derive(Clone, Default)]
pub struct AppAssets {
    pub app_icon: Option<Bitmap>,
    pub water_nudge: Option<Bitmap>,
    pub stand_nudge: Option<Bitmap>,
    pub cups: [CupAssetSet; 4],
    pub tray_cups: [Option<Bitmap>; 4],
    pub tray_paused: Option<Bitmap>,
    pub cup_pour: Option<Bitmap>,
    pub cats: [CatAssetSet; 7],
}

impl AppAssets {
    pub fn load() -> Self {
        let cups = [
            CupAssetSet {
                back: load_png("cup_glass_back.png", None),
                shell: load_png("cup_glass_shell.png", None),
            },
            CupAssetSet {
                back: load_png("cup_mug_back.png", None),
                shell: load_png("cup_mug_shell.png", None),
            },
            CupAssetSet {
                back: load_png("cup_bottle_back.png", None),
                shell: load_png("cup_bottle_shell.png", None),
            },
            CupAssetSet {
                back: load_png("cup_teacup_back.png", None),
                shell: load_png("cup_teacup_shell.png", None),
            },
        ];

        let tray_cups = [
            load_png("tray_cup_0.png", None),
            load_png("tray_cup_33.png", None),
            load_png("tray_cup_66.png", None),
            load_png("tray_cup_100.png", None),
        ];

        let load_breed = |slug: Option<&str>| -> CatAssetSet {
            match slug {
                None => CatAssetSet {
                    sit: load_png("cat_sit.png", None),
                    mid: load_png("cat_mid.png", None),
                    stretch: load_png("cat_stretch.png", None),
                    tray_sit: load_png("tray_cat_sit.png", None),
                    tray_mid: load_png("tray_cat_mid.png", None),
                    tray_stretch: load_png("tray_cat_stretch.png", None),
                },
                Some(s) => CatAssetSet {
                    sit: load_png(&format!("cat_{s}_sit.png"), None),
                    mid: load_png(&format!("cat_{s}_mid.png"), None),
                    stretch: load_png(&format!("cat_{s}_stretch.png"), None),
                    tray_sit: load_png(&format!("tray_cat_{s}_sit.png"), None),
                    tray_mid: load_png(&format!("tray_cat_{s}_mid.png"), None),
                    tray_stretch: load_png(&format!("tray_cat_{s}_stretch.png"), None),
                },
            }
        };

        let cats = [
            load_breed(None),
            load_breed(Some("calico")),
            load_breed(Some("tabby")),
            load_breed(Some("shorthair")),
            load_breed(Some("tuxedo")),
            load_breed(Some("siamese")),
            load_breed(Some("ragdoll")),
        ];

        Self {
            app_icon: load_png("app_icon.png", None),
            water_nudge: load_png("water_nudge.png", Some(38.0)),
            stand_nudge: load_png("stand_nudge.png", Some(38.0)),
            cups,
            tray_cups,
            tray_paused: load_png("tray_paused.png", None),
            cup_pour: load_png("cup_pour.png", None),
            cats,
        }
    }

    pub fn cup(&self, style: CupStyle) -> &CupAssetSet {
        &self.cups[style.index()]
    }

    pub fn cat(&self, breed: CatBreed) -> &CatAssetSet {
        &self.cats[breed.index()]
    }
}

fn load_png(filename: &str, corner_radius_px: Option<f32>) -> Option<Bitmap> {
    let bytes = read_asset_bytes(filename)?;
    let bmp = Bitmap::from_png(&bytes).ok()?;
    if let Some(radius) = corner_radius_px {
        Some(apply_rounded_alpha(&bmp, radius))
    } else {
        Some(bmp)
    }
}

fn read_asset_bytes(filename: &str) -> Option<Vec<u8>> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            // macOS .app bundle: Contents/Resources/assets/<filename>
            let mac_bundle = exe_dir
                .parent()
                .map(|contents| contents.join("Resources").join("assets").join(filename));
            if let Some(p) = mac_bundle
                && let Ok(bytes) = std::fs::read(&p)
            {
                return Some(bytes);
            }
            // Windows / Linux packaged folder: <exe_dir>/assets/<filename>
            let sibling_assets = exe_dir.join("assets").join(filename);
            if let Ok(bytes) = std::fs::read(&sibling_assets) {
                return Some(bytes);
            }
            // Linux FHS / AppImage layout: ../share/still/assets/<filename>
            if let Some(share_assets) = exe_dir
                .parent()
                .map(|root| root.join("share").join("still").join("assets").join(filename))
                && let Ok(bytes) = std::fs::read(&share_assets)
            {
                return Some(bytes);
            }
        }
    }

    let dev_paths = [
        PathBuf::from("assets").join(filename),
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(filename),
    ];
    for p in dev_paths {
        if let Ok(bytes) = std::fs::read(&p) {
            return Some(bytes);
        }
    }

    None
}

/// Applies an anti-aliased rounded-rectangle alpha mask to a bitmap so `ui.image`
/// displays crisp macOS-style rounded corners on any light or dark surface.
fn apply_rounded_alpha(src: &Bitmap, radius: f32) -> Bitmap {
    let (w, h) = src.size();
    let mut rgba = src.rgba().to_vec();
    let wf = w as f32;
    let hf = h as f32;
    let r = radius.min(wf * 0.5).min(hf * 0.5);

    let cx_half = wf * 0.5;
    let cy_half = hf * 0.5;
    let bx = cx_half - r;
    let by = cy_half - r;

    for y in 0..h {
        for x in 0..w {
            let px = (x as f32 + 0.5 - cx_half).abs() - bx;
            let py = (y as f32 + 0.5 - cy_half).abs() - by;
            let outside = (px.max(0.0).powi(2) + py.max(0.0).powi(2)).sqrt();
            let inside = px.max(py).min(0.0);
            let sdf = outside + inside - r;

            let cov = (0.5 - sdf / 1.2).clamp(0.0, 1.0);
            let idx = ((y * w + x) * 4 + 3) as usize;
            let orig_a = rgba[idx] as f32;
            rgba[idx] = (orig_a * cov).round() as u8;
        }
    }

    Bitmap::from_rgba(w, h, rgba).unwrap_or_else(|| src.clone())
}
