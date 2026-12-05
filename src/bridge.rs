use crate::core::audio::{AudioEngine, SoundEffect};
use crate::core::card::{daily_seed, random_seed, today_key};
use crate::core::storage::{
    AccentPreset, AllStats, CardBackStyle, GameId, MinesweeperTheme, Settings, Storage, TableFelt,
    ThemeMode,
};
use crate::games::freecell::{FreeCellDifficulty, FreeCellGame, FreeCellPile};
use crate::games::klondike::{DrawMode, KlondikeGame, KlondikePile};
use crate::games::minesweeper::{Difficulty, MinesweeperGame, MinesweeperStatus, RevealOutcome};
use crate::games::spider::{SpiderDifficulty, SpiderGame, SpiderMoveOutcome};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoticePayload {
    pub text: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiderViewPayload<'a> {
    #[serde(flatten)]
    pub game: &'a SpiderGame,
    pub remaining_deals: usize,
    pub can_undo: bool,
    pub movable_starts: [usize; 10],
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KlondikeViewPayload<'a> {
    #[serde(flatten)]
    pub game: &'a KlondikeGame,
    pub can_undo: bool,
    pub can_auto_complete: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeCellViewPayload<'a> {
    #[serde(flatten)]
    pub game: &'a FreeCellGame,
    pub can_undo: bool,
    pub max_supermove: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MinesweeperViewPayload<'a> {
    #[serde(flatten)]
    pub game: &'a MinesweeperGame,
    pub remaining_mines: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullStatePayload<'a> {
    pub route: &'a str,
    pub today: String,
    pub settings: &'a Settings,
    pub stats: &'a AllStats,
    pub continue_game: Option<GameId>,
    pub notice: Option<&'a NoticePayload>,
    pub minesweeper: MinesweeperViewPayload<'a>,
    pub klondike: KlondikeViewPayload<'a>,
    pub spider: SpiderViewPayload<'a>,
    pub freecell: FreeCellViewPayload<'a>,
    pub celebrate_game: Option<GameId>,
    pub auto_complete_klondike: bool,
    pub auto_drain_freecell: bool,
    pub compact_mode: bool,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ClientAction {
    Init,
    DragWindow,
    Navigate {
        route: String,
    },
    ContinueLastGame,
    StartDaily {
        game: GameId,
    },
    DismissNotice,
    TickSecond,
    ToggleCompactMode,

    // Settings
    SetTheme {
        theme: ThemeMode,
    },
    ToggleTheme,
    SetAccent {
        accent: AccentPreset,
    },
    SetTableFelt {
        felt: TableFelt,
    },
    SetCardBack {
        back: CardBackStyle,
    },
    SetMinesweeperTheme {
        theme: MinesweeperTheme,
    },
    SetFourColorDeck {
        value: bool,
    },
    SetSound {
        value: bool,
    },
    ToggleSound,
    SetQuestionMarks {
        value: bool,
    },
    SetAutoFoundation {
        value: bool,
    },
    ResetStats,

    // Minesweeper
    MineNew {
        difficulty: Difficulty,
    },
    MineDaily,
    MineToggleFlagMode,
    MineReveal {
        x: usize,
        y: usize,
    },
    MineFlag {
        x: usize,
        y: usize,
    },

    // Klondike
    KlondikeNew {
        mode: DrawMode,
    },
    KlondikeDaily,
    KlondikeDraw,
    KlondikeMove {
        from: KlondikePile,
        #[serde(rename = "cardIndex")]
        card_index: usize,
        to: KlondikePile,
    },
    KlondikeAutoMove {
        from: KlondikePile,
        #[serde(rename = "cardIndex")]
        card_index: usize,
    },
    KlondikeUndo,
    KlondikeHint,
    KlondikeAutoCompleteStart,
    KlondikeAutoCompleteStep,

    // Spider
    SpiderNew {
        difficulty: SpiderDifficulty,
    },
    SpiderDaily,
    SpiderDeal,
    SpiderMove {
        #[serde(rename = "fromCol")]
        from_col: usize,
        #[serde(rename = "cardIndex")]
        card_index: usize,
        #[serde(rename = "toCol")]
        to_col: usize,
    },
    SpiderAutoMove {
        #[serde(rename = "fromCol")]
        from_col: usize,
        #[serde(rename = "cardIndex")]
        card_index: usize,
    },
    SpiderUndo,
    SpiderHint,

    // FreeCell (explicit lowercase "freecell*" serde names matching ui/app.js!)
    #[serde(rename = "freecellRandom")]
    FreeCellRandom {
        #[serde(default)]
        difficulty: Option<FreeCellDifficulty>,
    },
    #[serde(rename = "freecellNewDeal")]
    FreeCellNewDeal {
        deal: u32,
        #[serde(default)]
        difficulty: Option<FreeCellDifficulty>,
    },
    #[serde(rename = "freecellDaily")]
    FreeCellDaily,
    #[serde(rename = "freecellMove")]
    FreeCellMove {
        from: FreeCellPile,
        #[serde(rename = "cardIndex")]
        card_index: usize,
        to: FreeCellPile,
    },
    #[serde(rename = "freecellAutoMove")]
    FreeCellAutoMove {
        from: FreeCellPile,
        #[serde(rename = "cardIndex")]
        card_index: usize,
    },
    #[serde(rename = "freecellUndo")]
    FreeCellUndo,
    #[serde(rename = "freecellHint")]
    FreeCellHint,
    #[serde(rename = "freecellAutoDrainStep")]
    FreeCellAutoDrainStep,
}

pub struct AppController {
    storage: Storage,
    audio: AudioEngine,
    pub settings: Settings,
    pub stats: AllStats,
    pub route: String,
    pub notice: Option<NoticePayload>,

    pub minesweeper: MinesweeperGame,
    pub klondike: KlondikeGame,
    pub spider: SpiderGame,
    pub freecell: FreeCellGame,

    pub celebrate_game: Option<GameId>,
    pub auto_complete_klondike: bool,
    pub auto_drain_freecell: bool,
    pub compact_mode: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowMode {
    Full,
    CompactGame,
    ClassicMinesweeper(u32, u32),
}

impl AppController {
    pub fn new() -> Self {
        let storage = Storage::new();
        let settings = storage.load_settings();
        let stats = storage.load_stats();

        let minesweeper = storage
            .load_game::<MinesweeperGame>(GameId::Minesweeper)
            .unwrap_or_else(|| MinesweeperGame::new(Difficulty::Easy, random_seed(), false));
        let klondike = storage
            .load_game::<KlondikeGame>(GameId::Klondike)
            .unwrap_or_else(|| KlondikeGame::new(DrawMode::DrawThree, random_seed(), false));
        let spider = storage
            .load_game::<SpiderGame>(GameId::Spider)
            .unwrap_or_else(|| SpiderGame::new(SpiderDifficulty::TwoSuits, random_seed(), false));
        let freecell = storage
            .load_game::<FreeCellGame>(GameId::FreeCell)
            .unwrap_or_else(|| {
                FreeCellGame::new_with_difficulty(1, FreeCellDifficulty::Easy, false)
            });

        Self {
            storage,
            audio: AudioEngine::new(),
            settings,
            stats,
            route: "hub".to_string(),
            notice: None,
            minesweeper,
            klondike,
            spider,
            freecell,
            celebrate_game: None,
            auto_complete_klondike: false,
            auto_drain_freecell: false,
            compact_mode: false,
        }
    }

    pub fn window_title(&self) -> &'static str {
        if matches!(self.window_mode(), WindowMode::ClassicMinesweeper(_, _)) {
            return "Minesweeper";
        }
        if matches!(self.window_mode(), WindowMode::CompactGame) {
            return match self.route.as_str() {
                "minesweeper" => "Minesweeper",
                "klondike" => "Solitaire",
                "spider" => "Spider Solitaire",
                "freecell" => "FreeCell",
                _ => "WinGame",
            };
        }
        match self.route.as_str() {
            "minesweeper" => "WinGame — Minesweeper",
            "klondike" => "WinGame — Solitaire (Klondike)",
            "spider" => "WinGame — Spider Solitaire",
            "freecell" => "WinGame — FreeCell",
            "stats" => "WinGame — Statistics",
            "settings" => "WinGame — Settings",
            _ => "WinGame",
        }
    }

    pub fn window_mode(&self) -> WindowMode {
        if let Some((w, h)) = self.compact_classic_window_size() {
            return WindowMode::ClassicMinesweeper(w.round() as u32, h.round() as u32);
        }
        if self.compact_mode
            && matches!(
                self.route.as_str(),
                "minesweeper" | "klondike" | "spider" | "freecell"
            )
        {
            return WindowMode::CompactGame;
        }
        WindowMode::Full
    }

    /// Returns the compact Classic Windows XP Minesweeper window size `(width, height)`
    /// in logical pixels when Minesweeper is active in `ClassicGray` theme.
    pub fn compact_classic_window_size(&self) -> Option<(f64, f64)> {
        if self.route != "minesweeper"
            || self.settings.minesweeper_theme != MinesweeperTheme::ClassicGray
        {
            return None;
        }
        let w = self.minesweeper.width as f64;
        let h = self.minesweeper.height as f64;
        let cell = if self.minesweeper.width <= 12 && self.minesweeper.height <= 12 {
            26.0
        } else if self.minesweeper.width <= 20 && self.minesweeper.height <= 18 {
            24.0
        } else {
            22.0
        };
        let win_w = (w * cell + 28.0).max(236.0);
        let win_h = (h * cell + 140.0).max(310.0);
        Some((win_w, win_h))
    }

    pub fn serialize_state(&self) -> String {
        let mut movable_starts = [0usize; 10];
        for (i, slot) in movable_starts.iter_mut().enumerate() {
            *slot = self.spider.movable_run_start(i);
        }

        let payload = FullStatePayload {
            route: &self.route,
            today: today_key(),
            settings: &self.settings,
            stats: &self.stats,
            continue_game: self.continue_candidate(),
            notice: self.notice.as_ref(),
            minesweeper: MinesweeperViewPayload {
                game: &self.minesweeper,
                remaining_mines: self.minesweeper.remaining_mines(),
            },
            klondike: KlondikeViewPayload {
                game: &self.klondike,
                can_undo: self.klondike.can_undo(),
                can_auto_complete: self.klondike.can_auto_complete(),
            },
            spider: SpiderViewPayload {
                game: &self.spider,
                remaining_deals: self.spider.remaining_deals(),
                can_undo: self.spider.can_undo(),
                movable_starts,
            },
            freecell: FreeCellViewPayload {
                game: &self.freecell,
                can_undo: self.freecell.can_undo(),
                max_supermove: self.freecell.max_supermove(false),
            },
            celebrate_game: self.celebrate_game,
            auto_complete_klondike: self.auto_complete_klondike,
            auto_drain_freecell: self.auto_drain_freecell,
            compact_mode: self.compact_mode,
        };

        serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn tick_second_fast(&mut self) -> Option<String> {
        let elapsed = match self.route.as_str() {
            "minesweeper" => {
                let prev = self.minesweeper.elapsed_secs;
                self.minesweeper.tick_second();
                (self.minesweeper.elapsed_secs != prev).then_some(self.minesweeper.elapsed_secs)
            }
            "klondike" => {
                let prev = self.klondike.elapsed_secs;
                self.klondike.tick_second();
                (self.klondike.elapsed_secs != prev).then_some(self.klondike.elapsed_secs)
            }
            "spider" => {
                let prev = self.spider.elapsed_secs;
                self.spider.tick_second();
                (self.spider.elapsed_secs != prev).then_some(self.spider.elapsed_secs)
            }
            "freecell" => {
                let prev = self.freecell.elapsed_secs;
                self.freecell.tick_second();
                (self.freecell.elapsed_secs != prev).then_some(self.freecell.elapsed_secs)
            }
            _ => None,
        }?;
        Some(format!(
            "{{\"route\":\"{}\",\"elapsedSecs\":{}}}",
            self.route, elapsed
        ))
    }

    pub fn handle_action(&mut self, action: ClientAction) {
        self.celebrate_game = None;

        match action {
            ClientAction::Init | ClientAction::DragWindow => {}
            ClientAction::Navigate { route } => {
                self.save_current_route();
                self.route = route;
                self.notice = None;
                self.auto_complete_klondike = false;
                self.auto_drain_freecell = false;
                if let Some(g) = route_to_game(&self.route) {
                    self.stats.last_played = Some(g);
                    self.storage.save_stats(&self.stats);
                }
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            ClientAction::ContinueLastGame => {
                let target = self
                    .continue_candidate()
                    .or(self.stats.last_played)
                    .unwrap_or(GameId::Klondike);
                self.handle_action(ClientAction::Navigate {
                    route: game_to_route(target).to_string(),
                });
            }
            ClientAction::StartDaily { game } => {
                self.save_current_route();
                self.auto_complete_klondike = false;
                self.auto_drain_freecell = false;
                match game {
                    GameId::Minesweeper => {
                        self.minesweeper =
                            MinesweeperGame::new(Difficulty::Medium, daily_seed(1), true);
                        self.route = "minesweeper".into();
                    }
                    GameId::Klondike => {
                        self.klondike = KlondikeGame::new(DrawMode::DrawThree, daily_seed(2), true);
                        self.route = "klondike".into();
                    }
                    GameId::Spider => {
                        self.spider =
                            SpiderGame::new(SpiderDifficulty::TwoSuits, daily_seed(3), true);
                        self.route = "spider".into();
                    }
                    GameId::FreeCell => {
                        let deal = ((daily_seed(4) % 32_000) as u32).max(1);
                        self.freecell = FreeCellGame::new(deal, true);
                        self.route = "freecell".into();
                    }
                }
                self.stats.last_played = Some(game);
                self.storage.save_stats(&self.stats);
                self.notice = Some(NoticePayload {
                    text: format!(
                        "Today's Daily Challenge ({}) started — good luck!",
                        game.display_name()
                    ),
                    is_error: false,
                });
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            ClientAction::DismissNotice => {
                self.notice = None;
            }
            ClientAction::ToggleCompactMode => {
                self.compact_mode = !self.compact_mode;
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            ClientAction::TickSecond => match self.route.as_str() {
                "minesweeper" => self.minesweeper.tick_second(),
                "klondike" => self.klondike.tick_second(),
                "spider" => self.spider.tick_second(),
                "freecell" => self.freecell.tick_second(),
                _ => {}
            },

            // Settings
            ClientAction::SetTheme { theme } => {
                self.settings.theme = theme;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::ToggleTheme => {
                self.settings.theme = match self.settings.theme {
                    ThemeMode::Light => ThemeMode::Dark,
                    ThemeMode::Dark => ThemeMode::Light,
                };
                self.storage.save_settings(&self.settings);
            }
            ClientAction::SetAccent { accent } => {
                self.settings.accent = accent;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::SetTableFelt { felt } => {
                self.settings.table_felt = felt;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::SetCardBack { back } => {
                self.settings.card_back = back;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::SetMinesweeperTheme { theme } => {
                if self.settings.minesweeper_theme == MinesweeperTheme::ClassicGray
                    && theme != MinesweeperTheme::ClassicGray
                {
                    // Switching from Classic XP back to Modern UI restores default full WinGame UI
                    self.compact_mode = false;
                }
                self.settings.minesweeper_theme = theme;
                self.storage.save_settings(&self.settings);
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            ClientAction::SetFourColorDeck { value } => {
                self.settings.four_color_deck = value;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::SetSound { value } => {
                self.settings.sound_enabled = value;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::ToggleSound => {
                self.settings.sound_enabled = !self.settings.sound_enabled;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::SetQuestionMarks { value } => {
                self.settings.minesweeper_question_marks = value;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::SetAutoFoundation { value } => {
                self.settings.auto_foundation = value;
                self.storage.save_settings(&self.settings);
            }
            ClientAction::ResetStats => {
                self.stats = AllStats::default();
                self.storage.save_stats(&self.stats);
                self.notice = Some(NoticePayload {
                    text: "All game statistics have been reset.".into(),
                    is_error: false,
                });
            }

            // Minesweeper
            ClientAction::MineNew { difficulty } => {
                self.minesweeper = MinesweeperGame::new(difficulty, random_seed(), false);
                self.notice = None;
                self.storage.clear_save(GameId::Minesweeper);
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            ClientAction::MineDaily => {
                self.handle_action(ClientAction::StartDaily {
                    game: GameId::Minesweeper,
                });
            }
            ClientAction::MineToggleFlagMode => {
                self.minesweeper.flag_mode = !self.minesweeper.flag_mode;
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            ClientAction::MineReveal { x, y } => match self.minesweeper.reveal(x, y) {
                RevealOutcome::Nothing => {}
                RevealOutcome::Revealed(_) => {
                    self.audio
                        .play(SoundEffect::TileReveal, self.settings.sound_enabled);
                    self.storage
                        .save_game(GameId::Minesweeper, &self.minesweeper);
                }
                RevealOutcome::HitMine => {
                    self.audio
                        .play(SoundEffect::MineExplode, self.settings.sound_enabled);
                    self.stats
                        .entry(GameId::Minesweeper)
                        .record_loss(self.minesweeper.elapsed_secs);
                    self.storage.save_stats(&self.stats);
                    self.storage.clear_save(GameId::Minesweeper);
                }
                RevealOutcome::Won => {
                    self.audio
                        .play(SoundEffect::Victory, self.settings.sound_enabled);
                    self.stats
                        .entry(GameId::Minesweeper)
                        .record_win(self.minesweeper.elapsed_secs, 0);
                    if self.minesweeper.is_daily {
                        self.stats
                            .mark_daily_completed(&today_key(), GameId::Minesweeper);
                    }
                    self.storage.save_stats(&self.stats);
                    self.storage.clear_save(GameId::Minesweeper);
                }
            },
            ClientAction::MineFlag { x, y } => {
                if self
                    .minesweeper
                    .toggle_flag(x, y, self.settings.minesweeper_question_marks)
                {
                    self.audio
                        .play(SoundEffect::FlagToggle, self.settings.sound_enabled);
                    if self.minesweeper.status == MinesweeperStatus::Playing {
                        self.storage
                            .save_game(GameId::Minesweeper, &self.minesweeper);
                    }
                }
            }

            // Klondike
            ClientAction::KlondikeNew { mode } => {
                if self.klondike.moves > 0 && !self.klondike.won {
                    self.stats
                        .entry(GameId::Klondike)
                        .record_loss(self.klondike.elapsed_secs);
                    self.storage.save_stats(&self.stats);
                }
                self.klondike = KlondikeGame::new(mode, random_seed(), false);
                self.auto_complete_klondike = false;
                self.notice = None;
                self.storage.clear_save(GameId::Klondike);
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            ClientAction::KlondikeDaily => {
                self.handle_action(ClientAction::StartDaily {
                    game: GameId::Klondike,
                });
            }
            ClientAction::KlondikeDraw => {
                if self.klondike.draw_from_stock() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::Klondike, &self.klondike);
                }
            }
            ClientAction::KlondikeMove {
                from,
                card_index,
                to,
            } => {
                if self.klondike.move_cards(from, card_index, to) {
                    self.after_klondike_move();
                }
            }
            ClientAction::KlondikeAutoMove { from, card_index } => {
                if self.klondike.auto_move(from, card_index) {
                    self.after_klondike_move();
                }
            }
            ClientAction::KlondikeUndo => {
                self.auto_complete_klondike = false;
                if self.klondike.undo() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::Klondike, &self.klondike);
                }
            }
            ClientAction::KlondikeHint => {
                if self.klondike.compute_hint().is_none() {
                    self.notice = Some(NoticePayload {
                        text: "No more obvious moves available — try Undo or a New Deal.".into(),
                        is_error: false,
                    });
                } else {
                    self.audio
                        .play(SoundEffect::UiClick, self.settings.sound_enabled);
                }
            }
            ClientAction::KlondikeAutoCompleteStart => {
                if self.klondike.can_auto_complete() {
                    self.auto_complete_klondike = true;
                }
            }
            ClientAction::KlondikeAutoCompleteStep => {
                if self.auto_complete_klondike && self.klondike.auto_complete_step() {
                    self.audio
                        .play(SoundEffect::CardPlace, self.settings.sound_enabled);
                    if self.klondike.won {
                        self.auto_complete_klondike = false;
                        self.on_card_won(
                            GameId::Klondike,
                            self.klondike.elapsed_secs,
                            self.klondike.score,
                            self.klondike.is_daily,
                        );
                    }
                } else {
                    self.auto_complete_klondike = false;
                }
            }

            // Spider
            ClientAction::SpiderNew { difficulty } => {
                if self.spider.moves > 0 && !self.spider.won {
                    self.stats
                        .entry(GameId::Spider)
                        .record_loss(self.spider.elapsed_secs);
                    self.storage.save_stats(&self.stats);
                }
                self.spider = SpiderGame::new(difficulty, random_seed(), false);
                self.notice = None;
                self.storage.clear_save(GameId::Spider);
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            ClientAction::SpiderDaily => {
                self.handle_action(ClientAction::StartDaily {
                    game: GameId::Spider,
                });
            }
            ClientAction::SpiderDeal => match self.spider.deal_row() {
                Ok(completed_set) => {
                    self.notice = None;
                    self.audio.play(
                        if completed_set {
                            SoundEffect::CardSweep
                        } else {
                            SoundEffect::CardFlip
                        },
                        self.settings.sound_enabled,
                    );
                    if self.spider.won {
                        self.on_card_won(
                            GameId::Spider,
                            self.spider.elapsed_secs,
                            self.spider.score,
                            self.spider.is_daily,
                        );
                    } else {
                        self.storage.save_game(GameId::Spider, &self.spider);
                    }
                }
                Err(reason) => {
                    self.notice = Some(NoticePayload {
                        text: reason.to_string(),
                        is_error: true,
                    });
                }
            },
            ClientAction::SpiderMove {
                from_col,
                card_index,
                to_col,
            } => {
                let res = self.spider.move_run(from_col, card_index, to_col);
                self.after_spider_move(res);
            }
            ClientAction::SpiderAutoMove {
                from_col,
                card_index,
            } => {
                let res = self.spider.auto_move(from_col, card_index);
                self.after_spider_move(res);
            }
            ClientAction::SpiderUndo => {
                if self.spider.undo() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::Spider, &self.spider);
                }
            }
            ClientAction::SpiderHint => {
                if self.spider.compute_hint().is_none() {
                    let msg = if self.spider.remaining_deals() > 0 {
                        "No tableau moves found — click the stock pile to deal a new row."
                    } else {
                        "No moves remaining — try Undo or start a New Game."
                    };
                    self.notice = Some(NoticePayload {
                        text: msg.into(),
                        is_error: false,
                    });
                } else {
                    self.audio
                        .play(SoundEffect::UiClick, self.settings.sound_enabled);
                }
            }

            // FreeCell
            ClientAction::FreeCellRandom { difficulty } => {
                let target_diff = difficulty.unwrap_or(self.freecell.difficulty);
                let mut deal = ((random_seed() % 32_000) as u32).max(1);
                if deal == 11_982 {
                    deal = 11_983;
                }
                self.handle_action(ClientAction::FreeCellNewDeal {
                    deal,
                    difficulty: Some(target_diff),
                });
            }
            ClientAction::FreeCellNewDeal { deal, difficulty } => {
                if self.freecell.moves > 0 && !self.freecell.won {
                    self.stats
                        .entry(GameId::FreeCell)
                        .record_loss(self.freecell.elapsed_secs);
                    self.storage.save_stats(&self.stats);
                }
                let clean = deal.clamp(1, 1_000_000);
                let target_diff = difficulty.unwrap_or(FreeCellDifficulty::Medium);
                self.freecell = FreeCellGame::new_with_difficulty(clean, target_diff, false);
                self.auto_drain_freecell = false;
                self.notice = None;
                self.storage.clear_save(GameId::FreeCell);
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            ClientAction::FreeCellDaily => {
                self.handle_action(ClientAction::StartDaily {
                    game: GameId::FreeCell,
                });
            }
            ClientAction::FreeCellMove {
                from,
                card_index,
                to,
            } => {
                if self.freecell.move_cards(from, card_index, to) {
                    self.after_freecell_move();
                }
            }
            ClientAction::FreeCellAutoMove { from, card_index } => {
                if self.freecell.auto_move(from, card_index) {
                    self.after_freecell_move();
                }
            }
            ClientAction::FreeCellUndo => {
                self.auto_drain_freecell = false;
                if self.freecell.undo() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::FreeCell, &self.freecell);
                }
            }
            ClientAction::FreeCellHint => {
                if self.freecell.compute_hint().is_none() {
                    self.notice = Some(NoticePayload {
                        text: "No helpful moves found — try Undo or a New Deal.".into(),
                        is_error: false,
                    });
                } else {
                    self.audio
                        .play(SoundEffect::UiClick, self.settings.sound_enabled);
                }
            }
            ClientAction::FreeCellAutoDrainStep => {
                if self.auto_drain_freecell && self.freecell.safe_auto_foundation_step() {
                    self.audio
                        .play(SoundEffect::CardPlace, self.settings.sound_enabled);
                    if self.freecell.won {
                        self.auto_drain_freecell = false;
                        self.on_card_won(
                            GameId::FreeCell,
                            self.freecell.elapsed_secs,
                            self.freecell.score,
                            self.freecell.is_daily,
                        );
                    } else {
                        self.storage.save_game(GameId::FreeCell, &self.freecell);
                    }
                } else {
                    self.auto_drain_freecell = false;
                }
            }
        }
    }

    fn after_klondike_move(&mut self) {
        self.notice = None;
        if self.klondike.won {
            self.on_card_won(
                GameId::Klondike,
                self.klondike.elapsed_secs,
                self.klondike.score,
                self.klondike.is_daily,
            );
        } else {
            self.audio
                .play(SoundEffect::CardPlace, self.settings.sound_enabled);
            self.storage.save_game(GameId::Klondike, &self.klondike);
        }
    }

    fn after_spider_move(&mut self, outcome: SpiderMoveOutcome) {
        if let SpiderMoveOutcome::Moved { completed_set, won } = outcome {
            self.notice = None;
            if won {
                self.on_card_won(
                    GameId::Spider,
                    self.spider.elapsed_secs,
                    self.spider.score,
                    self.spider.is_daily,
                );
            } else {
                self.audio.play(
                    if completed_set {
                        SoundEffect::CardSweep
                    } else {
                        SoundEffect::CardPlace
                    },
                    self.settings.sound_enabled,
                );
                self.storage.save_game(GameId::Spider, &self.spider);
            }
        }
    }

    fn after_freecell_move(&mut self) {
        self.notice = None;
        if self.freecell.won {
            self.on_card_won(
                GameId::FreeCell,
                self.freecell.elapsed_secs,
                self.freecell.score,
                self.freecell.is_daily,
            );
        } else {
            self.audio
                .play(SoundEffect::CardPlace, self.settings.sound_enabled);
            if self.settings.auto_foundation {
                self.auto_drain_freecell = true;
            }
            self.storage.save_game(GameId::FreeCell, &self.freecell);
        }
    }

    fn on_card_won(&mut self, game: GameId, elapsed: u32, score: i32, is_daily: bool) {
        self.audio
            .play(SoundEffect::Victory, self.settings.sound_enabled);
        self.celebrate_game = Some(game);
        self.stats.entry(game).record_win(elapsed, score);
        if is_daily {
            self.stats.mark_daily_completed(&today_key(), game);
        }
        self.storage.save_stats(&self.stats);
        self.storage.clear_save(game);
    }

    fn continue_candidate(&self) -> Option<GameId> {
        if let Some(last) = self.stats.last_played {
            if self.is_in_progress(last) {
                return Some(last);
            }
        }
        GameId::ALL.into_iter().find(|&g| self.is_in_progress(g))
    }

    fn is_in_progress(&self, game: GameId) -> bool {
        match game {
            GameId::Minesweeper => self.minesweeper.status == MinesweeperStatus::Playing,
            GameId::Klondike => self.klondike.moves > 0 && !self.klondike.won,
            GameId::Spider => self.spider.moves > 0 && !self.spider.won,
            GameId::FreeCell => self.freecell.moves > 0 && !self.freecell.won,
        }
    }

    fn save_current_route(&self) {
        match self.route.as_str() {
            "minesweeper" if self.minesweeper.status == MinesweeperStatus::Playing => {
                self.storage
                    .save_game(GameId::Minesweeper, &self.minesweeper);
            }
            "klondike" if self.klondike.moves > 0 && !self.klondike.won => {
                self.storage.save_game(GameId::Klondike, &self.klondike);
            }
            "spider" if self.spider.moves > 0 && !self.spider.won => {
                self.storage.save_game(GameId::Spider, &self.spider);
            }
            "freecell" if self.freecell.moves > 0 && !self.freecell.won => {
                self.storage.save_game(GameId::FreeCell, &self.freecell);
            }
            _ => {}
        }
    }

    pub fn save_all(&self) {
        if self.minesweeper.status == MinesweeperStatus::Playing {
            self.storage
                .save_game(GameId::Minesweeper, &self.minesweeper);
        }
        if self.klondike.moves > 0 && !self.klondike.won {
            self.storage.save_game(GameId::Klondike, &self.klondike);
        }
        if self.spider.moves > 0 && !self.spider.won {
            self.storage.save_game(GameId::Spider, &self.spider);
        }
        if self.freecell.moves > 0 && !self.freecell.won {
            self.storage.save_game(GameId::FreeCell, &self.freecell);
        }
        self.storage.save_stats(&self.stats);
        self.storage.save_settings(&self.settings);
    }
}

fn route_to_game(route: &str) -> Option<GameId> {
    match route {
        "minesweeper" => Some(GameId::Minesweeper),
        "klondike" => Some(GameId::Klondike),
        "spider" => Some(GameId::Spider),
        "freecell" => Some(GameId::FreeCell),
        _ => None,
    }
}

fn game_to_route(game: GameId) -> &'static str {
    match game {
        GameId::Minesweeper => "minesweeper",
        GameId::Klondike => "klondike",
        GameId::Spider => "spider",
        GameId::FreeCell => "freecell",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_frontend_freecell_and_core_ipc_actions_deserialize() {
        let samples = [
            r#"{"type":"init"}"#,
            r#"{"type":"dragWindow"}"#,
            r#"{"type":"navigate","route":"freecell"}"#,
            r#"{"type":"freecellRandom"}"#,
            r#"{"type":"freecellRandom","difficulty":"Easy"}"#,
            r#"{"type":"freecellRandom","difficulty":"Medium"}"#,
            r#"{"type":"freecellRandom","difficulty":"Hard"}"#,
            r#"{"type":"freecellNewDeal","deal":617}"#,
            r#"{"type":"freecellDaily"}"#,
            r#"{"type":"freecellMove","from":{"Tableau":0},"cardIndex":5,"to":{"FreeCell":0}}"#,
            r#"{"type":"freecellAutoMove","from":{"Tableau":2},"cardIndex":6}"#,
            r#"{"type":"freecellUndo"}"#,
            r#"{"type":"freecellHint"}"#,
            r#"{"type":"freecellAutoDrainStep"}"#,
            r#"{"type":"klondikeNew","mode":"DrawThree"}"#,
            r#"{"type":"spiderNew","difficulty":"TwoSuits"}"#,
            r#"{"type":"mineNew","difficulty":"Easy"}"#,
        ];
        for raw in samples {
            let parsed: Result<ClientAction, _> = serde_json::from_str(raw);
            assert!(parsed.is_ok(), "Failed to deserialize IPC action: {raw}");
        }
    }

    #[test]
    fn classic_minesweeper_compact_window_sizing() {
        let mut ctrl = AppController::new();
        ctrl.route = "minesweeper".to_string();
        ctrl.settings.minesweeper_theme = MinesweeperTheme::ModernBlue;
        assert_eq!(ctrl.compact_classic_window_size(), None);

        ctrl.settings.minesweeper_theme = MinesweeperTheme::ClassicGray;
        ctrl.minesweeper = MinesweeperGame::new(Difficulty::Easy, 1, false);
        assert_eq!(ctrl.compact_classic_window_size(), Some((262.0, 374.0)));
        assert_eq!(ctrl.window_title(), "Minesweeper");

        ctrl.minesweeper = MinesweeperGame::new(Difficulty::Expert, 1, false);
        assert_eq!(ctrl.compact_classic_window_size(), Some((688.0, 492.0)));

        ctrl.route = "hub".to_string();
        assert_eq!(ctrl.compact_classic_window_size(), None);
        assert_eq!(ctrl.window_mode(), WindowMode::Full);

        ctrl.route = "klondike".to_string();
        ctrl.compact_mode = true;
        assert_eq!(ctrl.window_mode(), WindowMode::CompactGame);
        assert_eq!(ctrl.window_title(), "Solitaire");
    }
}
