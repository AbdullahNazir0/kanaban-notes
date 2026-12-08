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
    if let Some((rgba, w, h)) = crate::icon::tray_rgba() {
        return Icon::from_rgba(rgba, w, h).map_err(|e| e.to_string());
    }
    // tiny fallback
    let rgba = vec![0xF5, 0xE6, 0x6E, 0xFF];
    Icon::from_rgba(rgba, 1, 1).map_err(|e| e.to_string())
}
