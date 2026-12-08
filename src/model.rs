use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    #[default]
    Low,
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Med",
            Priority::High => "High",
            Priority::Urgent => "Urgent",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Priority::Low => Priority::Medium,
            Priority::Medium => Priority::High,
            Priority::High => Priority::Urgent,
            Priority::Urgent => Priority::Low,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NoteColor {
    #[default]
    Butter,
    Mint,
    Sky,
    Blush,
    Lavender,
    Sand,
}

impl NoteColor {
    pub const ALL: [NoteColor; 6] = [
        NoteColor::Butter,
        NoteColor::Mint,
        NoteColor::Sky,
        NoteColor::Blush,
        NoteColor::Lavender,
        NoteColor::Sand,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|c| *c == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn accent_rgb(self) -> [f32; 3] {
        match self {
            NoteColor::Butter => [0.961, 0.620, 0.043],   // amber-500
            NoteColor::Mint => [0.063, 0.725, 0.506],     // emerald-500
            NoteColor::Sky => [0.055, 0.647, 0.914],      // sky-500
            NoteColor::Blush => [0.957, 0.247, 0.369],    // rose-500
            NoteColor::Lavender => [0.545, 0.361, 0.965], // violet-500
            NoteColor::Sand => [0.471, 0.451, 0.420],     // stone-500
        }
    }

    /// Soft full-card fill (colored background, still readable)
    pub fn fill_rgb(self) -> [f32; 3] {
        let [r, g, b] = self.accent_rgb();
        [
            (r * 0.22 + 0.78).min(1.0),
            (g * 0.22 + 0.78).min(1.0),
            (b * 0.22 + 0.78).min(1.0),
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: Uuid,
    pub text: String,
    pub done: bool,
    pub order: u32,
}

impl Item {
    pub fn new(text: impl Into<String>, order: u32) -> Self {
        Self {
            id: Uuid::new_v4(),
            text: text.into(),
            done: false,
            order,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub id: Uuid,
    pub from: Uuid,
    pub to: Uuid,
}

impl Link {
    pub fn new(from: Uuid, to: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            from,
            to,
        }
    }

    pub fn connects(&self, a: Uuid, b: Uuid) -> bool {
        (self.from == a && self.to == b) || (self.from == b && self.to == a)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sticky {
    pub id: Uuid,
    pub title: String,
    pub color: NoteColor,
    pub priority: Priority,
    pub date: NaiveDate,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub collapsed: bool,
    pub archived: bool,
    pub items: Vec<Item>,
    pub body: String,
}

impl Sticky {
    pub const DEFAULT_W: f32 = 300.0;
    pub const DEFAULT_H: f32 = 360.0;
    pub const COLLAPSED_H: f32 = 48.0;

    pub fn new(cascade_index: usize) -> Self {
        let offset = (cascade_index as f32) * 28.0;
        Self {
            id: Uuid::new_v4(),
            title: String::new(),
            color: NoteColor::ALL[cascade_index % NoteColor::ALL.len()],
            priority: Priority::Medium,
            date: chrono::Local::now().date_naive(),
            x: 80.0 + offset,
            y: 80.0 + offset,
            w: Self::DEFAULT_W,
            h: Self::DEFAULT_H,
            collapsed: false,
            archived: false,
            items: Vec::new(),
            body: String::new(),
        }
    }

    pub fn display_title(&self) -> String {
        if self.title.trim().is_empty() {
            let weekday = self.date.format("%a");
            format!("{weekday} · {}", self.date.format("%Y-%m-%d"))
        } else {
            self.title.clone()
        }
    }

    pub fn is_overdue(&self) -> bool {
        let today = chrono::Local::now().date_naive();
        self.date < today && self.items.iter().any(|i| !i.done)
    }

    pub fn next_item_order(&self) -> u32 {
        self.items.iter().map(|i| i.order).max().map(|o| o + 1).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    pub stickies: Vec<Sticky>,
    pub links: Vec<Link>,
}

impl AppState {
    pub fn sticky(&self, id: Uuid) -> Option<&Sticky> {
        self.stickies.iter().find(|s| s.id == id)
    }

    pub fn sticky_mut(&mut self, id: Uuid) -> Option<&mut Sticky> {
        self.stickies.iter_mut().find(|s| s.id == id)
    }

    pub fn active_stickies(&self) -> impl Iterator<Item = &Sticky> {
        self.stickies.iter().filter(|s| !s.archived)
    }

    pub fn archive(&mut self, id: Uuid) {
        if let Some(s) = self.sticky_mut(id) {
            s.archived = true;
        }
        self.links.retain(|l| l.from != id && l.to != id);
    }

    pub fn add_link(&mut self, from: Uuid, to: Uuid) {
        if from == to {
            return;
        }
        if self.links.iter().any(|l| l.connects(from, to)) {
            return;
        }
        self.links.push(Link::new(from, to));
    }

    pub fn remove_link_between(&mut self, a: Uuid, b: Uuid) {
        self.links.retain(|l| !l.connects(a, b));
    }

    pub fn linked_ids(&self, id: Uuid) -> Vec<Uuid> {
        self.links
            .iter()
            .filter_map(|l| {
                if l.from == id {
                    Some(l.to)
                } else if l.to == id {
                    Some(l.from)
                } else {
                    None
                }
            })
            .collect()
    }

}

/// Move a checklist item between stickies. Returns true if moved.
pub fn move_item_between(state: &mut AppState, item_id: Uuid, from: Uuid, to: Uuid) -> bool {
    if from == to {
        return false;
    }
    let Some(src) = state.sticky_mut(from) else {
        return false;
    };
    let Some(idx) = src.items.iter().position(|i| i.id == item_id) else {
        return false;
    };
    let mut item = src.items.remove(idx);
    let Some(dst) = state.sticky_mut(to) else {
        if let Some(src) = state.sticky_mut(from) {
            src.items.insert(idx, item);
        }
        return false;
    };
    item.order = dst.next_item_order();
    dst.items.push(item);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_item_between_stickies() {
        let mut state = AppState::default();
        let mut a = Sticky::new(0);
        let b = Sticky::new(1);
        let item = Item::new("task", 0);
        let item_id = item.id;
        a.items.push(item);
        let a_id = a.id;
        let b_id = b.id;
        state.stickies.push(a);
        state.stickies.push(b);

        assert!(move_item_between(&mut state, item_id, a_id, b_id));
        assert!(state.sticky(a_id).unwrap().items.is_empty());
        assert_eq!(state.sticky(b_id).unwrap().items[0].id, item_id);
    }

    #[test]
    fn link_dedupes_and_lists() {
        let mut state = AppState::default();
        let a = Sticky::new(0);
        let b = Sticky::new(1);
        let a_id = a.id;
        let b_id = b.id;
        state.stickies.push(a);
        state.stickies.push(b);
        state.add_link(a_id, b_id);
        state.add_link(b_id, a_id);
        assert_eq!(state.links.len(), 1);
        assert_eq!(state.linked_ids(a_id), vec![b_id]);
    }

    #[test]
    fn overdue_requires_open_items() {
        let mut s = Sticky::new(0);
        s.date = chrono::NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
        assert!(!s.is_overdue());
        s.items.push(Item::new("x", 0));
        assert!(s.is_overdue());
        s.items[0].done = true;
        assert!(!s.is_overdue());
    }
}
