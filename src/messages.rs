use crate::core::storage::{
    AccentPreset, CardBackStyle, GameId, MinesweeperTheme, TableFelt, ThemeMode,
};
use crate::games::freecell::FreeCellPile;
use crate::games::klondike::{DrawMode, KlondikePile};
use crate::games::minesweeper::Difficulty;
use crate::games::spider::SpiderDifficulty;
use iced::keyboard;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Hub,
    Minesweeper,
    Klondike,
    Spider,
    FreeCell,
    Statistics,
    Settings,
}

impl Route {
    pub fn window_title(self) -> &'static str {
        match self {
            Route::Hub => "WinGame",
            Route::Minesweeper => "WinGame — Minesweeper",
            Route::Klondike => "WinGame — Solitaire (Klondike)",
            Route::Spider => "WinGame — Spider Solitaire",
            Route::FreeCell => "WinGame — FreeCell",
            Route::Statistics => "WinGame — Statistics",
            Route::Settings => "WinGame — Settings",
        }
    }

    pub fn from_game(game: GameId) -> Self {
        match game {
            GameId::Minesweeper => Route::Minesweeper,
            GameId::Klondike => Route::Klondike,
            GameId::Spider => Route::Spider,
            GameId::FreeCell => Route::FreeCell,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InfoNotice {
    pub text: String,
    pub is_error: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    // Window controls (authentic Win11 titlebar)
    DragWindow,
    MinimizeWindow,
    ToggleMaximizeWindow,
    CloseWindow,

    // Navigation & global UI
    Navigate(Route),
    ToggleSidebar,
    ContinueLastGame,
    StartDailyChallenge(GameId),
    DismissNotice,

    // Global ticks & input
    TickSecond,
    AnimationTick,
    KeyPressed(keyboard::Key, keyboard::Modifiers),

    // Settings
    SetTheme(ThemeMode),
    ToggleTheme,
    SetAccent(AccentPreset),
    SetTableFelt(TableFelt),
    SetCardBack(CardBackStyle),
    SetMinesweeperTheme(MinesweeperTheme),
    ToggleFourColorDeck(bool),
    ToggleSound,
    SetSound(bool),
    ToggleQuestionMarks(bool),
    ToggleAutoFoundation(bool),
    ResetStats,

    // Minesweeper
    MineNewGame(Difficulty),
    MineDaily,
    MineToggleFlagMode,
    MineReveal(usize, usize),
    MineFlag(usize, usize),
    MineHover(Option<(usize, usize)>),
    MineBoardPress(bool),
    MineToggleCustomPanel,
    MineCustomWidth(String),
    MineCustomHeight(String),
    MineCustomMines(String),
    MineApplyCustom,

    // Klondike
    KlondikeNewGame(DrawMode),
    KlondikeDaily,
    KlondikeDrawStock,
    KlondikeMove(KlondikePile, usize, KlondikePile),
    KlondikeAutoMove(KlondikePile, usize),
    KlondikeUndo,
    KlondikeHint,
    KlondikeStartAutoComplete,

    // Spider
    SpiderNewGame(SpiderDifficulty),
    SpiderDaily,
    SpiderDealRow,
    SpiderMove(usize, usize, usize),
    SpiderAutoMove(usize, usize),
    SpiderUndo,
    SpiderHint,

    // FreeCell
    FreeCellNewRandom,
    FreeCellNewDeal(u32),
    FreeCellDaily,
    FreeCellToggleDealPicker,
    FreeCellDealInput(String),
    FreeCellApplyDealInput,
    FreeCellMove(FreeCellPile, usize, FreeCellPile),
    FreeCellAutoMove(FreeCellPile, usize),
    FreeCellUndo,
    FreeCellHint,
}
