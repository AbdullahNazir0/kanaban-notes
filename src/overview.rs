use iced::mouse;
use iced::widget::canvas::{self, Cache, Frame, Geometry, Path, Program, Stroke, Text};
use iced::{Color, Element, Event, Fill, Point, Rectangle, Renderer, Size, Theme};
use uuid::Uuid;

use crate::model::{AppState, Sticky};
use crate::style::{accent, ink, muted_ink, note_bg, priority_color, zinc_50, zinc_200};

#[derive(Debug, Default)]
pub struct OverviewMap {
    pub cache: Cache,
}

#[derive(Debug, Clone, Copy)]
pub enum OverviewMessage {
    FocusSticky(Uuid),
}

impl OverviewMap {
    pub fn view<'a>(&'a self, state: &'a AppState) -> Element<'a, OverviewMessage> {
        canvas::Canvas::new(OverviewProgram {
            state,
            cache: &self.cache,
        })
        .width(Fill)
        .height(Fill)
        .into()
    }

    pub fn clear_cache(&self) {
        self.cache.clear();
    }
}

pub struct OverviewProgram<'a> {
    state: &'a AppState,
    cache: &'a Cache,
}

struct Layout {
    id: Uuid,
    rect: Rectangle,
}

fn layouts(stickies: &[&Sticky], bounds: Size) -> Vec<Layout> {
    if stickies.is_empty() {
        return Vec::new();
    }

    let min_x = stickies.iter().map(|s| s.x).fold(f32::INFINITY, f32::min);
    let min_y = stickies.iter().map(|s| s.y).fold(f32::INFINITY, f32::min);
    let max_x = stickies
        .iter()
        .map(|s| s.x + s.w)
        .fold(f32::NEG_INFINITY, f32::max);
    let max_y = stickies
        .iter()
        .map(|s| s.y + s.h)
        .fold(f32::NEG_INFINITY, f32::max);

    let span_w = (max_x - min_x).max(1.0);
    let span_h = (max_y - min_y).max(1.0);
    let pad = 40.0;
    let avail_w = (bounds.width - pad * 2.0).max(1.0);
    let avail_h = (bounds.height - pad * 2.0).max(1.0);
    let scale = (avail_w / span_w).min(avail_h / span_h).min(0.55);

    stickies
        .iter()
        .map(|s| {
            let w = (s.w * scale).max(72.0);
            let h = if s.collapsed {
                28.0
            } else {
                (s.h * scale).max(48.0)
            };
            Layout {
                id: s.id,
                rect: Rectangle {
                    x: pad + (s.x - min_x) * scale,
                    y: pad + (s.y - min_y) * scale,
                    width: w,
                    height: h,
                },
            }
        })
        .collect()
}

impl Program<OverviewMessage> for OverviewProgram<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let geometry = self.cache.draw(renderer, bounds.size(), |frame: &mut Frame| {
            paint(frame, self.state, bounds.size());
        });
        vec![geometry]
    }

    fn update(
        &self,
        _state: &mut (),
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<OverviewMessage>> {
        let cursor_pos = cursor.position_in(bounds)?;

        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            let stickies: Vec<&Sticky> = self.state.active_stickies().collect();
            let laid = layouts(&stickies, bounds.size());
            if let Some(hit) = laid.iter().rev().find(|l| l.rect.contains(cursor_pos)) {
                return Some(
                    canvas::Action::publish(OverviewMessage::FocusSticky(hit.id)).and_capture(),
                );
            }
        }

        None
    }

    fn mouse_interaction(
        &self,
        _state: &(),
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        let Some(cursor_pos) = cursor.position_in(bounds) else {
            return mouse::Interaction::default();
        };
        let stickies: Vec<&Sticky> = self.state.active_stickies().collect();
        let laid = layouts(&stickies, bounds.size());
        if laid.iter().any(|l| l.rect.contains(cursor_pos)) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

fn paint(frame: &mut Frame, state: &AppState, size: Size) {
    frame.fill(&Path::rectangle(Point::ORIGIN, size), zinc_50());

    let stickies: Vec<&Sticky> = state.active_stickies().collect();
    let laid = layouts(&stickies, size);

    for link in &state.links {
        let a = laid.iter().find(|l| l.id == link.from);
        let b = laid.iter().find(|l| l.id == link.to);
        if let (Some(a), Some(b)) = (a, b) {
            let start = Point::new(a.rect.x + a.rect.width / 2.0, a.rect.y + a.rect.height / 2.0);
            let end = Point::new(b.rect.x + b.rect.width / 2.0, b.rect.y + b.rect.height / 2.0);
            let path = Path::line(start, end);
            frame.stroke(
                &path,
                Stroke::default()
                    .with_width(1.5)
                    .with_color(Color::from_rgba(0.44, 0.44, 0.48, 0.45)),
            );
        }
    }

    for (sticky, layout) in stickies.iter().zip(laid.iter()) {
        let overdue = sticky.is_overdue();
        let bg = note_bg(sticky.color, overdue);
        let path = Path::rounded_rectangle(
            Point::new(layout.rect.x, layout.rect.y),
            Size::new(layout.rect.width, layout.rect.height),
            8.0.into(),
        );
        frame.fill(&path, bg);
        frame.stroke(
            &path,
            Stroke::default().with_width(1.0).with_color(zinc_200()),
        );

        // accent strip
        let strip = Path::rounded_rectangle(
            Point::new(layout.rect.x, layout.rect.y),
            Size::new(4.0, layout.rect.height),
            8.0.into(),
        );
        frame.fill(&strip, accent(sticky.color));

        let title = sticky.display_title();
        frame.fill_text(Text {
            content: truncate(&title, 18),
            position: Point::new(layout.rect.x + 12.0, layout.rect.y + 10.0),
            color: ink(),
            size: 12.0.into(),
            ..Text::default()
        });

        frame.fill_text(Text {
            content: sticky.priority.label().to_string(),
            position: Point::new(layout.rect.x + 12.0, layout.rect.y + 28.0),
            color: priority_color(sticky.priority),
            size: 11.0.into(),
            ..Text::default()
        });

        let done = sticky.items.iter().filter(|i| i.done).count();
        let total = sticky.items.len();
        frame.fill_text(Text {
            content: format!("{done}/{total}"),
            position: Point::new(layout.rect.x + layout.rect.width - 36.0, layout.rect.y + 10.0),
            color: muted_ink(),
            size: 11.0.into(),
            ..Text::default()
        });
    }

    if stickies.is_empty() {
        frame.fill_text(Text {
            content: "No stickies yet — create one from the tray or control panel".into(),
            position: Point::new(size.width / 2.0 - 160.0, size.height / 2.0),
            color: muted_ink(),
            size: 13.0.into(),
            ..Text::default()
        });
    }
}

fn truncate(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}
