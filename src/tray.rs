use tray_icon;

use tray_icon::{Icon, TrayIcon, TrayIconBuilder, menu::Menu};

fn load_icon() -> Icon {
    let img = image::load_from_memory(include_bytes!("../icon/clipboard-redactor_32.png"))
        .expect("valid png")
        .into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).expect("valid icon data")
}

pub fn create_tray_icon() -> TrayIcon {
    TrayIconBuilder::new()
        .with_menu(Box::new(Menu::new()))
        .with_tooltip("Clipboard Redactor")
        .with_icon(load_icon())
        .with_icon_as_template(true) // macOS only; ignored elsewhere
        .build()
        .unwrap()
}