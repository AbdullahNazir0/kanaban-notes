mod app;
mod icon;
mod model;
mod overview;
mod persist;
mod style;
mod tray_ctrl;

use app::App;

fn main() -> iced::Result {
    iced::daemon(App::new, App::update_with_tray, App::view)
        .title(App::title)
        .theme(App::theme)
        .subscription(App::subscription)
        .run()
}
