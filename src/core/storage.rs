use directories::ProjectDirs;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameId {
    Minesweeper,
    Klondike,
    Spider,
    FreeCell,
}

impl GameId {
    pub const ALL: [GameId; 4] = [
        GameId::Minesweeper,
        GameId::Klondike,
        GameId::Spider,
        GameId::FreeCell,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            GameId::Minesweeper => "Minesweeper",
            GameId::Klondike => "Solitaire (Klondike)",
            GameId::Spider => "Spider Solitaire",
            GameId::FreeCell => "FreeCell",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            GameId::Minesweeper => "Minesweeper",
            GameId::Klondike => "Solitaire",
            GameId::Spider => "Spider Solitaire",
            GameId::FreeCell => "FreeCell",
        }
    }

    pub fn save_key(self) -> &'static str {
        match self {
            GameId::Minesweeper => "minesweeper",
            GameId::Klondike => "klondike",
            GameId::Spider => "spider",
            GameId::FreeCell => "freecell",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentPreset {
    WindowsBlue,
    Iris,
    Emerald,
    Coral,
    Amber,
}

impl AccentPreset {
    pub const ALL: [AccentPreset; 5] = [
        AccentPreset::WindowsBlue,
        AccentPreset::Iris,
        AccentPreset::Emerald,
        AccentPreset::Coral,
        AccentPreset::Amber,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableFelt {
    ClassicGreen,
    DeepSlate,
    ClassicTeal,
    DarkVelvet,
}

impl TableFelt {
    pub const ALL: [TableFelt; 4] = [
        TableFelt::ClassicGreen,
        TableFelt::DeepSlate,
        TableFelt::ClassicTeal,
        TableFelt::DarkVelvet,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TableFelt::ClassicGreen => "Classic Green",
            TableFelt::DeepSlate => "Deep Slate",
            TableFelt::ClassicTeal => "Classic Teal",
            TableFelt::DarkVelvet => "Dark Velvet",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardBackStyle {
    ClassicDiamond,
    Win11Bloom,
    CrimsonClassic,
}

impl CardBackStyle {
    pub const ALL: [CardBackStyle; 3] = [
        CardBackStyle::ClassicDiamond,
        CardBackStyle::Win11Bloom,
        CardBackStyle::CrimsonClassic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CardBackStyle::ClassicDiamond => "Classic Blue Diamond",
            CardBackStyle::Win11Bloom => "Windows 11 Bloom",
            CardBackStyle::CrimsonClassic => "Crimson Royal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MinesweeperTheme {
    ModernBlue,
    ClassicGray,
    DarkSlate,
}

impl MinesweeperTheme {
    pub const ALL: [MinesweeperTheme; 3] = [
        MinesweeperTheme::ModernBlue,
        MinesweeperTheme::ClassicGray,
        MinesweeperTheme::DarkSlate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MinesweeperTheme::ModernBlue => "Modern Blue (Win11)",
            MinesweeperTheme::ClassicGray => "Classic Gray",
            MinesweeperTheme::DarkSlate => "Dark Slate",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub theme: ThemeMode,
    pub accent: AccentPreset,
    pub table_felt: TableFelt,
    pub card_back: CardBackStyle,
    pub minesweeper_theme: MinesweeperTheme,
    pub four_color_deck: bool,
    pub sound_enabled: bool,
    pub minesweeper_question_marks: bool,
    pub auto_foundation: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Light,
            accent: AccentPreset::WindowsBlue,
            table_felt: TableFelt::ClassicGreen,
            card_back: CardBackStyle::ClassicDiamond,
            minesweeper_theme: MinesweeperTheme::ModernBlue,
            four_color_deck: false,
            sound_enabled: true,
            minesweeper_question_marks: false,
            auto_foundation: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameStats {
    pub played: u32,
    pub won: u32,
    pub current_streak: u32,
    pub best_streak: u32,
    pub best_time_secs: Option<u32>,
    pub best_score: i32,
    pub total_playtime_secs: u64,
}

impl GameStats {
    pub fn win_rate_percent(&self) -> u32 {
        if self.played == 0 {
            0
        } else {
            ((self.won as f64 / self.played as f64) * 100.0).round() as u32
        }
    }

    pub fn record_win(&mut self, elapsed_secs: u32, score: i32) {
        self.played += 1;
        self.won += 1;
        self.current_streak += 1;
        if self.current_streak > self.best_streak {
            self.best_streak = self.current_streak;
        }
        self.best_time_secs = Some(match self.best_time_secs {
            Some(prev) => prev.min(elapsed_secs),
            None => elapsed_secs,
        });
        if score > self.best_score {
            self.best_score = score;
        }
        self.total_playtime_secs += elapsed_secs as u64;
    }

    pub fn record_loss(&mut self, elapsed_secs: u32) {
        self.played += 1;
        self.current_streak = 0;
        self.total_playtime_secs += elapsed_secs as u64;
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllStats {
    pub games: HashMap<GameId, GameStats>,
    pub last_played: Option<GameId>,
    pub daily_completed: Vec<String>,
}

impl AllStats {
    pub fn get(&self, game: GameId) -> GameStats {
        self.games.get(&game).cloned().unwrap_or_default()
    }

    pub fn entry(&mut self, game: GameId) -> &mut GameStats {
        self.games.entry(game).or_default()
    }

    pub fn total_wins(&self) -> u32 {
        self.games.values().map(|s| s.won).sum()
    }

    pub fn best_current_streak(&self) -> u32 {
        self.games
            .values()
            .map(|s| s.current_streak)
            .max()
            .unwrap_or(0)
    }

    pub fn total_playtime_secs(&self) -> u64 {
        self.games.values().map(|s| s.total_playtime_secs).sum()
    }

    pub fn mark_daily_completed(&mut self, date_key: &str, game: GameId) {
        let token = format!("{}:{}", date_key, game.save_key());
        if !self.daily_completed.contains(&token) {
            self.daily_completed.push(token);
        }
    }

    pub fn is_daily_completed(&self, date_key: &str, game: GameId) -> bool {
        let token = format!("{}:{}", date_key, game.save_key());
        self.daily_completed.contains(&token)
    }
}

#[derive(Debug, Clone)]
pub struct Storage {
    base_dir: PathBuf,
}

impl Storage {
    pub fn new() -> Self {
        let base_dir = ProjectDirs::from("com", "WinGame", "WinGame")
            .map(|dirs| dirs.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".wingame_data"));
        let _ = fs::create_dir_all(base_dir.join("saves"));
        Self { base_dir }
    }

    #[cfg(test)]
    pub fn with_base_dir<P: AsRef<Path>>(dir: P) -> Self {
        let base_dir = dir.as_ref().to_path_buf();
        let _ = fs::create_dir_all(base_dir.join("saves"));
        Self { base_dir }
    }

    pub fn load_settings(&self) -> Settings {
        self.read_json(&self.base_dir.join("settings.json"))
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) {
        let _ = self.write_json(&self.base_dir.join("settings.json"), settings);
    }

    pub fn load_stats(&self) -> AllStats {
        self.read_json(&self.base_dir.join("stats.json"))
            .unwrap_or_default()
    }

    pub fn save_stats(&self, stats: &AllStats) {
        let _ = self.write_json(&self.base_dir.join("stats.json"), stats);
    }

    pub fn save_game<T: Serialize>(&self, game: GameId, data: &T) {
        let path = self
            .base_dir
            .join("saves")
            .join(format!("{}.json", game.save_key()));
        let _ = self.write_json(&path, data);
    }

    pub fn load_game<T: DeserializeOwned>(&self, game: GameId) -> Option<T> {
        let path = self
            .base_dir
            .join("saves")
            .join(format!("{}.json", game.save_key()));
        self.read_json(&path)
    }

    pub fn clear_save(&self, game: GameId) {
        let path = self
            .base_dir
            .join("saves")
            .join(format!("{}.json", game.save_key()));
        let _ = fs::remove_file(path);
    }

    #[cfg(test)]
    pub fn has_save(&self, game: GameId) -> bool {
        self.base_dir
            .join("saves")
            .join(format!("{}.json", game.save_key()))
            .exists()
    }

    fn read_json<T: DeserializeOwned>(&self, path: &Path) -> Option<T> {
        let content = fs::read_to_string(path).ok()?;
        serde_json::from_str(&content).ok()
    }

    fn write_json<T: Serialize>(&self, path: &Path, value: &T) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(value)?;
        fs::write(path, json)
    }
}

impl Default for Storage {
    fn default() -> Self {
        Self::new()
    }
}

pub fn format_duration(secs: u32) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{:02}:{:02}", mins, rem)
}

pub fn format_short_duration(secs: u32) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{}:{:02}", mins, rem)
}

pub fn format_playtime(total_secs: u64) -> String {
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else if mins > 0 {
        format!("{}m {}s", mins, total_secs % 60)
    } else {
        format!("{}s", total_secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_and_stats_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("wingame_test_{}", rand::random::<u64>()));
        let storage = Storage::with_base_dir(&tmp);

        let settings = Settings {
            theme: ThemeMode::Dark,
            accent: AccentPreset::Emerald,
            four_color_deck: true,
            ..Default::default()
        };
        storage.save_settings(&settings);
        assert_eq!(storage.load_settings(), settings);

        let mut stats = AllStats::default();
        stats.entry(GameId::Minesweeper).record_win(42, 0);
        stats.entry(GameId::Klondike).record_win(120, 740);
        stats.last_played = Some(GameId::Klondike);
        stats.mark_daily_completed("2026-12-04", GameId::Klondike);
        storage.save_stats(&stats);

        let loaded = storage.load_stats();
        assert_eq!(loaded.total_wins(), 2);
        assert_eq!(loaded.get(GameId::Minesweeper).best_time_secs, Some(42));
        assert!(loaded.is_daily_completed("2026-12-04", GameId::Klondike));

        storage.save_game(GameId::FreeCell, &vec![1u32, 2, 3]);
        assert!(storage.has_save(GameId::FreeCell));
        assert_eq!(
            storage.load_game::<Vec<u32>>(GameId::FreeCell),
            Some(vec![1, 2, 3])
        );
        storage.clear_save(GameId::FreeCell);
        assert!(!storage.has_save(GameId::FreeCell));

        let _ = fs::remove_dir_all(&tmp);
    }
}
