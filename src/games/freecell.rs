use crate::core::card::{deal_ms_freecell, Card, Rank, Suit};
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FreeCellDifficulty {
    Easy,
    #[default]
    Medium,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FreeCellPile {
    FreeCell(usize),
    Foundation(usize),
    Tableau(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeCellHint {
    pub from: FreeCellPile,
    pub card_index: usize,
    pub to: FreeCellPile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FreeCellSnapshot {
    free_cells: [Option<Card>; 4],
    foundations: [Vec<Card>; 4],
    tableau: [Vec<Card>; 8],
    score: i32,
    moves: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreeCellGame {
    pub deal_number: u32,
    #[serde(default)]
    pub difficulty: FreeCellDifficulty,
    pub is_daily: bool,
    pub free_cells: [Option<Card>; 4],
    pub foundations: [Vec<Card>; 4],
    pub tableau: [Vec<Card>; 8],
    pub score: i32,
    pub moves: u32,
    pub elapsed_secs: u32,
    pub won: bool,
    pub hint: Option<FreeCellHint>,
    undo_stack: Vec<FreeCellSnapshot>,
}

/// Deals a deterministic 52-card FreeCell tableau tailored to the chosen difficulty:
/// - `Easy`: High cards (10–K) placed deeper at the back, low cards (A–4) near the exposed front.
/// - `Medium`: Official classic Microsoft FreeCell LCG deal (`deal_ms_freecell`).
/// - `Hard`: Low cards (A–4) buried deep at the back behind high cards (10–K) at the front.
pub fn deal_freecell_tableau(deal_number: u32, difficulty: FreeCellDifficulty) -> [Vec<Card>; 8] {
    if difficulty == FreeCellDifficulty::Medium {
        return deal_ms_freecell(deal_number);
    }

    let mut low = Vec::with_capacity(16);
    let mut mid = Vec::with_capacity(20);
    let mut high = Vec::with_capacity(16);
    for suit in Suit::ALL {
        for rank in Rank::ALL {
            let card = Card::new(suit, rank, true);
            match rank.value() {
                1..=4 => low.push(card),
                5..=9 => mid.push(card),
                _ => high.push(card),
            }
        }
    }

    let salt: u64 = match difficulty {
        FreeCellDifficulty::Easy => 0xE5A1_0001,
        FreeCellDifficulty::Hard => 0xFA4D_0003,
        FreeCellDifficulty::Medium => 0,
    };
    let mut rng = StdRng::seed_from_u64((deal_number as u64).wrapping_mul(2_654_435_761) ^ salt);
    low.shuffle(&mut rng);
    mid.shuffle(&mut rng);
    high.shuffle(&mut rng);

    let mut ordered = Vec::with_capacity(52);
    match difficulty {
        FreeCellDifficulty::Easy => {
            ordered.extend(high);
            ordered.extend(mid);
            ordered.extend(low);
        }
        FreeCellDifficulty::Hard => {
            ordered.extend(low);
            ordered.extend(mid);
            ordered.extend(high);
        }
        FreeCellDifficulty::Medium => unreachable!(),
    }

    let mut columns: [Vec<Card>; 8] = Default::default();
    for (idx, card) in ordered.into_iter().enumerate() {
        columns[idx % 8].push(card);
    }
    columns
}

impl FreeCellGame {
    pub fn new(deal_number: u32, is_daily: bool) -> Self {
        Self::new_with_difficulty(deal_number, FreeCellDifficulty::Medium, is_daily)
    }

    pub fn new_with_difficulty(
        deal_number: u32,
        difficulty: FreeCellDifficulty,
        is_daily: bool,
    ) -> Self {
        let deal = deal_number.max(1);
        Self {
            deal_number: deal,
            difficulty,
            is_daily,
            free_cells: [None; 4],
            foundations: Default::default(),
            tableau: deal_freecell_tableau(deal, difficulty),
            score: 0,
            moves: 0,
            elapsed_secs: 0,
            won: false,
            hint: None,
            undo_stack: Vec::new(),
        }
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
        if self.undo_stack.len() >= 150 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(FreeCellSnapshot {
            free_cells: self.free_cells,
            foundations: self.foundations.clone(),
            tableau: self.tableau.clone(),
            score: self.score,
            moves: self.moves,
        });
    }

    pub fn undo(&mut self) -> bool {
        if let Some(snap) = self.undo_stack.pop() {
            self.free_cells = snap.free_cells;
            self.foundations = snap.foundations;
            self.tableau = snap.tableau;
            self.score = snap.score;
            self.moves = snap.moves;
            self.won = false;
            self.hint = None;
            true
        } else {
            false
        }
    }

    pub fn max_supermove(&self, dest_is_empty_tableau: bool) -> usize {
        let empty_free = self.free_cells.iter().filter(|c| c.is_none()).count();
        let empty_tab = self.tableau.iter().filter(|col| col.is_empty()).count();
        let usable_tab = if dest_is_empty_tableau {
            empty_tab.saturating_sub(1)
        } else {
            empty_tab
        };
        (1 + empty_free) * (1usize << usable_tab.min(6))
    }

    pub fn is_valid_sequence(&self, col_idx: usize, start_idx: usize) -> bool {
        let Some(col) = self.tableau.get(col_idx) else {
            return false;
        };
        if start_idx >= col.len() {
            return false;
        }
        for i in start_idx..col.len() - 1 {
            let upper = col[i];
            let lower = col[i + 1];
            if upper.is_red() == lower.is_red() || upper.rank.value() != lower.rank.value() + 1 {
                return false;
            }
        }
        true
    }

    pub fn can_place_on_foundation(&self, card: Card, f_idx: usize) -> bool {
        if f_idx >= 4 {
            return false;
        }
        match self.foundations[f_idx].last() {
            None => card.rank == Rank::ACE,
            Some(top) => top.suit == card.suit && card.rank.value() == top.rank.value() + 1,
        }
    }

    pub fn can_move(&self, from: FreeCellPile, card_index: usize, to: FreeCellPile) -> bool {
        if from == to || self.won {
            return false;
        }
        let cards = match from {
            FreeCellPile::FreeCell(i) => match self.free_cells.get(i).and_then(|c| *c) {
                Some(c) => vec![c],
                None => return false,
            },
            FreeCellPile::Tableau(t) => {
                if !self.is_valid_sequence(t, card_index) {
                    return false;
                }
                self.tableau[t][card_index..].to_vec()
            }
            FreeCellPile::Foundation(_) => return false,
        };

        let lead = cards[0];
        match to {
            FreeCellPile::FreeCell(i) => i < 4 && cards.len() == 1 && self.free_cells[i].is_none(),
            FreeCellPile::Foundation(f) => {
                cards.len() == 1 && self.can_place_on_foundation(lead, f)
            }
            FreeCellPile::Tableau(t) => {
                if t >= 8 {
                    return false;
                }
                let dest_empty = self.tableau[t].is_empty();
                if cards.len() > self.max_supermove(dest_empty) {
                    return false;
                }
                match self.tableau[t].last() {
                    None => true,
                    Some(top) => {
                        top.is_red() != lead.is_red() && top.rank.value() == lead.rank.value() + 1
                    }
                }
            }
        }
    }

    pub fn move_cards(&mut self, from: FreeCellPile, card_index: usize, to: FreeCellPile) -> bool {
        if !self.can_move(from, card_index, to) {
            return false;
        }
        self.push_undo();
        self.hint = None;

        let cards: Vec<Card> = match from {
            FreeCellPile::FreeCell(i) => vec![self.free_cells[i].take().expect("card in freecell")],
            FreeCellPile::Tableau(t) => self.tableau[t].split_off(card_index),
            FreeCellPile::Foundation(_) => unreachable!(),
        };

        match to {
            FreeCellPile::FreeCell(i) => self.free_cells[i] = Some(cards[0]),
            FreeCellPile::Foundation(f) => {
                self.foundations[f].push(cards[0]);
                self.score += 10;
            }
            FreeCellPile::Tableau(t) => {
                self.tableau[t].extend(cards);
            }
        }

        self.moves += 1;
        self.won = self.foundations.iter().all(|f| f.len() == 13);
        true
    }

    pub fn auto_move(&mut self, from: FreeCellPile, card_index: usize) -> bool {
        // 1. Foundation first
        for f in 0..4 {
            if self.can_move(from, card_index, FreeCellPile::Foundation(f)) {
                return self.move_cards(from, card_index, FreeCellPile::Foundation(f));
            }
        }
        // 2. Non-empty Tableau column
        for t in 0..8 {
            if !self.tableau[t].is_empty()
                && self.can_move(from, card_index, FreeCellPile::Tableau(t))
            {
                return self.move_cards(from, card_index, FreeCellPile::Tableau(t));
            }
        }
        // 3. Empty Tableau column
        for t in 0..8 {
            if self.tableau[t].is_empty()
                && self.can_move(from, card_index, FreeCellPile::Tableau(t))
            {
                return self.move_cards(from, card_index, FreeCellPile::Tableau(t));
            }
        }
        // 4. Empty FreeCell
        for i in 0..4 {
            if self.can_move(from, card_index, FreeCellPile::FreeCell(i)) {
                return self.move_cards(from, card_index, FreeCellPile::FreeCell(i));
            }
        }
        false
    }

    pub fn is_safe_for_foundation(&self, card: Card) -> bool {
        if card.rank.value() <= 2 {
            return true;
        }
        let target_is_red = card.is_red();
        // Check minimum foundation rank among both opposite-color suits
        let mut opp_ranks = Vec::with_capacity(2);
        for f in &self.foundations {
            if let Some(top) = f.last() {
                if top.is_red() != target_is_red {
                    opp_ranks.push(top.rank.value());
                }
            }
        }
        if opp_ranks.len() < 2 {
            return false;
        }
        opp_ranks.into_iter().min().unwrap_or(0) >= card.rank.value() - 1
    }

    pub fn is_trivially_won(&self) -> bool {
        // All columns are strictly descending in rank (no buried lower cards)
        self.tableau.iter().all(|col| {
            col.windows(2)
                .all(|w| w[0].rank.value() >= w[1].rank.value())
        })
    }

    /// Moves one safe card up to its Foundation without adding extra Undo steps.
    pub fn safe_auto_foundation_step(&mut self) -> bool {
        if self.won {
            return false;
        }
        let trivial = self.is_trivially_won();

        for i in 0..4 {
            if let Some(card) = self.free_cells[i] {
                if trivial || self.is_safe_for_foundation(card) {
                    for f in 0..4 {
                        if self.can_place_on_foundation(card, f) {
                            self.free_cells[i] = None;
                            self.foundations[f].push(card);
                            self.score += 10;
                            self.won = self.foundations.iter().all(|p| p.len() == 13);
                            return true;
                        }
                    }
                }
            }
        }

        for t in 0..8 {
            if let Some(&card) = self.tableau[t].last() {
                if trivial || self.is_safe_for_foundation(card) {
                    for f in 0..4 {
                        if self.can_place_on_foundation(card, f) {
                            self.tableau[t].pop();
                            self.foundations[f].push(card);
                            self.score += 10;
                            self.won = self.foundations.iter().all(|p| p.len() == 13);
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    pub fn compute_hint(&mut self) -> Option<FreeCellHint> {
        if self.won {
            return None;
        }
        // 1. FreeCell / Tableau -> Foundation
        for i in 0..4 {
            if self.free_cells[i].is_some() {
                for f in 0..4 {
                    if self.can_move(FreeCellPile::FreeCell(i), 0, FreeCellPile::Foundation(f)) {
                        let h = FreeCellHint {
                            from: FreeCellPile::FreeCell(i),
                            card_index: 0,
                            to: FreeCellPile::Foundation(f),
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
                }
            }
        }
        for t in 0..8 {
            if !self.tableau[t].is_empty() {
                let idx = self.tableau[t].len() - 1;
                for f in 0..4 {
                    if self.can_move(FreeCellPile::Tableau(t), idx, FreeCellPile::Foundation(f)) {
                        let h = FreeCellHint {
                            from: FreeCellPile::Tableau(t),
                            card_index: idx,
                            to: FreeCellPile::Foundation(f),
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
                }
            }
        }
        // 2. FreeCell -> Non-empty Tableau
        for i in 0..4 {
            if self.free_cells[i].is_some() {
                for t in 0..8 {
                    if !self.tableau[t].is_empty()
                        && self.can_move(FreeCellPile::FreeCell(i), 0, FreeCellPile::Tableau(t))
                    {
                        let h = FreeCellHint {
                            from: FreeCellPile::FreeCell(i),
                            card_index: 0,
                            to: FreeCellPile::Tableau(t),
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
                }
            }
        }
        // 3. Tableau -> Non-empty Tableau
        for src in 0..8 {
            for idx in 0..self.tableau[src].len() {
                if !self.is_valid_sequence(src, idx) {
                    continue;
                }
                for dst in 0..8 {
                    if dst == src || self.tableau[dst].is_empty() {
                        continue;
                    }
                    if self.can_move(FreeCellPile::Tableau(src), idx, FreeCellPile::Tableau(dst)) {
                        let h = FreeCellHint {
                            from: FreeCellPile::Tableau(src),
                            card_index: idx,
                            to: FreeCellPile::Tableau(dst),
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
                }
            }
        }
        // 4. Tableau top -> Empty FreeCell
        for src in 0..8 {
            if !self.tableau[src].is_empty() {
                let idx = self.tableau[src].len() - 1;
                for i in 0..4 {
                    if self.can_move(FreeCellPile::Tableau(src), idx, FreeCellPile::FreeCell(i)) {
                        let h = FreeCellHint {
                            from: FreeCellPile::Tableau(src),
                            card_index: idx,
                            to: FreeCellPile::FreeCell(i),
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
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
    use crate::core::card::Suit;

    #[test]
    fn supermove_limit_matches_standard_formula() {
        let mut game = FreeCellGame::new(1, false);
        // 4 empty free cells, 0 empty columns -> (1 + 4) * 2^0 = 5
        assert_eq!(game.max_supermove(false), 5);
        // Empty 1 column -> (1 + 4) * 2^1 = 10 to non-empty, (1 + 4) * 2^0 = 5 to empty
        game.tableau[0].clear();
        assert_eq!(game.max_supermove(false), 10);
        assert_eq!(game.max_supermove(true), 5);
        // Fill 2 free cells -> (1 + 2) * 2^1 = 6 to non-empty
        game.free_cells[0] = Some(Card::new(Suit::Spades, Rank::ACE, true));
        game.free_cells[1] = Some(Card::new(Suit::Hearts, Rank::ACE, true));
        assert_eq!(game.max_supermove(false), 6);
    }

    #[test]
    fn safe_auto_foundation_respects_opposite_color_ranks() {
        let mut game = FreeCellGame::new(1, false);
        for col in &mut game.tableau {
            col.clear();
        }
        // Aces & 2s are always safe
        assert!(game.is_safe_for_foundation(Card::new(Suit::Spades, Rank::ACE, true)));
        assert!(game.is_safe_for_foundation(Card::new(Suit::Spades, Rank(2), true)));
        // 3 of Spades is NOT safe until Hearts and Diamonds both have at least 2
        assert!(!game.is_safe_for_foundation(Card::new(Suit::Spades, Rank(3), true)));

        game.foundations[0] = vec![
            Card::new(Suit::Hearts, Rank::ACE, true),
            Card::new(Suit::Hearts, Rank(2), true),
        ];
        game.foundations[1] = vec![
            Card::new(Suit::Diamonds, Rank::ACE, true),
            Card::new(Suit::Diamonds, Rank(2), true),
        ];
        assert!(game.is_safe_for_foundation(Card::new(Suit::Spades, Rank(3), true)));
    }

    #[test]
    fn supermove_executes_and_undoes_cleanly() {
        let mut game = FreeCellGame::new(1, false);
        for col in &mut game.tableau {
            col.clear();
        }
        game.tableau[0] = vec![
            Card::new(Suit::Clubs, Rank(8), true),
            Card::new(Suit::Hearts, Rank(7), true),
            Card::new(Suit::Spades, Rank(6), true),
        ];
        game.tableau[1] = vec![Card::new(Suit::Diamonds, Rank(9), true)];

        assert!(game.move_cards(FreeCellPile::Tableau(0), 0, FreeCellPile::Tableau(1)));
        assert_eq!(game.tableau[1].len(), 4);
        assert!(game.tableau[0].is_empty());
        assert!(game.undo());
        assert_eq!(game.tableau[0].len(), 3);
        assert_eq!(game.tableau[1].len(), 1);
    }

    #[test]
    fn three_difficulties_deal_52_unique_cards_with_distinct_rank_profiles() {
        use std::collections::HashSet;
        for diff in [
            FreeCellDifficulty::Easy,
            FreeCellDifficulty::Medium,
            FreeCellDifficulty::Hard,
        ] {
            let game = FreeCellGame::new_with_difficulty(42, diff, false);
            assert_eq!(game.difficulty, diff);
            let all: Vec<Card> = game.tableau.iter().flatten().copied().collect();
            assert_eq!(all.len(), 52);
            let uniq: HashSet<(Suit, Rank)> = all.iter().map(|c| (c.suit, c.rank)).collect();
            assert_eq!(uniq.len(), 52);
        }

        let easy = FreeCellGame::new_with_difficulty(42, FreeCellDifficulty::Easy, false);
        let hard = FreeCellGame::new_with_difficulty(42, FreeCellDifficulty::Hard, false);
        let easy_front_avg: f64 = easy
            .tableau
            .iter()
            .map(|c| c.last().unwrap().rank.value() as f64)
            .sum::<f64>()
            / 8.0;
        let hard_front_avg: f64 = hard
            .tableau
            .iter()
            .map(|c| c.last().unwrap().rank.value() as f64)
            .sum::<f64>()
            / 8.0;
        assert!(
            easy_front_avg < 4.5 && hard_front_avg > 9.5,
            "expected easy front cards ({easy_front_avg}) much lower than hard front cards ({hard_front_avg})"
        );
    }
}
