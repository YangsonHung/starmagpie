use crate::library::Sort;
use chrono::{DateTime, Utc};
use cpui::{Appearance, TextScale};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Size {
    Small,
    #[default]
    Standard,
    Large,
}

impl Size {
    pub fn scale(self) -> f32 {
        match self {
            Self::Small => 0.93,
            Self::Standard => 1.,
            Self::Large => 1.12,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accent {
    #[default]
    Blue,
    Purple,
    Green,
    Orange,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Global {
    // Keep using the original language and appearance keys.
    #[serde(skip)]
    pub language: &'static str,
    #[serde(skip)]
    pub appearance: Appearance,
    pub accent: Accent,
    pub size: Size,
    pub compact: bool,
    pub start_local: bool,
    pub direct: bool,
}

impl Global {
    pub fn text_scale(self) -> TextScale {
        TextScale::Fixed(self.size.scale())
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncMode {
    #[default]
    Off,
    Startup,
    Minutes(u16),
}

impl SyncMode {
    pub fn delay(self, last: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Option<Duration> {
        let Self::Minutes(minutes) = self else {
            return None;
        };
        let interval = Duration::from_secs(u64::from(minutes.max(1)) * 60);
        let elapsed = last
            .map(|time| (now - time).to_std().unwrap_or_default())
            .unwrap_or(interval);
        Some(interval.saturating_sub(elapsed))
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub cards: bool,
    pub sort: Sort,
    pub ascending: bool,
    pub sidebar_width: f32,
    pub sidebar_visible: bool,
    pub avatar: bool,
    pub description: bool,
    pub topics: bool,
    pub stars: bool,
    pub updated: bool,
    pub load_readme: bool,
    pub remote_images: bool,
    pub reading_size: Size,
    pub expand_notes: bool,
    pub sync: SyncMode,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            cards: false,
            sort: Sort::Stars,
            ascending: false,
            sidebar_width: 240.,
            sidebar_visible: true,
            avatar: true,
            description: true,
            topics: true,
            stars: true,
            updated: true,
            load_readme: true,
            remote_images: true,
            reading_size: Size::Standard,
            expand_notes: false,
            sync: SyncMode::Off,
        }
    }
}
