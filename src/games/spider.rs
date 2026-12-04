use crate::core::card::{shuffled_spider_deck, Card, Suit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpiderDifficulty {
    OneSuit,
    TwoSuits,
    FourSuits,
}

impl SpiderDifficulty {
    pub fn suits_count(self) -> u8 {
        match self {
            SpiderDifficulty::OneSuit => 1,
            SpiderDifficulty::TwoSuits => 2,
            SpiderDifficulty::FourSuits => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SpiderDifficulty::OneSuit => "1 Suit",
            SpiderDifficulty::TwoSuits => "2 Suits",
            SpiderDifficulty::FourSuits => "4 Suits",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpiderHint {
    pub from_col: usize,
    pub card_index: usize,
    pub to_col: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SpiderSnapshot {
    stock: Vec<Card>,
    tableau: [Vec<Card>; 10],
    completed: Vec<Suit>,
    score: i32,
    moves: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiderMoveOutcome {
    Invalid,
    Moved { completed_set: bool, won: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiderGame {
    pub difficulty: SpiderDifficulty,
    pub seed: u64,
    pub is_daily: bool,
    pub stock: Vec<Card>,
    pub tableau: [Vec<Card>; 10],
    pub completed: Vec<Suit>,
    pub score: i32,
    pub moves: u32,
    pub elapsed_secs: u32,
    pub won: bool,
    pub hint: Option<SpiderHint>,
    undo_stack: Vec<SpiderSnapshot>,
}

impl SpiderGame {
    pub fn new(difficulty: SpiderDifficulty, seed: u64, is_daily: bool) -> Self {
        let mut deck = shuffled_spider_deck(difficulty.suits_count(), seed);
        let mut tableau: [Vec<Card>; 10] = Default::default();
        for (col_idx, col) in tableau.iter_mut().enumerate() {
            let count = if col_idx < 4 { 6 } else { 5 };
            for row in 0..count {
                let mut card = deck.pop().expect("104 cards");
                card.face_up = row + 1 == count;
                col.push(card);
            }
        }
        for card in &mut deck {
            card.face_up = false;
        }

        Self {
            difficulty,
            seed,
            is_daily,
            stock: deck,
            tableau,
            completed: Vec::new(),
            score: 500,
            moves: 0,
            elapsed_secs: 0,
            won: false,
            hint: None,
            undo_stack: Vec::new(),
        }
    }

    pub fn remaining_deals(&self) -> usize {
        self.stock.len() / 10
    }

    pub fn tick_second(&mut self) {
        if !self.won && self.moves > 0 && self.elapsed_secs < 35_999 {
            self.elapsed_secs += 1;
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty() && !self.won
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= 120 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(SpiderSnapshot {
            stock: self.stock.clone(),
            tableau: self.tableau.clone(),
            completed: self.completed.clone(),
            score: self.score,
            moves: self.moves,
        });
    }

    pub fn undo(&mut self) -> bool {
        if let Some(snap) = self.undo_stack.pop() {
            self.stock = snap.stock;
            self.tableau = snap.tableau;
            self.completed = snap.completed;
            self.score = snap.score;
            self.moves = snap.moves;
            self.won = false;
            self.hint = None;
            true
        } else {
            false
        }
    }

    /// Returns the earliest card index in `col` that belongs to the active movable same-suit run.
    /// Face-up cards above this index are dimmed in the UI, matching Microsoft Spider Solitaire.
    pub fn movable_run_start(&self, col_idx: usize) -> usize {
        let col = &self.tableau[col_idx];
        if col.is_empty() {
            return 0;
        }
        let mut start = col.len() - 1;
        while start > 0 {
            let upper = col[start - 1];
            let lower = col[start];
            if upper.face_up
                && upper.suit == lower.suit
                && upper.rank.value() == lower.rank.value() + 1
            {
                start -= 1;
            } else {
                break;
            }
        }
        start
    }

    pub fn is_movable_run(&self, col_idx: usize, card_index: usize) -> bool {
        if col_idx >= 10 {
            return false;
        }
        let col = &self.tableau[col_idx];
        if card_index >= col.len() || !col[card_index].face_up {
            return false;
        }
        card_index >= self.movable_run_start(col_idx)
    }

    pub fn can_move(&self, from_col: usize, card_index: usize, to_col: usize) -> bool {
        if self.won || from_col == to_col || from_col >= 10 || to_col >= 10 {
            return false;
        }
        if !self.is_movable_run(from_col, card_index) {
            return false;
        }
        let moving = self.tableau[from_col][card_index];
        match self.tableau[to_col].last() {
            None => true,
            Some(dest) => dest.face_up && dest.rank.value() == moving.rank.value() + 1,
        }
    }

    pub fn move_run(
        &mut self,
        from_col: usize,
        card_index: usize,
        to_col: usize,
    ) -> SpiderMoveOutcome {
        if !self.can_move(from_col, card_index, to_col) {
            return SpiderMoveOutcome::Invalid;
        }
        self.push_undo();
        self.hint = None;

        let moved = self.tableau[from_col].split_off(card_index);
        if let Some(last) = self.tableau[from_col].last_mut() {
            last.face_up = true;
        }
        self.tableau[to_col].extend(moved);
        self.moves += 1;
        self.score = (self.score - 1).max(0);

        let completed_set = self.collect_completed_run(to_col);
        SpiderMoveOutcome::Moved {
            completed_set,
            won: self.won,
        }
    }

    pub fn auto_move(&mut self, from_col: usize, card_index: usize) -> SpiderMoveOutcome {
        if !self.is_movable_run(from_col, card_index) {
            return SpiderMoveOutcome::Invalid;
        }
        let lead = self.tableau[from_col][card_index];
        // 1. Prefer same-suit non-empty destination
        for dst in 0..10 {
            if dst == from_col {
                continue;
            }
            if let Some(top) = self.tableau[dst].last() {
                if top.face_up && top.suit == lead.suit && top.rank.value() == lead.rank.value() + 1
                {
                    return self.move_run(from_col, card_index, dst);
                }
            }
        }
        // 2. Any valid non-empty destination
        for dst in 0..10 {
            if dst != from_col
                && !self.tableau[dst].is_empty()
                && self.can_move(from_col, card_index, dst)
            {
                return self.move_run(from_col, card_index, dst);
            }
        }
        // 3. Empty column
        for dst in 0..10 {
            if dst != from_col
                && self.tableau[dst].is_empty()
                && self.can_move(from_col, card_index, dst)
            {
                return self.move_run(from_col, card_index, dst);
            }
        }
        SpiderMoveOutcome::Invalid
    }

    pub fn deal_row(&mut self) -> Result<bool, &'static str> {
        if self.won {
            return Err("Game already won");
        }
        if self.stock.len() < 10 {
            return Err("No cards remaining in stock");
        }
        if self.tableau.iter().any(|col| col.is_empty()) {
            return Err("Fill all empty columns before dealing a new row");
        }

        self.push_undo();
        self.hint = None;
        let mut any_completed = false;
        for col_idx in 0..10 {
            let mut card = self.stock.pop().expect("10 cards available");
            card.face_up = true;
            self.tableau[col_idx].push(card);
            if self.collect_completed_run(col_idx) {
                any_completed = true;
            }
        }
        self.moves += 1;
        Ok(any_completed)
    }

    fn collect_completed_run(&mut self, col_idx: usize) -> bool {
        let col = &self.tableau[col_idx];
        if col.len() < 13 {
            return false;
        }
        let start = col.len() - 13;
        let suit = col[start].suit;
        let is_complete = col[start..].iter().enumerate().all(|(offset, card)| {
            card.face_up && card.suit == suit && card.rank.value() == (13 - offset as u8)
        });
        if !is_complete {
            return false;
        }
        self.tableau[col_idx].truncate(start);
        if let Some(last) = self.tableau[col_idx].last_mut() {
            last.face_up = true;
        }
        self.completed.push(suit);
        self.score += 100;
        if self.completed.len() == 8 {
            self.won = true;
        }
        true
    }

    pub fn compute_hint(&mut self) -> Option<SpiderHint> {
        if self.won {
            return None;
        }
        // 1. Same-suit build that improves or extends a run
        for src in 0..10 {
            if self.tableau[src].is_empty() {
                continue;
            }
            let start = self.movable_run_start(src);
            let lead = self.tableau[src][start];
            let already_same_suit_parent = start > 0
                && self.tableau[src][start - 1].face_up
                && self.tableau[src][start - 1].suit == lead.suit
                && self.tableau[src][start - 1].rank.value() == lead.rank.value() + 1;
            if already_same_suit_parent {
                continue;
            }
            for dst in 0..10 {
                if dst == src {
                    continue;
                }
                if let Some(top) = self.tableau[dst].last() {
                    if top.face_up
                        && top.suit == lead.suit
                        && top.rank.value() == lead.rank.value() + 1
                    {
                        let h = SpiderHint {
                            from_col: src,
                            card_index: start,
                            to_col: dst,
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
                }
            }
        }
        // 2. Any move onto non-empty column that uncovers a face-down card or frees a column
        for src in 0..10 {
            if self.tableau[src].is_empty() {
                continue;
            }
            let start = self.movable_run_start(src);
            for dst in 0..10 {
                if dst == src || self.tableau[dst].is_empty() {
                    continue;
                }
                if self.can_move(src, start, dst) {
                    let h = SpiderHint {
                        from_col: src,
                        card_index: start,
                        to_col: dst,
                    };
                    self.hint = Some(h);
                    return Some(h);
                }
            }
        }
        // 3. Move to empty column (only if src has cards underneath)
        for src in 0..10 {
            if self.tableau[src].is_empty() {
                continue;
            }
            let start = self.movable_run_start(src);
            if start == 0 {
                continue;
            }
            for dst in 0..10 {
                if dst != src && self.tableau[dst].is_empty() {
                    let h = SpiderHint {
                        from_col: src,
                        card_index: start,
                        to_col: dst,
                    };
                    self.hint = Some(h);
                    return Some(h);
                }
            }
        }
        self.hint = None;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::card::Rank;

    #[test]
    fn initial_deal_matches_standard_spider_54_plus_50() {
        let game = SpiderGame::new(SpiderDifficulty::TwoSuits, 12, false);
        assert_eq!(game.stock.len(), 50);
        assert_eq!(game.remaining_deals(), 5);
        for c in 0..4 {
            assert_eq!(game.tableau[c].len(), 6);
        }
        for c in 4..10 {
            assert_eq!(game.tableau[c].len(), 5);
        }
    }

    #[test]
    fn cannot_deal_with_empty_column() {
        let mut game = SpiderGame::new(SpiderDifficulty::OneSuit, 7, false);
        game.tableau[0].clear();
        assert!(game.deal_row().is_err());
    }

    #[test]
    fn completed_king_to_ace_run_collects_and_awards_100_points() {
        let mut game = SpiderGame::new(SpiderDifficulty::OneSuit, 1, false);
        for col in &mut game.tableau {
            col.clear();
        }
        for r in (2..=13).rev() {
            game.tableau[0].push(Card::new(Suit::Spades, Rank(r), true));
        }
        game.tableau[1].push(Card::new(Suit::Spades, Rank::ACE, true));

        let res = game.move_run(1, 0, 0);
        assert_eq!(
            res,
            SpiderMoveOutcome::Moved {
                completed_set: true,
                won: false
            }
        );
        assert!(game.tableau[0].is_empty());
        assert_eq!(game.completed, vec![Suit::Spades]);
        assert_eq!(game.score, 599);
    }

    #[test]
    fn movable_run_start_dims_non_matching_upper_cards() {
        let mut game = SpiderGame::new(SpiderDifficulty::TwoSuits, 1, false);
        game.tableau[0] = vec![
            Card::new(Suit::Hearts, Rank(10), true),
            Card::new(Suit::Spades, Rank(9), true),
            Card::new(Suit::Spades, Rank(8), true),
        ];
        assert_eq!(game.movable_run_start(0), 1);
        assert!(!game.is_movable_run(0, 0));
        assert!(game.is_movable_run(0, 1));
    }
}
