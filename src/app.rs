use std::collections::HashMap;
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use iced::event::{self, Event};
use iced::widget::{
    button, checkbox, column, container, mouse_area, row, scrollable, space, text, text_input,
    Space,
};
use iced::window::{self, Direction, Position};
use iced::{
    Alignment, Background, Border, Color, Element, Fill, Point, Size, Subscription, Task, Theme,
};
use tray_icon::menu::MenuEvent;
use uuid::Uuid;

use crate::model::{move_item_between, AppState, Item, Sticky};
use crate::overview::{OverviewMap, OverviewMessage};
use crate::persist;
use crate::style;
use crate::tray_ctrl::{self, AppTray};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowKind {
    Sticky(Uuid),
    Overview,
    Control,
}

struct UiSticky {
    new_item: String,
    date_input: String,
    move_pick_for: Option<Uuid>,
    link_mode: bool,
}

impl UiSticky {
    fn from_sticky(s: &Sticky) -> Self {
        Self {
            new_item: String::new(),
            date_input: s.date.format("%Y-%m-%d").to_string(),
            move_pick_for: None,
            link_mode: false,
        }
    }
}

pub struct App {
    state: AppState,
    windows: HashMap<window::Id, WindowKind>,
    sticky_windows: HashMap<Uuid, window::Id>,
    overview_window: Option<window::Id>,
    control_window: Option<window::Id>,
    ui: HashMap<Uuid, UiSticky>,
    overview: OverviewMap,
    tray: Option<AppTray>,
    dirty: bool,
    last_edit: Instant,
    stickies_hidden: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    WindowOpened(window::Id, WindowKind),
    WindowClosed(window::Id),
    WindowMoved(window::Id, Point),
    WindowResized(window::Id, Size),
    NewSticky,
    OpenOverview,
    ToggleShowHide,
    Quit,
    DragStickyWindow(Uuid),
    ResizeStickyWindow(Uuid),
    // sticky edits
    TitleChanged(Uuid, String),
    BodyChanged(Uuid, String),
    DateInputChanged(Uuid, String),
    DateCommit(Uuid),
    CyclePriority(Uuid),
    CycleColor(Uuid),
    ToggleCollapsed(Uuid),
    /// Close this sticky window only (data stays; reopens next launch)
    CloseStickyWindow(Uuid),
    /// Permanently remove from the map
    ArchiveSticky(Uuid),
    NewItemInput(Uuid, String),
    AddItem(Uuid),
    ToggleItem(Uuid, Uuid, bool),
    ItemTextChanged(Uuid, Uuid, String),
    DeleteItem(Uuid, Uuid),
    BeginMoveItem(Uuid, Uuid),
    ConfirmMoveItem(Uuid, Uuid, Uuid),
    CancelMoveItem(Uuid),
    ToggleLinkMode(Uuid),
    LinkTo(Uuid, Uuid),
    Unlink(Uuid, Uuid),
    JumpLinked(Uuid),
    Overview(OverviewMessage),
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let state = persist::load();
        let tray = match tray_ctrl::create_tray() {
            Ok(t) => Some(t),
            Err(e) => {
                eprintln!("tray unavailable: {e}");
                None
            }
        };

        let mut app = Self {
            state,
            windows: HashMap::new(),
            sticky_windows: HashMap::new(),
            overview_window: None,
            control_window: None,
            ui: HashMap::new(),
            overview: OverviewMap::default(),
            tray,
            dirty: false,
            last_edit: Instant::now(),
            stickies_hidden: false,
        };

        for s in app.state.active_stickies() {
            app.ui.insert(s.id, UiSticky::from_sticky(s));
        }

        // Always open the control panel so "New sticky" is obvious
        let mut tasks: Vec<Task<Message>> = vec![open_control_task()];

        let ids: Vec<Uuid> = app.state.active_stickies().map(|s| s.id).collect();
        if ids.is_empty() {
            let sticky = Sticky::new(0);
            let id = sticky.id;
            app.ui.insert(id, UiSticky::from_sticky(&sticky));
            app.state.stickies.push(sticky);
            app.mark_dirty();
            let _ = persist::save(&app.state);
            tasks.push(open_sticky_task(
                id,
                80.0,
                80.0,
                Sticky::DEFAULT_W,
                Sticky::DEFAULT_H,
                false,
            ));
        } else {
            for id in ids {
                if let Some(s) = app.state.sticky(id) {
                    tasks.push(open_sticky_task(
                        s.id,
                        s.x,
                        s.y,
                        s.w,
                        if s.collapsed {
                            Sticky::COLLAPSED_H
                        } else {
                            s.h
                        },
                        s.collapsed,
                    ));
                }
            }
        }
        (app, Task::batch(tasks))
    }

    pub fn title(&self, id: window::Id) -> String {
        match self.windows.get(&id) {
            Some(WindowKind::Sticky(sid)) => self
                .state
                .sticky(*sid)
                .map(|s| s.display_title())
                .unwrap_or_else(|| "Sticky".into()),
            Some(WindowKind::Overview) => "Kanaban Overview".into(),
            Some(WindowKind::Control) => "Kanaban".into(),
            None => "Kanaban".into(),
        }
    }

    pub fn theme(&self, _id: window::Id) -> Option<Theme> {
        Some(Theme::Light)
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_edit = Instant::now();
        self.overview.clear_cache();
    }

    fn save_if_needed(&mut self) {
        if self.dirty && self.last_edit.elapsed() >= Duration::from_millis(250) {
            if let Err(e) = persist::save(&self.state) {
                eprintln!("save failed: {e}");
            } else {
                self.dirty = false;
            }
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.save_if_needed();
                Task::none()
            }
            Message::WindowOpened(id, kind) => {
                self.windows.insert(id, kind);
                match kind {
                    WindowKind::Sticky(sid) => {
                        self.sticky_windows.insert(sid, id);
                    }
                    WindowKind::Overview => {
                        self.overview_window = Some(id);
                    }
                    WindowKind::Control => {
                        self.control_window = Some(id);
                    }
                }
                Task::none()
            }
            Message::WindowClosed(id) => {
                if let Some(kind) = self.windows.remove(&id) {
                    match kind {
                        WindowKind::Sticky(sid) => {
                            // Closing a sticky window does NOT delete it — map persists.
                            self.sticky_windows.remove(&sid);
                            let _ = persist::save(&self.state);
                        }
                        WindowKind::Overview => {
                            self.overview_window = None;
                        }
                        WindowKind::Control => {
                            // Closing control hides it; app keeps running with stickies/tray.
                            self.control_window = None;
                            let _ = persist::save(&self.state);
                        }
                    }
                }
                Task::none()
            }
            Message::WindowMoved(id, point) => {
                if let Some(WindowKind::Sticky(sid)) = self.windows.get(&id).copied() {
                    if let Some(s) = self.state.sticky_mut(sid) {
                        s.x = point.x;
                        s.y = point.y;
                        self.mark_dirty();
                    }
                }
                Task::none()
            }
            Message::WindowResized(id, size) => {
                if let Some(WindowKind::Sticky(sid)) = self.windows.get(&id).copied() {
                    if let Some(s) = self.state.sticky_mut(sid) {
                        if size.width > 80.0 {
                            s.w = size.width;
                        }
                        if !s.collapsed && size.height > 80.0 {
                            s.h = size.height;
                        }
                        self.mark_dirty();
                    }
                }
                Task::none()
            }
            Message::NewSticky => self.create_sticky(),
            Message::OpenOverview => self.open_overview(),
            Message::ToggleShowHide => self.toggle_show_hide(),
            Message::Quit => {
                // Flush latest window geometry then exit
                self.dirty = false;
                let _ = persist::save(&self.state);
                iced::exit()
            }
            Message::DragStickyWindow(sid) => {
                if let Some(wid) = self.sticky_windows.get(&sid).copied() {
                    window::drag(wid)
                } else {
                    Task::none()
                }
            }
            Message::ResizeStickyWindow(sid) => {
                if let Some(wid) = self.sticky_windows.get(&sid).copied() {
                    window::drag_resize(wid, Direction::SouthEast)
                } else {
                    Task::none()
                }
            }
            Message::TitleChanged(id, title) => {
                if let Some(s) = self.state.sticky_mut(id) {
                    s.title = title;
                    self.mark_dirty();
                }
                Task::none()
            }
            Message::BodyChanged(id, body) => {
                if let Some(s) = self.state.sticky_mut(id) {
                    s.body = body;
                    self.mark_dirty();
                }
                Task::none()
            }
            Message::DateInputChanged(id, value) => {
                if let Some(ui) = self.ui.get_mut(&id) {
                    ui.date_input = value;
                }
                Task::none()
            }
            Message::DateCommit(id) => {
                if let Some(ui) = self.ui.get(&id).map(|u| u.date_input.clone()) {
                    if let Ok(date) = NaiveDate::parse_from_str(&ui, "%Y-%m-%d") {
                        if let Some(s) = self.state.sticky_mut(id) {
                            s.date = date;
                            self.mark_dirty();
                        }
                    }
                }
                Task::none()
            }
            Message::CyclePriority(id) => {
                if let Some(s) = self.state.sticky_mut(id) {
                    s.priority = s.priority.next();
                    self.mark_dirty();
                }
                Task::none()
            }
            Message::CycleColor(id) => {
                if let Some(s) = self.state.sticky_mut(id) {
                    s.color = s.color.next();
                    self.mark_dirty();
                }
                Task::none()
            }
            Message::ToggleCollapsed(id) => {
                let resize = {
                    let Some(s) = self.state.sticky_mut(id) else {
                        return Task::none();
                    };
                    s.collapsed = !s.collapsed;
                    // Keep a sensible expanded height if restore would be tiny
                    if !s.collapsed && s.h < 160.0 {
                        s.h = Sticky::DEFAULT_H;
                    }
                    let w = s.w.max(220.0);
                    let h = if s.collapsed {
                        Sticky::COLLAPSED_H
                    } else {
                        s.h.max(160.0)
                    };
                    (w, h)
                };
                self.mark_dirty();
                if let Some(wid) = self.sticky_windows.get(&id).copied() {
                    Task::batch([
                        window::resize(wid, Size::new(resize.0, resize.1)),
                        // Some WMs need a follow-up; force visible size again next tick via none
                    ])
                } else {
                    Task::none()
                }
            }
            Message::CloseStickyWindow(id) => {
                let _ = persist::save(&self.state);
                if let Some(wid) = self.sticky_windows.remove(&id) {
                    self.windows.remove(&wid);
                    window::close(wid)
                } else {
                    Task::none()
                }
            }
            Message::ArchiveSticky(id) => {
                self.state.archive(id);
                self.ui.remove(&id);
                self.mark_dirty();
                let _ = persist::save(&self.state);
                if let Some(wid) = self.sticky_windows.remove(&id) {
                    self.windows.remove(&wid);
                    window::close(wid)
                } else {
                    Task::none()
                }
            }
            Message::NewItemInput(id, value) => {
                if let Some(ui) = self.ui.get_mut(&id) {
                    ui.new_item = value;
                }
                Task::none()
            }
            Message::AddItem(id) => {
                let text = self
                    .ui
                    .get(&id)
                    .map(|u| u.new_item.trim().to_string())
                    .unwrap_or_default();
                if text.is_empty() {
                    return Task::none();
                }
                if let Some(s) = self.state.sticky_mut(id) {
                    let order = s.next_item_order();
                    s.items.push(Item::new(text, order));
                    self.mark_dirty();
                }
                if let Some(ui) = self.ui.get_mut(&id) {
                    ui.new_item.clear();
                }
                Task::none()
            }
            Message::ToggleItem(sid, item_id, done) => {
                if let Some(s) = self.state.sticky_mut(sid) {
                    if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
                        item.done = done;
                        self.mark_dirty();
                    }
                }
                Task::none()
            }
            Message::ItemTextChanged(sid, item_id, value) => {
                if let Some(s) = self.state.sticky_mut(sid) {
                    if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
                        item.text = value;
                        self.mark_dirty();
                    }
                }
                Task::none()
            }
            Message::DeleteItem(sid, item_id) => {
                if let Some(s) = self.state.sticky_mut(sid) {
                    s.items.retain(|i| i.id != item_id);
                    self.mark_dirty();
                }
                if let Some(ui) = self.ui.get_mut(&sid) {
                    if ui.move_pick_for == Some(item_id) {
                        ui.move_pick_for = None;
                    }
                }
                Task::none()
            }
            Message::BeginMoveItem(sid, item_id) => {
                if let Some(ui) = self.ui.get_mut(&sid) {
                    ui.move_pick_for = Some(item_id);
                    ui.link_mode = false;
                }
                Task::none()
            }
            Message::ConfirmMoveItem(from, item_id, to) => {
                if move_item_between(&mut self.state, item_id, from, to) {
                    self.mark_dirty();
                }
                if let Some(ui) = self.ui.get_mut(&from) {
                    ui.move_pick_for = None;
                }
                Task::none()
            }
            Message::CancelMoveItem(sid) => {
                if let Some(ui) = self.ui.get_mut(&sid) {
                    ui.move_pick_for = None;
                }
                Task::none()
            }
            Message::ToggleLinkMode(sid) => {
                if let Some(ui) = self.ui.get_mut(&sid) {
                    ui.link_mode = !ui.link_mode;
                    ui.move_pick_for = None;
                }
                Task::none()
            }
            Message::LinkTo(from, to) => {
                self.state.add_link(from, to);
                if let Some(ui) = self.ui.get_mut(&from) {
                    ui.link_mode = false;
                }
                self.mark_dirty();
                Task::none()
            }
            Message::Unlink(a, b) => {
                self.state.remove_link_between(a, b);
                self.mark_dirty();
                Task::none()
            }
            Message::JumpLinked(target) => self.focus_or_open(target),
            Message::Overview(OverviewMessage::FocusSticky(id)) => self.focus_or_open(id),
        }
    }

    fn create_sticky(&mut self) -> Task<Message> {
        let idx = self.state.active_stickies().count();
        let mut sticky = Sticky::new(idx);
        // Cascade from the last open sticky position when possible
        if let Some(last) = self
            .state
            .active_stickies()
            .max_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal))
        {
            sticky.x = last.x + 28.0;
            sticky.y = last.y + 28.0;
        }
        let id = sticky.id;
        let (x, y, w, h) = (sticky.x, sticky.y, sticky.w, sticky.h);
        self.ui.insert(id, UiSticky::from_sticky(&sticky));
        self.state.stickies.push(sticky);
        self.stickies_hidden = false;
        self.mark_dirty();
        let _ = persist::save(&self.state);
        open_sticky_task(id, x, y, w, h, false)
    }

    fn open_overview(&mut self) -> Task<Message> {
        if let Some(id) = self.overview_window {
            return window::gain_focus(id);
        }
        self.overview.clear_cache();
        let (_, open) = window::open(window::Settings {
            size: Size::new(720.0, 520.0),
            position: Position::Centered,
            decorations: true,
            resizable: true,
            exit_on_close_request: true,
            icon: crate::icon::window_icon(),
            ..Default::default()
        });
        open.map(|id| Message::WindowOpened(id, WindowKind::Overview))
    }

    fn toggle_show_hide(&mut self) -> Task<Message> {
        if self.stickies_hidden {
            self.stickies_hidden = false;
            let tasks: Vec<Task<Message>> = self
                .state
                .active_stickies()
                .filter(|s| !self.sticky_windows.contains_key(&s.id))
                .map(|s| {
                    open_sticky_task(
                        s.id,
                        s.x,
                        s.y,
                        s.w,
                        if s.collapsed {
                            Sticky::COLLAPSED_H
                        } else {
                            s.h
                        },
                        s.collapsed,
                    )
                })
                .collect();
            Task::batch(tasks)
        } else {
            self.stickies_hidden = true;
            let ids: Vec<window::Id> = self.sticky_windows.values().copied().collect();
            // Clear maps first so WindowClosed doesn't archive
            for wid in &ids {
                self.windows.remove(wid);
            }
            self.sticky_windows.clear();
            Task::batch(ids.into_iter().map(window::close))
        }
    }

    fn focus_or_open(&mut self, id: Uuid) -> Task<Message> {
        if let Some(wid) = self.sticky_windows.get(&id).copied() {
            return window::gain_focus(wid);
        }
        let Some(s) = self.state.sticky(id) else {
            return Task::none();
        };
        if s.archived {
            return Task::none();
        }
        self.stickies_hidden = false;
        open_sticky_task(
            s.id,
            s.x,
            s.y,
            s.w,
            if s.collapsed {
                Sticky::COLLAPSED_H
            } else {
                s.h
            },
            s.collapsed,
        )
    }

    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        match self.windows.get(&id) {
            Some(WindowKind::Sticky(sid)) => self.view_sticky(*sid),
            Some(WindowKind::Overview) => self.view_overview(),
            Some(WindowKind::Control) => self.view_control(),
            None => space().into(),
        }
    }

    fn view_control(&self) -> Element<'_, Message> {
        let count = self.state.active_stickies().count();
        let body = column![
            text("Kanaban").size(22),
            text(format!("{count} stickies on your map")).size(13).style(|_| text::Style {
                color: Some(style::muted_ink()),
            }),
            Space::new().height(16),
            button(text("+  New sticky").size(14))
                .padding([10, 14])
                .width(Fill)
                .on_press(Message::NewSticky)
                .style(style::primary_button),
            button(text("Overview map").size(13))
                .padding([8, 14])
                .width(Fill)
                .on_press(Message::OpenOverview)
                .style(style::outline_button),
            button(text("Show / Hide all").size(13))
                .padding([8, 14])
                .width(Fill)
                .on_press(Message::ToggleShowHide)
                .style(style::outline_button),
            button(text("Quit").size(13))
                .padding([8, 14])
                .width(Fill)
                .on_press(Message::Quit)
                .style(style::ghost_button),
            Space::new().height(8),
            text("Everything saves automatically.\nRestart reopens your full map.").size(11).style(|_| text::Style {
                color: Some(style::muted_ink()),
            }),
            text("Drag a note by the  ::  grip.").size(11).style(|_| text::Style {
                color: Some(style::muted_ink()),
            }),
        ]
        .spacing(8)
        .padding(20);

        container(body)
            .style(style::overview_bg)
            .width(Fill)
            .height(Fill)
            .into()
    }

    fn view_overview(&self) -> Element<'_, Message> {
        let header = container(
            row![
                column![
                    text("Overview").size(18),
                    text("Your desktop map").size(12).style(|_| text::Style {
                        color: Some(style::muted_ink()),
                    }),
                ]
                .spacing(2),
                space().width(Fill),
                button(text("New sticky").size(12))
                    .padding([7, 12])
                    .on_press(Message::NewSticky)
                    .style(style::primary_button),
            ]
            .align_y(Alignment::Center)
            .padding(16),
        )
        .style(|_t| container::Style {
            background: Some(Background::Color(style::zinc_50())),
            ..container::Style::default()
        })
        .width(Fill);

        let map = self.overview.view(&self.state).map(Message::Overview);

        container(column![header, map].spacing(0))
            .style(style::overview_bg)
            .width(Fill)
            .height(Fill)
            .into()
    }

    fn view_sticky(&self, id: Uuid) -> Element<'_, Message> {
        let Some(sticky) = self.state.sticky(id) else {
            return text("Missing sticky").into();
        };
        let ui = self.ui.get(&id);
        let overdue = sticky.is_overdue();
        let color = sticky.color;

        let weekday = sticky.date.format("%a").to_string();
        let date_value = ui
            .map(|u| u.date_input.as_str())
            .unwrap_or("")
            .to_string();

        // Grip (drag) is isolated — buttons must NOT sit inside mouse_area
        let grip = mouse_area(
            container(
                row![
                    container(Space::new().width(3).height(14))
                        .style(style::accent_bar(color)),
                    Space::new().width(6),
                    text("::").size(12).style(|_| text::Style {
                        color: Some(style::zinc_400()),
                    }),
                ]
                .align_y(Alignment::Center),
            )
            .padding([8, 8])
            .style(|_t| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                ..container::Style::default()
            }),
        )
        .on_press(Message::DragStickyWindow(id));

        let top_bar = container(
            row![
                grip,
                button(text(sticky.priority.label()).size(11))
                    .padding([4, 8])
                    .on_press(Message::CyclePriority(id))
                    .style(style::badge(
                        style::priority_color(sticky.priority),
                        style::priority_soft(sticky.priority),
                    )),
                button(text("Color").size(11))
                    .padding([4, 8])
                    .on_press(Message::CycleColor(id))
                    .style(style::badge(
                        style::accent(color),
                        style::accent_soft(color),
                    )),
                space().width(Fill),
                button(text("+").size(14))
                    .padding([2, 8])
                    .on_press(Message::NewSticky)
                    .style(style::ghost_button),
                button(text(if sticky.collapsed { "□" } else { "–" }).size(14))
                    .padding([2, 8])
                    .on_press(Message::ToggleCollapsed(id))
                    .style(style::ghost_button),
                button(text("Link").size(11))
                    .padding([4, 6])
                    .on_press(Message::ToggleLinkMode(id))
                    .style(style::ghost_button),
                button(text("Hide").size(11))
                    .padding([4, 6])
                    .on_press(Message::CloseStickyWindow(id))
                    .style(style::ghost_button),
                button(text("Del").size(11))
                    .padding([4, 6])
                    .on_press(Message::ArchiveSticky(id))
                    .style(style::ghost_button),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding([4, 8])
        .width(Fill)
        .style(style::sticky_header(color, overdue));

        if sticky.collapsed {
            return container(top_bar)
                .style(style::sticky_shell(color, overdue))
                .width(Fill)
                .into();
        }

        let meta = row![
            text(weekday).size(12).style(|_| text::Style {
                color: Some(style::muted_ink()),
            }),
            text_input("YYYY-MM-DD", &date_value)
                .size(12)
                .padding([5, 8])
                .width(118)
                .style(style::field)
                .on_input(move |v| Message::DateInputChanged(id, v))
                .on_submit(Message::DateCommit(id)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let title = text_input("Untitled note", &sticky.title)
            .size(16)
            .padding([4, 0])
            .style(style::title_field)
            .on_input(move |v| Message::TitleChanged(id, v));

        let linked = self.state.linked_ids(id);
        let link_mode = ui.map(|u| u.link_mode).unwrap_or(false);
        let move_pick = ui.and_then(|u| u.move_pick_for);

        let mut links_row = row![].spacing(4);
        if !linked.is_empty() {
            links_row = links_row.push(text("Linked").size(11).style(style::section_label));
            for lid in &linked {
                let label = self
                    .state
                    .sticky(*lid)
                    .map(|s| s.display_title())
                    .unwrap_or_else(|| "…".into());
                let short = truncate_chars(&label, 14);
                links_row = links_row.push(
                    button(text(short).size(11))
                        .padding([4, 8])
                        .on_press(Message::JumpLinked(*lid))
                        .style(style::outline_button),
                );
                links_row = links_row.push(
                    button(text("×").size(11))
                        .padding([4, 6])
                        .on_press(Message::Unlink(id, *lid))
                        .style(style::ghost_button),
                );
            }
        }

        let mut link_picker = column![].spacing(4);
        if link_mode {
            link_picker = link_picker.push(text("Link to").size(11).style(style::section_label));
            for other in self.state.active_stickies().filter(|s| s.id != id) {
                if linked.contains(&other.id) {
                    continue;
                }
                let label = other.display_title();
                link_picker = link_picker.push(
                    button(text(truncate_chars(&label, 28)).size(12))
                        .padding([6, 10])
                        .width(Fill)
                        .on_press(Message::LinkTo(id, other.id))
                        .style(style::outline_button),
                );
            }
        }

        let mut items_col = column![].spacing(2);
        let mut ordered: Vec<_> = sticky.items.iter().collect();
        ordered.sort_by_key(|i| i.order);
        for item in ordered {
            let item_id = item.id;
            let item_row = container(
                row![
                    checkbox(item.done)
                        .style(style::check)
                        .on_toggle(move |d| Message::ToggleItem(id, item_id, d)),
                    text_input("Task", &item.text)
                        .size(13)
                        .padding([4, 4])
                        .style(style::item_field)
                        .on_input(move |v| Message::ItemTextChanged(id, item_id, v)),
                    button(text("Move").size(10))
                        .padding([4, 6])
                        .on_press(Message::BeginMoveItem(id, item_id))
                        .style(style::ghost_button),
                    button(text("Del").size(10))
                        .padding([4, 6])
                        .on_press(Message::DeleteItem(id, item_id))
                        .style(style::ghost_button),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([4, 6])
            .style(|_t| container::Style {
                background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.55))),
                border: Border {
                    color: Color::from_rgba(0.094, 0.094, 0.106, 0.08),
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            });

            items_col = items_col.push(item_row);

            if move_pick == Some(item_id) {
                let mut picker =
                    column![text("Move to").size(11).style(style::section_label)].spacing(4);
                for other in self.state.active_stickies().filter(|s| s.id != id) {
                    let label = other.display_title();
                    picker = picker.push(
                        button(text(truncate_chars(&label, 28)).size(12))
                            .padding([6, 10])
                            .width(Fill)
                            .on_press(Message::ConfirmMoveItem(id, item_id, other.id))
                            .style(style::outline_button),
                    );
                }
                picker = picker.push(
                    button(text("Cancel").size(11))
                        .padding([6, 10])
                        .on_press(Message::CancelMoveItem(id))
                        .style(style::ghost_button),
                );
                items_col = items_col.push(container(picker).padding(iced::Padding {
                    top: 4.0,
                    right: 0.0,
                    bottom: 4.0,
                    left: 8.0,
                }));
            }
        }

        let new_item = ui.map(|u| u.new_item.as_str()).unwrap_or("");
        let add_row = row![
            text_input("Add a task…", new_item)
                .size(13)
                .padding([7, 10])
                .style(style::field)
                .on_input(move |v| Message::NewItemInput(id, v))
                .on_submit(Message::AddItem(id)),
            button(text("Add").size(12))
                .padding([7, 12])
                .on_press(Message::AddItem(id))
                .style(style::primary_button),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let notes = text_input("Write a note…", &sticky.body)
            .size(13)
            .padding([8, 10])
            .style(style::field)
            .on_input(move |v| Message::BodyChanged(id, v));

        let body = column![
            meta,
            title,
            links_row,
            link_picker,
            text("Tasks").size(11).style(style::section_label),
            items_col,
            add_row,
            Space::new().height(4),
            text("Notes").size(11).style(style::section_label),
            notes,
        ]
        .spacing(8)
        .padding(12);

        let resize_grip = mouse_area(
            container(text("◢").size(12).style(|_| text::Style {
                color: Some(style::zinc_400()),
            }))
            .padding([4, 8]),
        )
        .on_press(Message::ResizeStickyWindow(id));

        // Header shrinks; only the scroll area fills leftover height
        container(
            column![
                top_bar,
                scrollable(body).height(Fill),
                row![space().width(Fill), resize_grip]
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 6.0,
                        bottom: 4.0,
                        left: 0.0,
                    })
                    .align_y(Alignment::End)
            ]
                .spacing(0)
                .width(Fill)
                .height(Fill),
        )
        .style(style::sticky_shell(color, overdue))
        .width(Fill)
        .height(Fill)
        .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_millis(200)).map(|_| Message::Tick),
            window::close_events().map(Message::WindowClosed),
            event::listen_with(|event, _status, id| match event {
                Event::Window(window::Event::Moved(point)) => {
                    Some(Message::WindowMoved(id, point))
                }
                Event::Window(window::Event::Resized(size)) => {
                    Some(Message::WindowResized(id, size))
                }
                _ => None,
            }),
        ])
    }
}

// Fix tray polling to actually dispatch actions via a side channel
impl App {
    pub fn update_with_tray(&mut self, message: Message) -> Task<Message> {
        // Intercept Tick to convert tray menu clicks into real messages
        if matches!(message, Message::Tick) {
            if let Some(action) = self.take_tray_action() {
                let save_task = {
                    self.save_if_needed();
                    Task::none()
                };
                let action_task = self.update(action);
                return Task::batch([save_task, action_task]);
            }
        }
        self.update(message)
    }

    fn take_tray_action(&mut self) -> Option<Message> {
        let tray = self.tray.as_ref()?;
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            let id = event.id.as_ref();
            if id == tray.ids.new_sticky {
                return Some(Message::NewSticky);
            }
            if id == tray.ids.overview {
                return Some(Message::OpenOverview);
            }
            if id == tray.ids.show_hide {
                return Some(Message::ToggleShowHide);
            }
            if id == tray.ids.quit {
                return Some(Message::Quit);
            }
        }
        None
    }
}

fn open_sticky_task(
    sticky_id: Uuid,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    _collapsed: bool,
) -> Task<Message> {
    let (_, open) = window::open(window::Settings {
        size: Size::new(w, h.max(Sticky::COLLAPSED_H)),
        position: Position::Specific(Point::new(x, y)),
        decorations: false,
        resizable: true,
        exit_on_close_request: true,
        level: window::Level::Normal,
        icon: crate::icon::window_icon(),
        ..Default::default()
    });
    open.map(move |id| Message::WindowOpened(id, WindowKind::Sticky(sticky_id)))
}

fn open_control_task() -> Task<Message> {
    let (_, open) = window::open(window::Settings {
        size: Size::new(280.0, 280.0),
        position: Position::Centered,
        decorations: true,
        resizable: false,
        exit_on_close_request: true,
        icon: crate::icon::window_icon(),
        ..Default::default()
    });
    open.map(|id| Message::WindowOpened(id, WindowKind::Control))
}

fn truncate_chars(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}
