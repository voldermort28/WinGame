use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    Medium,
    Expert,
    Custom {
        width: usize,
        height: usize,
        mines: usize,
    },
}

impl Difficulty {
    pub fn dimensions(self) -> (usize, usize, usize) {
        match self {
            Difficulty::Easy => (9, 9, 10),
            Difficulty::Medium => (16, 16, 40),
            Difficulty::Expert => (30, 16, 99),
            Difficulty::Custom {
                width,
                height,
                mines,
            } => {
                let w = width.clamp(5, 30);
                let h = height.clamp(5, 24);
                let max_mines = (w * h).saturating_sub(9).max(1);
                (w, h, mines.clamp(1, max_mines))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CellState {
    Hidden,
    Revealed,
    Flagged,
    Questioned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub has_mine: bool,
    pub adjacent: u8,
    pub state: CellState,
    pub triggered_mine: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            has_mine: false,
            adjacent: 0,
            state: CellState::Hidden,
            triggered_mine: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MinesweeperStatus {
    Ready,
    Playing,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealOutcome {
    Nothing,
    Revealed(usize),
    HitMine,
    Won,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinesweeperGame {
    pub width: usize,
    pub height: usize,
    pub mine_count: usize,
    pub difficulty: Difficulty,
    pub seed: u64,
    pub is_daily: bool,
    pub cells: Vec<Cell>,
    pub status: MinesweeperStatus,
    pub elapsed_secs: u32,
    pub flag_mode: bool,
    pub first_click_done: bool,
    pub revealed_safe: usize,
    pub flags_placed: usize,
}

impl MinesweeperGame {
    pub fn new(difficulty: Difficulty, seed: u64, is_daily: bool) -> Self {
        let (width, height, mine_count) = difficulty.dimensions();
        Self {
            width,
            height,
            mine_count,
            difficulty,
            seed,
            is_daily,
            cells: vec![Cell::default(); width * height],
            status: MinesweeperStatus::Ready,
            elapsed_secs: 0,
            flag_mode: false,
            first_click_done: false,
            revealed_safe: 0,
            flags_placed: 0,
        }
    }

    pub fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[cfg(test)]
    pub fn cell(&self, x: usize, y: usize) -> &Cell {
        &self.cells[self.index(x, y)]
    }

    pub fn remaining_mines(&self) -> i32 {
        self.mine_count as i32 - self.flags_placed as i32
    }

    pub fn is_finished(&self) -> bool {
        matches!(
            self.status,
            MinesweeperStatus::Won | MinesweeperStatus::Lost
        )
    }

    pub fn tick_second(&mut self) {
        if self.status == MinesweeperStatus::Playing && self.elapsed_secs < 9999 {
            self.elapsed_secs += 1;
        }
    }

    pub fn neighbors(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::with_capacity(8);
        let x0 = x.saturating_sub(1);
        let y0 = y.saturating_sub(1);
        let x1 = (x + 1).min(self.width - 1);
        let y1 = (y + 1).min(self.height - 1);
        for ny in y0..=y1 {
            for nx in x0..=x1 {
                if nx != x || ny != y {
                    out.push((nx, ny));
                }
            }
        }
        out
    }

    fn place_mines(&mut self, safe_x: usize, safe_y: usize) {
        let mut excluded = self.neighbors(safe_x, safe_y);
        excluded.push((safe_x, safe_y));

        let mut candidates: Vec<usize> = (0..self.cells.len())
            .filter(|&idx| {
                let cx = idx % self.width;
                let cy = idx / self.width;
                !excluded.contains(&(cx, cy))
            })
            .collect();

        // Fallback if board is very dense: only exclude the clicked cell itself
        if candidates.len() < self.mine_count {
            let safe_idx = self.index(safe_x, safe_y);
            candidates = (0..self.cells.len())
                .filter(|&idx| idx != safe_idx)
                .collect();
        }

        let mut rng = StdRng::seed_from_u64(self.seed);
        candidates.shuffle(&mut rng);

        for idx in candidates.into_iter().take(self.mine_count) {
            self.cells[idx].has_mine = true;
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.index(x, y);
                if self.cells[idx].has_mine {
                    self.cells[idx].adjacent = 0;
                    continue;
                }
                let count = self
                    .neighbors(x, y)
                    .into_iter()
                    .filter(|&(nx, ny)| self.cells[self.index(nx, ny)].has_mine)
                    .count() as u8;
                self.cells[idx].adjacent = count;
            }
        }
        self.first_click_done = true;
    }

    pub fn reveal(&mut self, x: usize, y: usize) -> RevealOutcome {
        if x >= self.width || y >= self.height || self.is_finished() {
            return RevealOutcome::Nothing;
        }

        let idx = self.index(x, y);
        match self.cells[idx].state {
            CellState::Flagged => return RevealOutcome::Nothing,
            CellState::Revealed => return self.chord(x, y),
            CellState::Hidden | CellState::Questioned => {}
        }

        if !self.first_click_done {
            self.place_mines(x, y);
            self.status = MinesweeperStatus::Playing;
        }

        if self.cells[idx].has_mine {
            self.trigger_loss(idx);
            return RevealOutcome::HitMine;
        }

        let opened = self.flood_reveal(x, y);
        if self.check_win() {
            RevealOutcome::Won
        } else if opened > 0 {
            RevealOutcome::Revealed(opened)
        } else {
            RevealOutcome::Nothing
        }
    }

    pub fn chord(&mut self, x: usize, y: usize) -> RevealOutcome {
        if x >= self.width || y >= self.height || self.is_finished() {
            return RevealOutcome::Nothing;
        }
        let idx = self.index(x, y);
        let cell = self.cells[idx];
        if cell.state != CellState::Revealed || cell.adjacent == 0 {
            return RevealOutcome::Nothing;
        }

        let neighbors = self.neighbors(x, y);
        let flagged_neighbors = neighbors
            .iter()
            .filter(|&&(nx, ny)| self.cells[self.index(nx, ny)].state == CellState::Flagged)
            .count() as u8;

        if flagged_neighbors != cell.adjacent {
            return RevealOutcome::Nothing;
        }

        let mut total_opened = 0usize;
        for (nx, ny) in neighbors {
            let nidx = self.index(nx, ny);
            if matches!(
                self.cells[nidx].state,
                CellState::Hidden | CellState::Questioned
            ) {
                if self.cells[nidx].has_mine {
                    self.trigger_loss(nidx);
                    return RevealOutcome::HitMine;
                }
                total_opened += self.flood_reveal(nx, ny);
            }
        }

        if self.check_win() {
            RevealOutcome::Won
        } else if total_opened > 0 {
            RevealOutcome::Revealed(total_opened)
        } else {
            RevealOutcome::Nothing
        }
    }

    fn flood_reveal(&mut self, start_x: usize, start_y: usize) -> usize {
        let mut queue = VecDeque::new();
        queue.push_back((start_x, start_y));
        let mut opened = 0usize;

        while let Some((x, y)) = queue.pop_front() {
            let idx = self.index(x, y);
            if !matches!(
                self.cells[idx].state,
                CellState::Hidden | CellState::Questioned
            ) {
                continue;
            }
            if self.cells[idx].has_mine {
                continue;
            }
            self.cells[idx].state = CellState::Revealed;
            self.revealed_safe += 1;
            opened += 1;

            if self.cells[idx].adjacent == 0 {
                for (nx, ny) in self.neighbors(x, y) {
                    let nidx = self.index(nx, ny);
                    if matches!(
                        self.cells[nidx].state,
                        CellState::Hidden | CellState::Questioned
                    ) {
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
        opened
    }

    fn trigger_loss(&mut self, triggered_idx: usize) {
        self.status = MinesweeperStatus::Lost;
        self.cells[triggered_idx].triggered_mine = true;
        self.cells[triggered_idx].state = CellState::Revealed;
        for cell in &mut self.cells {
            if cell.has_mine && cell.state != CellState::Flagged {
                cell.state = CellState::Revealed;
            }
        }
    }

    fn check_win(&mut self) -> bool {
        let total_safe = self.width * self.height - self.mine_count;
        if self.revealed_safe >= total_safe {
            self.status = MinesweeperStatus::Won;
            let mut flags = 0;
            for cell in &mut self.cells {
                if cell.has_mine {
                    cell.state = CellState::Flagged;
                    flags += 1;
                }
            }
            self.flags_placed = flags;
            true
        } else {
            false
        }
    }

    pub fn toggle_flag(&mut self, x: usize, y: usize, allow_question_marks: bool) -> bool {
        if x >= self.width || y >= self.height || self.is_finished() {
            return false;
        }
        let idx = self.index(x, y);
        match self.cells[idx].state {
            CellState::Revealed => false,
            CellState::Hidden => {
                self.cells[idx].state = CellState::Flagged;
                self.flags_placed += 1;
                true
            }
            CellState::Flagged => {
                self.flags_placed = self.flags_placed.saturating_sub(1);
                self.cells[idx].state = if allow_question_marks {
                    CellState::Questioned
                } else {
                    CellState::Hidden
                };
                true
            }
            CellState::Questioned => {
                self.cells[idx].state = CellState::Hidden;
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_click_is_always_safe_with_empty_neighborhood() {
        for seed in 1..25u64 {
            let mut game = MinesweeperGame::new(Difficulty::Easy, seed, false);
            let outcome = game.reveal(4, 4);
            assert!(matches!(
                outcome,
                RevealOutcome::Revealed(_) | RevealOutcome::Won
            ));
            assert!(!game.cell(4, 4).has_mine);
            assert_eq!(game.cell(4, 4).adjacent, 0);
            for (nx, ny) in game.neighbors(4, 4) {
                assert!(!game.cell(nx, ny).has_mine);
                assert_eq!(game.cell(nx, ny).state, CellState::Revealed);
            }
        }
    }

    #[test]
    fn chording_opens_neighbors_when_flag_count_matches() {
        let mut game = MinesweeperGame::new(
            Difficulty::Custom {
                width: 5,
                height: 5,
                mines: 1,
            },
            1,
            false,
        );
        // Place mine manually at (0, 0)
        game.first_click_done = true;
        game.status = MinesweeperStatus::Playing;
        let i00 = game.index(0, 0);
        let i10 = game.index(1, 0);
        let i01 = game.index(0, 1);
        let i11 = game.index(1, 1);
        game.cells[i00].has_mine = true;
        game.cells[i10].adjacent = 1;
        game.cells[i01].adjacent = 1;
        game.cells[i11].adjacent = 1;

        assert_eq!(game.reveal(1, 1), RevealOutcome::Revealed(1));
        assert!(game.toggle_flag(0, 0, false));
        // Chording on (1, 1) opens the remaining 7 safe neighbors and floods the board to Win!
        assert_eq!(game.reveal(1, 1), RevealOutcome::Won);
        assert_eq!(game.status, MinesweeperStatus::Won);
    }

    #[test]
    fn hitting_mine_transitions_to_lost_and_reveals_mines() {
        let mut game = MinesweeperGame::new(
            Difficulty::Custom {
                width: 5,
                height: 5,
                mines: 1,
            },
            1,
            false,
        );
        game.first_click_done = true;
        game.status = MinesweeperStatus::Playing;
        let i22 = game.index(2, 2);
        game.cells[i22].has_mine = true;

        assert_eq!(game.reveal(2, 2), RevealOutcome::HitMine);
        assert_eq!(game.status, MinesweeperStatus::Lost);
        assert!(game.cell(2, 2).triggered_mine);
    }

    #[test]
    fn flag_cycle_respects_question_mark_setting() {
        let mut game = MinesweeperGame::new(Difficulty::Easy, 7, false);
        assert!(game.toggle_flag(0, 0, true));
        assert_eq!(game.cell(0, 0).state, CellState::Flagged);
        assert_eq!(game.remaining_mines(), 9);
        assert!(game.toggle_flag(0, 0, true));
        assert_eq!(game.cell(0, 0).state, CellState::Questioned);
        assert_eq!(game.remaining_mines(), 10);
        assert!(game.toggle_flag(0, 0, true));
        assert_eq!(game.cell(0, 0).state, CellState::Hidden);
    }
}
