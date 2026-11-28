use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub struct TrayMenuIds {
    pub open_config: MenuId,
    pub quit: MenuId,
    pub toggle: CheckMenuItem, // kept whole: we read is_checked() on click
}

fn load_icon() -> Icon {
    let img = image::load_from_memory(include_bytes!("../icon/clipboard-redactor_32.png"))
        .expect("valid png")
        .into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).expect("valid icon data")
}

pub fn create_tray_icon() -> (TrayIcon, TrayMenuIds) {
    let toggle = CheckMenuItem::new("Redaction enabled", true, true, None);
    let open_item = MenuItem::new("Open config folder", true, None);
    let quit_item = MenuItem::new("Quit", true, None);

    let ids = TrayMenuIds {
        open_config: open_item.id().clone(),
        quit: quit_item.id().clone(),
        toggle: toggle.clone(),
    };

    let menu = Menu::new();
    menu.append_items(&[
        &toggle,
        &PredefinedMenuItem::separator(),
        &open_item,
        &quit_item,
    ])
    .unwrap();

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Clipboard Redactor")
        .with_icon(load_icon())
        .with_icon_as_template(true) // macOS only, ignored elsewhere
        .build()
        .unwrap();

    (tray, ids)
}