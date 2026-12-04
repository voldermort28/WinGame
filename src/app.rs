use crate::core::audio::{AudioEngine, SoundEffect};
use crate::core::card::{daily_seed, random_seed, today_key};
use crate::core::storage::{GameId, Settings, Storage, ThemeMode};
use crate::games::freecell::FreeCellGame;
use crate::games::klondike::{DrawMode, KlondikeGame};
use crate::games::minesweeper::{Difficulty, MinesweeperGame, MinesweeperStatus, RevealOutcome};
use crate::games::spider::{SpiderDifficulty, SpiderGame, SpiderMoveOutcome};
use crate::messages::{InfoNotice, Message, Route};
use crate::theme::fluent::FluentPalette;
use crate::ui::games::card_canvas::VictoryCascade;
use crate::ui::games::freecell_view::{view_freecell, FreeCellViewState};
use crate::ui::games::klondike_view::view_klondike;
use crate::ui::games::minesweeper_view::{view_minesweeper, MinesweeperViewState};
use crate::ui::games::spider_view::view_spider;
use crate::ui::hub::{view_hub, HubRenderContext};
use crate::ui::settings_view::view_settings;
use crate::ui::shell::view_shell;
use crate::ui::stats_view::view_stats;
use iced::keyboard::key::Named;
use iced::{keyboard, time, window, Element, Subscription, Task, Theme};
use std::time::Duration;

pub struct WinGameApp {
    storage: Storage,
    audio: AudioEngine,
    settings: Settings,
    stats: crate::core::storage::AllStats,

    route: Route,
    sidebar_expanded: bool,
    notice: Option<InfoNotice>,

    // Active game instances
    minesweeper: MinesweeperGame,
    klondike: KlondikeGame,
    spider: SpiderGame,
    freecell: FreeCellGame,

    // UI transient states
    mine_hovered: Option<(usize, usize)>,
    mine_pressing: bool,
    mine_show_custom: bool,
    mine_custom_w: String,
    mine_custom_h: String,
    mine_custom_m: String,

    klondike_auto_completing: bool,
    freecell_auto_draining: bool,
    freecell_show_picker: bool,
    freecell_deal_input: String,

    cascade: VictoryCascade,
    auto_step_divider: u8,
}

impl WinGameApp {
    pub fn new() -> (Self, Task<Message>) {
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
            .unwrap_or_else(|| FreeCellGame::new(11982, false));

        let deal_str = freecell.deal_number.to_string();

        let app = Self {
            storage,
            audio: AudioEngine::new(),
            settings,
            stats,
            route: Route::Hub,
            sidebar_expanded: true,
            notice: None,
            minesweeper,
            klondike,
            spider,
            freecell,
            mine_hovered: None,
            mine_pressing: false,
            mine_show_custom: false,
            mine_custom_w: "16".into(),
            mine_custom_h: "16".into(),
            mine_custom_m: "40".into(),
            klondike_auto_completing: false,
            freecell_auto_draining: false,
            freecell_show_picker: false,
            freecell_deal_input: deal_str,
            cascade: VictoryCascade::default(),
            auto_step_divider: 0,
        };
        (app, Task::none())
    }

    pub fn title(&self) -> String {
        self.route.window_title().to_string()
    }

    pub fn theme(&self) -> Theme {
        FluentPalette::from(self.settings.theme, self.settings.accent).iced_theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let keys =
            keyboard::on_key_press(|key, modifiers| Some(Message::KeyPressed(key, modifiers)));
        let timer = time::every(Duration::from_secs(1)).map(|_| Message::TickSecond);

        let needs_frames =
            self.cascade.active || self.klondike_auto_completing || self.freecell_auto_draining;

        if needs_frames {
            let anim = window::frames().map(|_| Message::AnimationTick);
            Subscription::batch([keys, timer, anim])
        } else {
            Subscription::batch([keys, timer])
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // ---------- Window Controls ----------
            Message::DragWindow => return window::get_latest().and_then(window::drag),
            Message::MinimizeWindow => {
                return window::get_latest().and_then(|id| window::minimize(id, true));
            }
            Message::ToggleMaximizeWindow => {
                return window::get_latest().and_then(window::toggle_maximize);
            }
            Message::CloseWindow => {
                self.save_all_active_games();
                return window::get_latest().and_then(window::close);
            }

            // ---------- Navigation & Hub ----------
            Message::Navigate(target) => {
                self.save_current_route_game();
                self.route = target;
                self.notice = None;
                self.cascade.stop();
                self.klondike_auto_completing = false;
                self.freecell_auto_draining = false;
                if let Some(game_id) = route_to_game(target) {
                    self.stats.last_played = Some(game_id);
                    self.storage.save_stats(&self.stats);
                }
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            Message::ToggleSidebar => {
                self.sidebar_expanded = !self.sidebar_expanded;
            }
            Message::ContinueLastGame => {
                let target = self
                    .continue_candidate()
                    .or(self.stats.last_played)
                    .unwrap_or(GameId::Klondike);
                return self.update(Message::Navigate(Route::from_game(target)));
            }
            Message::StartDailyChallenge(game) => {
                self.save_current_route_game();
                self.cascade.stop();
                self.klondike_auto_completing = false;
                self.freecell_auto_draining = false;
                match game {
                    GameId::Minesweeper => {
                        self.minesweeper =
                            MinesweeperGame::new(Difficulty::Medium, daily_seed(1), true);
                        self.route = Route::Minesweeper;
                    }
                    GameId::Klondike => {
                        self.klondike = KlondikeGame::new(DrawMode::DrawThree, daily_seed(2), true);
                        self.route = Route::Klondike;
                    }
                    GameId::Spider => {
                        self.spider =
                            SpiderGame::new(SpiderDifficulty::TwoSuits, daily_seed(3), true);
                        self.route = Route::Spider;
                    }
                    GameId::FreeCell => {
                        let deal = ((daily_seed(4) % 32_000) as u32).max(1);
                        self.freecell = FreeCellGame::new(deal, true);
                        self.freecell_deal_input = deal.to_string();
                        self.route = Route::FreeCell;
                    }
                }
                self.stats.last_played = Some(game);
                self.storage.save_stats(&self.stats);
                self.notice = Some(InfoNotice {
                    text: format!(
                        "Today's Daily Challenge ({}) started — good luck!",
                        game.display_name()
                    ),
                    is_error: false,
                });
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            Message::DismissNotice => {
                self.notice = None;
            }

            // ---------- Timers & Animations ----------
            Message::TickSecond => match self.route {
                Route::Minesweeper => self.minesweeper.tick_second(),
                Route::Klondike => self.klondike.tick_second(),
                Route::Spider => self.spider.tick_second(),
                Route::FreeCell => self.freecell.tick_second(),
                _ => {}
            },
            Message::AnimationTick => {
                if self.cascade.active {
                    self.cascade.step();
                }
                self.auto_step_divider = self.auto_step_divider.wrapping_add(1);
                if self.auto_step_divider % 4 == 0 {
                    if self.klondike_auto_completing {
                        if self.klondike.auto_complete_step() {
                            self.audio
                                .play(SoundEffect::CardPlace, self.settings.sound_enabled);
                            if self.klondike.won {
                                self.klondike_auto_completing = false;
                                self.on_card_game_won(
                                    GameId::Klondike,
                                    self.klondike.elapsed_secs,
                                    self.klondike.score,
                                    self.klondike.is_daily,
                                );
                            }
                        } else {
                            self.klondike_auto_completing = false;
                        }
                    }
                    if self.freecell_auto_draining {
                        if self.freecell.safe_auto_foundation_step() {
                            self.audio
                                .play(SoundEffect::CardPlace, self.settings.sound_enabled);
                            if self.freecell.won {
                                self.freecell_auto_draining = false;
                                self.on_card_game_won(
                                    GameId::FreeCell,
                                    self.freecell.elapsed_secs,
                                    self.freecell.score,
                                    self.freecell.is_daily,
                                );
                            }
                        } else {
                            self.freecell_auto_draining = false;
                        }
                    }
                }
            }
            Message::KeyPressed(key, mods) => {
                return self.handle_shortcut(key, mods);
            }

            // ---------- Settings ----------
            Message::SetTheme(mode) => {
                self.settings.theme = mode;
                self.storage.save_settings(&self.settings);
            }
            Message::ToggleTheme => {
                self.settings.theme = match self.settings.theme {
                    ThemeMode::Light => ThemeMode::Dark,
                    ThemeMode::Dark => ThemeMode::Light,
                };
                self.storage.save_settings(&self.settings);
            }
            Message::SetAccent(accent) => {
                self.settings.accent = accent;
                self.storage.save_settings(&self.settings);
            }
            Message::SetTableFelt(felt) => {
                self.settings.table_felt = felt;
                self.storage.save_settings(&self.settings);
            }
            Message::SetCardBack(back) => {
                self.settings.card_back = back;
                self.storage.save_settings(&self.settings);
            }
            Message::SetMinesweeperTheme(theme) => {
                self.settings.minesweeper_theme = theme;
                self.storage.save_settings(&self.settings);
            }
            Message::ToggleFourColorDeck(v) => {
                self.settings.four_color_deck = v;
                self.storage.save_settings(&self.settings);
            }
            Message::ToggleSound => {
                self.settings.sound_enabled = !self.settings.sound_enabled;
                self.storage.save_settings(&self.settings);
            }
            Message::SetSound(v) => {
                self.settings.sound_enabled = v;
                self.storage.save_settings(&self.settings);
            }
            Message::ToggleQuestionMarks(v) => {
                self.settings.minesweeper_question_marks = v;
                self.storage.save_settings(&self.settings);
            }
            Message::ToggleAutoFoundation(v) => {
                self.settings.auto_foundation = v;
                self.storage.save_settings(&self.settings);
            }
            Message::ResetStats => {
                self.stats = Default::default();
                self.storage.save_stats(&self.stats);
                self.notice = Some(InfoNotice {
                    text: "All game statistics have been reset.".into(),
                    is_error: false,
                });
            }

            // ---------- Minesweeper ----------
            Message::MineNewGame(diff) => {
                self.minesweeper = MinesweeperGame::new(diff, random_seed(), false);
                self.mine_pressing = false;
                self.mine_show_custom = false;
                self.notice = None;
                self.storage.clear_save(GameId::Minesweeper);
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            Message::MineDaily => {
                return self.update(Message::StartDailyChallenge(GameId::Minesweeper));
            }
            Message::MineToggleFlagMode => {
                self.minesweeper.flag_mode = !self.minesweeper.flag_mode;
                self.audio
                    .play(SoundEffect::UiClick, self.settings.sound_enabled);
            }
            Message::MineHover(pos) => {
                self.mine_hovered = pos;
            }
            Message::MineBoardPress(pressed) => {
                self.mine_pressing = pressed;
            }
            Message::MineReveal(x, y) => {
                self.mine_pressing = false;
                match self.minesweeper.reveal(x, y) {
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
                }
            }
            Message::MineFlag(x, y) => {
                self.mine_pressing = false;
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
            Message::MineToggleCustomPanel => {
                self.mine_show_custom = !self.mine_show_custom;
            }
            Message::MineCustomWidth(s) => self.mine_custom_w = s,
            Message::MineCustomHeight(s) => self.mine_custom_h = s,
            Message::MineCustomMines(s) => self.mine_custom_m = s,
            Message::MineApplyCustom => {
                let w = self.mine_custom_w.trim().parse::<usize>().unwrap_or(16);
                let h = self.mine_custom_h.trim().parse::<usize>().unwrap_or(16);
                let m = self.mine_custom_m.trim().parse::<usize>().unwrap_or(40);
                let diff = Difficulty::Custom {
                    width: w,
                    height: h,
                    mines: m,
                };
                self.minesweeper = MinesweeperGame::new(diff, random_seed(), false);
                self.mine_show_custom = false;
                self.storage.clear_save(GameId::Minesweeper);
            }

            // ---------- Klondike ----------
            Message::KlondikeNewGame(mode) => {
                if self.klondike.moves > 0 && !self.klondike.won {
                    self.stats
                        .entry(GameId::Klondike)
                        .record_loss(self.klondike.elapsed_secs);
                    self.storage.save_stats(&self.stats);
                }
                self.klondike = KlondikeGame::new(mode, random_seed(), false);
                self.klondike_auto_completing = false;
                self.cascade.stop();
                self.notice = None;
                self.storage.clear_save(GameId::Klondike);
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            Message::KlondikeDaily => {
                return self.update(Message::StartDailyChallenge(GameId::Klondike));
            }
            Message::KlondikeDrawStock => {
                if self.klondike.draw_from_stock() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::Klondike, &self.klondike);
                }
            }
            Message::KlondikeMove(from, idx, to) => {
                if self.klondike.move_cards(from, idx, to) {
                    self.after_klondike_move();
                }
            }
            Message::KlondikeAutoMove(from, idx) => {
                if self.klondike.auto_move(from, idx) {
                    self.after_klondike_move();
                }
            }
            Message::KlondikeUndo => {
                if self.klondike.undo() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::Klondike, &self.klondike);
                }
            }
            Message::KlondikeHint => {
                if self.klondike.compute_hint().is_none() {
                    self.notice = Some(InfoNotice {
                        text: "No more obvious moves available — try Undo or a New Deal.".into(),
                        is_error: false,
                    });
                } else {
                    self.audio
                        .play(SoundEffect::UiClick, self.settings.sound_enabled);
                }
            }
            Message::KlondikeStartAutoComplete => {
                if self.klondike.can_auto_complete() {
                    self.klondike_auto_completing = true;
                }
            }

            // ---------- Spider Solitaire ----------
            Message::SpiderNewGame(diff) => {
                if self.spider.moves > 0 && !self.spider.won {
                    self.stats
                        .entry(GameId::Spider)
                        .record_loss(self.spider.elapsed_secs);
                    self.storage.save_stats(&self.stats);
                }
                self.spider = SpiderGame::new(diff, random_seed(), false);
                self.cascade.stop();
                self.notice = None;
                self.storage.clear_save(GameId::Spider);
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            Message::SpiderDaily => {
                return self.update(Message::StartDailyChallenge(GameId::Spider));
            }
            Message::SpiderDealRow => match self.spider.deal_row() {
                Ok(completed_set) => {
                    self.notice = None;
                    if completed_set {
                        self.audio
                            .play(SoundEffect::CardSweep, self.settings.sound_enabled);
                    } else {
                        self.audio
                            .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    }
                    if self.spider.won {
                        self.on_card_game_won(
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
                    self.notice = Some(InfoNotice {
                        text: reason.to_string(),
                        is_error: true,
                    });
                }
            },
            Message::SpiderMove(from_col, idx, to_col) => {
                let res = self.spider.move_run(from_col, idx, to_col);
                self.after_spider_move(res);
            }
            Message::SpiderAutoMove(from_col, idx) => {
                let res = self.spider.auto_move(from_col, idx);
                self.after_spider_move(res);
            }
            Message::SpiderUndo => {
                if self.spider.undo() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::Spider, &self.spider);
                }
            }
            Message::SpiderHint => {
                if self.spider.compute_hint().is_none() {
                    let msg = if self.spider.remaining_deals() > 0 {
                        "No tableau moves found — click the stock pile to deal a new row."
                    } else {
                        "No moves remaining — try Undo or start a New Game."
                    };
                    self.notice = Some(InfoNotice {
                        text: msg.into(),
                        is_error: false,
                    });
                } else {
                    self.audio
                        .play(SoundEffect::UiClick, self.settings.sound_enabled);
                }
            }

            // ---------- FreeCell ----------
            Message::FreeCellNewRandom => {
                let deal = ((random_seed() % 32_000) as u32).max(1);
                return self.update(Message::FreeCellNewDeal(deal));
            }
            Message::FreeCellNewDeal(deal) => {
                if self.freecell.moves > 0 && !self.freecell.won {
                    self.stats
                        .entry(GameId::FreeCell)
                        .record_loss(self.freecell.elapsed_secs);
                    self.storage.save_stats(&self.stats);
                }
                let clean_deal = deal.clamp(1, 1_000_000);
                self.freecell = FreeCellGame::new(clean_deal, false);
                self.freecell_deal_input = clean_deal.to_string();
                self.freecell_show_picker = false;
                self.freecell_auto_draining = false;
                self.cascade.stop();
                self.notice = None;
                self.storage.clear_save(GameId::FreeCell);
                self.audio
                    .play(SoundEffect::CardFlip, self.settings.sound_enabled);
            }
            Message::FreeCellDaily => {
                return self.update(Message::StartDailyChallenge(GameId::FreeCell));
            }
            Message::FreeCellToggleDealPicker => {
                self.freecell_show_picker = !self.freecell_show_picker;
            }
            Message::FreeCellDealInput(s) => {
                self.freecell_deal_input = s;
            }
            Message::FreeCellApplyDealInput => {
                if let Ok(num) = self.freecell_deal_input.trim().parse::<u32>() {
                    if num >= 1 {
                        return self.update(Message::FreeCellNewDeal(num));
                    }
                }
                self.notice = Some(InfoNotice {
                    text: "Enter a valid deal number between 1 and 32000.".into(),
                    is_error: true,
                });
            }
            Message::FreeCellMove(from, idx, to) => {
                if self.freecell.move_cards(from, idx, to) {
                    self.after_freecell_move();
                }
            }
            Message::FreeCellAutoMove(from, idx) => {
                if self.freecell.auto_move(from, idx) {
                    self.after_freecell_move();
                }
            }
            Message::FreeCellUndo => {
                self.freecell_auto_draining = false;
                if self.freecell.undo() {
                    self.audio
                        .play(SoundEffect::CardFlip, self.settings.sound_enabled);
                    self.storage.save_game(GameId::FreeCell, &self.freecell);
                }
            }
            Message::FreeCellHint => {
                if self.freecell.compute_hint().is_none() {
                    self.notice = Some(InfoNotice {
                        text: "No helpful moves found — try Undo or a New Deal.".into(),
                        is_error: false,
                    });
                } else {
                    self.audio
                        .play(SoundEffect::UiClick, self.settings.sound_enabled);
                }
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let palette = FluentPalette::from(self.settings.theme, self.settings.accent);

        let content = match self.route {
            Route::Hub => view_hub(HubRenderContext {
                palette,
                stats: &self.stats,
                continue_game: self.continue_candidate(),
            }),
            Route::Minesweeper => view_minesweeper(MinesweeperViewState {
                game: &self.minesweeper,
                settings: &self.settings,
                palette,
                hovered: self.mine_hovered,
                pressing_board: self.mine_pressing,
                show_custom: self.mine_show_custom,
                custom_w: &self.mine_custom_w,
                custom_h: &self.mine_custom_h,
                custom_m: &self.mine_custom_m,
            }),
            Route::Klondike => {
                view_klondike(&self.klondike, &self.settings, palette, &self.cascade)
            }
            Route::Spider => view_spider(&self.spider, &self.settings, palette, &self.cascade),
            Route::FreeCell => view_freecell(FreeCellViewState {
                game: &self.freecell,
                settings: &self.settings,
                palette,
                cascade: &self.cascade,
                show_deal_picker: self.freecell_show_picker,
                deal_input: &self.freecell_deal_input,
            }),
            Route::Statistics => view_stats(palette, &self.stats),
            Route::Settings => view_settings(palette, &self.settings),
        };

        view_shell(
            palette,
            self.route,
            self.sidebar_expanded,
            &self.settings,
            self.notice.as_ref(),
            content,
        )
    }

    fn handle_shortcut(&mut self, key: keyboard::Key, mods: keyboard::Modifiers) -> Task<Message> {
        // Ignore single-letter shortcuts while typing into a custom text input
        let typing_input = (self.route == Route::Minesweeper && self.mine_show_custom)
            || (self.route == Route::FreeCell && self.freecell_show_picker);

        if mods.command() {
            if let keyboard::Key::Character(ref c) = key {
                match c.as_str() {
                    "z" | "Z" => match self.route {
                        Route::Klondike => return self.update(Message::KlondikeUndo),
                        Route::Spider => return self.update(Message::SpiderUndo),
                        Route::FreeCell => return self.update(Message::FreeCellUndo),
                        _ => {}
                    },
                    "n" | "N" => match self.route {
                        Route::Minesweeper => {
                            return self.update(Message::MineNewGame(self.minesweeper.difficulty));
                        }
                        Route::Klondike => {
                            return self.update(Message::KlondikeNewGame(self.klondike.draw_mode));
                        }
                        Route::Spider => {
                            return self.update(Message::SpiderNewGame(self.spider.difficulty));
                        }
                        Route::FreeCell => return self.update(Message::FreeCellNewRandom),
                        _ => {}
                    },
                    "," => return self.update(Message::Navigate(Route::Settings)),
                    _ => {}
                }
            }
            return Task::none();
        }

        if typing_input {
            return Task::none();
        }

        match key {
            keyboard::Key::Character(ref c) if c.eq_ignore_ascii_case("h") => match self.route {
                Route::Klondike => return self.update(Message::KlondikeHint),
                Route::Spider => return self.update(Message::SpiderHint),
                Route::FreeCell => return self.update(Message::FreeCellHint),
                _ => {}
            },
            keyboard::Key::Character(ref c) if c.eq_ignore_ascii_case("f") => {
                if self.route == Route::Minesweeper {
                    if let Some((x, y)) = self.mine_hovered {
                        return self.update(Message::MineFlag(x, y));
                    }
                    return self.update(Message::MineToggleFlagMode);
                }
            }
            keyboard::Key::Named(Named::Space) => match self.route {
                Route::Minesweeper => {
                    if let Some((x, y)) = self.mine_hovered {
                        return self.update(Message::MineFlag(x, y));
                    }
                }
                Route::Klondike => return self.update(Message::KlondikeDrawStock),
                Route::Spider => return self.update(Message::SpiderDealRow),
                _ => {}
            },
            _ => {}
        }

        Task::none()
    }

    fn after_klondike_move(&mut self) {
        self.notice = None;
        if self.klondike.won {
            self.on_card_game_won(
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
        match outcome {
            SpiderMoveOutcome::Invalid => {}
            SpiderMoveOutcome::Moved { completed_set, won } => {
                self.notice = None;
                if won {
                    self.on_card_game_won(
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
    }

    fn after_freecell_move(&mut self) {
        self.notice = None;
        if self.freecell.won {
            self.on_card_game_won(
                GameId::FreeCell,
                self.freecell.elapsed_secs,
                self.freecell.score,
                self.freecell.is_daily,
            );
        } else {
            self.audio
                .play(SoundEffect::CardPlace, self.settings.sound_enabled);
            if self.settings.auto_foundation {
                self.freecell_auto_draining = true;
            }
            self.storage.save_game(GameId::FreeCell, &self.freecell);
        }
    }

    fn on_card_game_won(&mut self, game: GameId, elapsed: u32, score: i32, is_daily: bool) {
        self.audio
            .play(SoundEffect::Victory, self.settings.sound_enabled);
        self.cascade.start();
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

    fn save_current_route_game(&self) {
        match self.route {
            Route::Minesweeper if self.minesweeper.status == MinesweeperStatus::Playing => {
                self.storage
                    .save_game(GameId::Minesweeper, &self.minesweeper);
            }
            Route::Klondike if self.klondike.moves > 0 && !self.klondike.won => {
                self.storage.save_game(GameId::Klondike, &self.klondike);
            }
            Route::Spider if self.spider.moves > 0 && !self.spider.won => {
                self.storage.save_game(GameId::Spider, &self.spider);
            }
            Route::FreeCell if self.freecell.moves > 0 && !self.freecell.won => {
                self.storage.save_game(GameId::FreeCell, &self.freecell);
            }
            _ => {}
        }
    }

    fn save_all_active_games(&self) {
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

fn route_to_game(route: Route) -> Option<GameId> {
    match route {
        Route::Minesweeper => Some(GameId::Minesweeper),
        Route::Klondike => Some(GameId::Klondike),
        Route::Spider => Some(GameId::Spider),
        Route::FreeCell => Some(GameId::FreeCell),
        _ => None,
    }
}
