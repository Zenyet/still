#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use cpui::{Appearance, Options};
use still::macos::set_accessory_activation_policy;
use still::theme::{dark_theme, light_theme};
use still::ui::StillApp;

fn main() -> Result<(), cpui::Error> {
    set_accessory_activation_policy();

    let app = StillApp::new();
    let options = Options::new("Still")
        .appearance(Appearance::System)
        .themes(light_theme(), dark_theme());

    cpui::run_in_background(options, app)
}
