use chrono_tz::Tz;
use directories::ProjectDirs;
use egui::Color32;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAX_RECENTS: usize = 24;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClockEntry {
    pub city: String,
    pub country: String,
    pub tz_name: String,
    #[serde(default)]
    pub pos: Option<[f32; 2]>,
}

impl ClockEntry {
    pub fn parse_tz(&self) -> Option<Tz> {
        self.tz_name.parse::<Tz>().ok()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    pub active_clocks: Vec<ClockEntry>,
    pub recents: Vec<ClockEntry>,
    pub day_color: [u8; 3],
    pub night_color: [u8; 3],
    pub always_on_top: bool,
    pub use_24h: bool,
    pub hotkey_str: String,
}

fn detect_local_clock() -> ClockEntry {
    if let Ok(tz_name) = iana_time_zone::get_timezone() {
        if tz_name.parse::<Tz>().is_ok() {
            let city = tz_name
                .split('/')
                .last()
                .unwrap_or("Local")
                .replace('_', " ");

            return ClockEntry {
                city,
                country: String::new(),
                tz_name,
                pos: Some([120.0, 120.0]),
            };
        }
    }

    ClockEntry {
        city: "UTC".to_string(),
        country: "Universal".to_string(),
        tz_name: "UTC".to_string(),
        pos: Some([120.0, 120.0]),
    }
}

impl Default for AppState {
    fn default() -> Self {
        let local_clock = detect_local_clock();
        Self {
            active_clocks: vec![local_clock.clone()],
            recents: vec![local_clock],
            day_color: [255, 255, 255],  // iOS Day: white
            night_color: [28, 28, 30],   // iOS Night: dark charcoal
            always_on_top: true,
            use_24h: true,
            hotkey_str: "Ctrl+Shift+Space".to_string(),
        }
    }
}

impl AppState {
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "clocks", "Clocks").map(|dirs| dirs.config_dir().join("state.json"))
    }

    pub fn load() -> Self {
        let mut state: Self = Self::config_path()
            .and_then(|path| fs::read_to_string(&path).ok())
            .and_then(|contents| serde_json::from_str(&contents).ok())
            .unwrap_or_default();

        if state.active_clocks.is_empty() {
            state.active_clocks.push(detect_local_clock());
            state.save();
        }

        state
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    /// Adds a clock to active_clocks (avoiding exact duplicate) and pushes it to the front of recents.
    pub fn add_clock(&mut self, entry: ClockEntry) {
        self.push_recent(&entry);
        if !self
            .active_clocks
            .iter()
            .any(|c| c.city == entry.city && c.tz_name == entry.tz_name)
        {
            self.active_clocks.push(entry);
        }
        self.save();
    }

    /// Removes a clock at index from active_clocks while keeping it in recents.
    /// If all clocks are closed, automatically restores the user's local default clock.
    pub fn remove_clock(&mut self, index: usize) {
        if index < self.active_clocks.len() {
            let removed = self.active_clocks.remove(index);
            self.push_recent(&removed);

            if self.active_clocks.is_empty() {
                self.active_clocks.push(detect_local_clock());
            }

            self.save();
        }
    }

    fn push_recent(&mut self, entry: &ClockEntry) {
        self.recents
            .retain(|r| !(r.city == entry.city && r.tz_name == entry.tz_name));
        self.recents.insert(0, entry.clone());
        if self.recents.len() > MAX_RECENTS {
            self.recents.truncate(MAX_RECENTS);
        }
    }
}

/// Returns true if local hour is daytime (06:00 through 17:59).
pub fn is_daytime(hour: u32) -> bool {
    (6..18).contains(&hour)
}

/// Computes readable foreground ink (dark or light) based on background luminance.
pub fn contrast_fg(rgb: [u8; 3]) -> Color32 {
    let lum = 0.2126 * (rgb[0] as f32) + 0.7152 * (rgb[1] as f32) + 0.0722 * (rgb[2] as f32);
    if lum > 140.0 {
        Color32::from_rgb(20, 20, 24)
    } else {
        Color32::from_rgb(245, 245, 247)
    }
}

/// Secondary muted foreground color for country/offset labels.
pub fn contrast_muted(rgb: [u8; 3]) -> Color32 {
    let lum = 0.2126 * (rgb[0] as f32) + 0.7152 * (rgb[1] as f32) + 0.0722 * (rgb[2] as f32);
    if lum > 140.0 {
        Color32::from_rgb(95, 95, 105)
    } else {
        Color32::from_rgb(185, 185, 195)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_night_boundaries() {
        assert!(!is_daytime(5));
        assert!(is_daytime(6));
        assert!(is_daytime(12));
        assert!(is_daytime(17));
        assert!(!is_daytime(18));
        assert!(!is_daytime(23));
    }

    #[test]
    fn contrast_for_custom_colors() {
        assert_eq!(contrast_fg([255, 255, 255]), Color32::from_rgb(20, 20, 24));
        assert_eq!(contrast_fg([28, 28, 30]), Color32::from_rgb(245, 245, 247));
        assert_eq!(contrast_fg([200, 30, 30]), Color32::from_rgb(245, 245, 247));
        assert_eq!(contrast_fg([20, 50, 160]), Color32::from_rgb(245, 245, 247));
    }

    #[test]
    fn closing_last_clock_restores_local_default() {
        let mut state = AppState::default();
        assert_eq!(state.active_clocks.len(), 1);
        assert!(state.recents.is_empty());

        state.remove_clock(0);
        assert_eq!(state.active_clocks.len(), 1);
        assert_eq!(state.recents.len(), 1);
    }
}