use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub struct TrayIds {
    pub new_sticky: String,
    pub overview: String,
    pub show_hide: String,
    pub quit: String,
}

pub struct AppTray {
    pub _icon: TrayIcon,
    pub ids: TrayIds,
    _items: Vec<MenuItem>,
}

pub fn create_tray() -> Result<AppTray, String> {
    std::panic::catch_unwind(create_tray_inner).map_err(|_| {
        "tray backend panicked while loading (missing appindicator/ksni runtime?)".to_string()
    })?
}

fn create_tray_inner() -> Result<AppTray, String> {
    let menu = Menu::new();
    let new_sticky = MenuItem::new("New sticky", true, None);
    let overview = MenuItem::new("Overview map", true, None);
    let show_hide = MenuItem::new("Show / Hide all", true, None);
    let quit = MenuItem::new("Quit", true, None);

    menu.append(&new_sticky).map_err(|e| e.to_string())?;
    menu.append(&overview).map_err(|e| e.to_string())?;
    menu.append(&show_hide).map_err(|e| e.to_string())?;
    menu.append(&PredefinedMenuItem::separator())
        .map_err(|e| e.to_string())?;
    menu.append(&quit).map_err(|e| e.to_string())?;

    let ids = TrayIds {
        new_sticky: new_sticky.id().as_ref().to_string(),
        overview: overview.id().as_ref().to_string(),
        show_hide: show_hide.id().as_ref().to_string(),
        quit: quit.id().as_ref().to_string(),
    };

    let icon = make_icon()?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Kanaban Notes")
        .with_icon(icon)
        .build()
        .map_err(|e| e.to_string())?;

    Ok(AppTray {
        _icon: tray,
        ids,
        _items: vec![new_sticky, overview, show_hide, quit],
    })
}

fn make_icon() -> Result<Icon, String> {
    const SIZE: u32 = 32;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let i = ((y * SIZE + x) * 4) as usize;
            let border = x == 0 || y == 0 || x == SIZE - 1 || y == SIZE - 1;
            let fold = x + y > (SIZE + SIZE / 3) && x > SIZE / 2 && y < SIZE / 3;
            if border {
                rgba[i] = 0x6B;
                rgba[i + 1] = 0x5A;
                rgba[i + 2] = 0x20;
                rgba[i + 3] = 0xFF;
            } else if fold {
                rgba[i] = 0xE8;
                rgba[i + 1] = 0xD8;
                rgba[i + 2] = 0x70;
                rgba[i + 3] = 0xFF;
            } else {
                rgba[i] = 0xF5;
                rgba[i + 1] = 0xE6;
                rgba[i + 2] = 0x6E;
                rgba[i + 3] = 0xFF;
            }
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).map_err(|e| e.to_string())
}
