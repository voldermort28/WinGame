use crate::core::card::{shuffled_standard_deck, Card, Rank};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrawMode {
    DrawOne,
    DrawThree,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KlondikePile {
    Stock,
    Waste,
    Foundation(usize),
    Tableau(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KlondikeHint {
    pub from: KlondikePile,
    pub card_index: usize,
    pub to: KlondikePile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct KlondikeSnapshot {
    stock: Vec<Card>,
    waste: Vec<Card>,
    foundations: [Vec<Card>; 4],
    tableau: [Vec<Card>; 7],
    score: i32,
    moves: u32,
    stock_recycles: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KlondikeGame {
    pub draw_mode: DrawMode,
    pub seed: u64,
    pub is_daily: bool,
    pub stock: Vec<Card>,
    pub waste: Vec<Card>,
    pub foundations: [Vec<Card>; 4],
    pub tableau: [Vec<Card>; 7],
    pub score: i32,
    pub moves: u32,
    pub elapsed_secs: u32,
    pub stock_recycles: u32,
    pub won: bool,
    pub hint: Option<KlondikeHint>,
    undo_stack: Vec<KlondikeSnapshot>,
}

impl KlondikeGame {
    pub fn new(draw_mode: DrawMode, seed: u64, is_daily: bool) -> Self {
        let mut deck = shuffled_standard_deck(seed);
        let mut tableau: [Vec<Card>; 7] = Default::default();
        for (col_idx, col) in tableau.iter_mut().enumerate() {
            for row in 0..=col_idx {
                let mut card = deck.pop().expect("52 cards available");
                card.face_up = row == col_idx;
                col.push(card);
            }
        }
        // Remaining 24 cards become the stock (face down)
        for card in &mut deck {
            card.face_up = false;
        }

        Self {
            draw_mode,
            seed,
            is_daily,
            stock: deck,
            waste: Vec::new(),
            foundations: Default::default(),
            tableau,
            score: 0,
            moves: 0,
            elapsed_secs: 0,
            stock_recycles: 0,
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
        if self.undo_stack.len() >= 120 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(KlondikeSnapshot {
            stock: self.stock.clone(),
            waste: self.waste.clone(),
            foundations: self.foundations.clone(),
            tableau: self.tableau.clone(),
            score: self.score,
            moves: self.moves,
            stock_recycles: self.stock_recycles,
        });
    }

    pub fn undo(&mut self) -> bool {
        if let Some(snap) = self.undo_stack.pop() {
            self.stock = snap.stock;
            self.waste = snap.waste;
            self.foundations = snap.foundations;
            self.tableau = snap.tableau;
            self.score = snap.score;
            self.moves = snap.moves;
            self.stock_recycles = snap.stock_recycles;
            self.won = false;
            self.hint = None;
            true
        } else {
            false
        }
    }

    pub fn draw_from_stock(&mut self) -> bool {
        if self.won {
            return false;
        }
        self.hint = None;
        if !self.stock.is_empty() {
            self.push_undo();
            let count = match self.draw_mode {
                DrawMode::DrawOne => 1,
                DrawMode::DrawThree => 3.min(self.stock.len()),
            };
            for _ in 0..count {
                if let Some(mut c) = self.stock.pop() {
                    c.face_up = true;
                    self.waste.push(c);
                }
            }
            self.moves += 1;
            true
        } else if !self.waste.is_empty() {
            self.push_undo();
            while let Some(mut c) = self.waste.pop() {
                c.face_up = false;
                self.stock.push(c);
            }
            self.stock_recycles += 1;
            match self.draw_mode {
                DrawMode::DrawOne if self.stock_recycles >= 1 => {
                    self.score = (self.score - 100).max(0);
                }
                DrawMode::DrawThree if self.stock_recycles >= 3 => {
                    self.score = (self.score - 20).max(0);
                }
                _ => {}
            }
            self.moves += 1;
            true
        } else {
            false
        }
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

    pub fn can_place_on_tableau(&self, card: Card, t_idx: usize) -> bool {
        if t_idx >= 7 {
            return false;
        }
        match self.tableau[t_idx].last() {
            None => card.rank == Rank::KING,
            Some(top) => {
                top.face_up
                    && top.is_red() != card.is_red()
                    && card.rank.value() + 1 == top.rank.value()
            }
        }
    }

    pub fn movable_cards(&self, from: KlondikePile, card_index: usize) -> Option<Vec<Card>> {
        match from {
            KlondikePile::Waste => {
                let top = self.waste.last().copied()?;
                if card_index + 1 == self.waste.len() {
                    Some(vec![top])
                } else {
                    None
                }
            }
            KlondikePile::Foundation(f) => {
                let top = self.foundations.get(f)?.last().copied()?;
                if card_index + 1 == self.foundations[f].len() {
                    Some(vec![top])
                } else {
                    None
                }
            }
            KlondikePile::Tableau(t) => {
                let col = self.tableau.get(t)?;
                if card_index >= col.len() || !col[card_index].face_up {
                    return None;
                }
                Some(col[card_index..].to_vec())
            }
            KlondikePile::Stock => None,
        }
    }

    pub fn can_move(&self, from: KlondikePile, card_index: usize, to: KlondikePile) -> bool {
        if from == to || self.won {
            return false;
        }
        let Some(cards) = self.movable_cards(from, card_index) else {
            return false;
        };
        let lead = cards[0];
        match to {
            KlondikePile::Foundation(f) => {
                cards.len() == 1 && self.can_place_on_foundation(lead, f)
            }
            KlondikePile::Tableau(t) => self.can_place_on_tableau(lead, t),
            _ => false,
        }
    }

    pub fn move_cards(&mut self, from: KlondikePile, card_index: usize, to: KlondikePile) -> bool {
        if !self.can_move(from, card_index, to) {
            return false;
        }
        self.push_undo();
        self.hint = None;

        let cards: Vec<Card> = match from {
            KlondikePile::Waste => vec![self.waste.pop().expect("waste top")],
            KlondikePile::Foundation(f) => vec![self.foundations[f].pop().expect("foundation top")],
            KlondikePile::Tableau(t) => self.tableau[t].split_off(card_index),
            KlondikePile::Stock => unreachable!(),
        };

        // Flip newly exposed tableau card
        if let KlondikePile::Tableau(t) = from {
            if let Some(last) = self.tableau[t].last_mut() {
                if !last.face_up {
                    last.face_up = true;
                    self.score += 5;
                }
            }
        }

        match to {
            KlondikePile::Foundation(f) => {
                self.foundations[f].push(cards[0]);
                if !matches!(from, KlondikePile::Foundation(_)) {
                    self.score += 10;
                }
            }
            KlondikePile::Tableau(t) => {
                self.tableau[t].extend(cards);
                match from {
                    KlondikePile::Waste => self.score += 5,
                    KlondikePile::Foundation(_) => self.score = (self.score - 15).max(0),
                    _ => {}
                }
            }
            _ => unreachable!(),
        }

        self.moves += 1;
        self.check_win();
        true
    }

    pub fn auto_move(&mut self, from: KlondikePile, card_index: usize) -> bool {
        // 1. Try Foundations first if moving a single top card
        for f in 0..4 {
            if self.can_move(from, card_index, KlondikePile::Foundation(f)) {
                return self.move_cards(from, card_index, KlondikePile::Foundation(f));
            }
        }
        // 2. Try Tableau columns (prefer non-empty first, then empty for Kings)
        for t in 0..7 {
            if !self.tableau[t].is_empty()
                && self.can_move(from, card_index, KlondikePile::Tableau(t))
            {
                return self.move_cards(from, card_index, KlondikePile::Tableau(t));
            }
        }
        for t in 0..7 {
            if self.tableau[t].is_empty()
                && self.can_move(from, card_index, KlondikePile::Tableau(t))
            {
                return self.move_cards(from, card_index, KlondikePile::Tableau(t));
            }
        }
        false
    }

    pub fn can_auto_complete(&self) -> bool {
        !self.won
            && self.stock.is_empty()
            && self.waste.is_empty()
            && self.tableau.iter().flatten().all(|c| c.face_up)
    }

    pub fn auto_complete_step(&mut self) -> bool {
        if !self.can_auto_complete() {
            return false;
        }
        // Pick the lowest-rank top tableau card that can move to any foundation
        let mut best: Option<(usize, usize, u8)> = None;
        for t in 0..7 {
            if let Some(&card) = self.tableau[t].last() {
                for f in 0..4 {
                    if self.can_place_on_foundation(card, f) {
                        if best.map_or(true, |(_, _, r)| card.rank.value() < r) {
                            best = Some((t, f, card.rank.value()));
                        }
                        break;
                    }
                }
            }
        }
        if let Some((t, f, _)) = best {
            let idx = self.tableau[t].len() - 1;
            self.move_cards(KlondikePile::Tableau(t), idx, KlondikePile::Foundation(f))
        } else {
            false
        }
    }

    pub fn compute_hint(&mut self) -> Option<KlondikeHint> {
        if self.won {
            return None;
        }
        // 1. Tableau top -> Foundation
        for t in 0..7 {
            if !self.tableau[t].is_empty() {
                let idx = self.tableau[t].len() - 1;
                for f in 0..4 {
                    if self.can_move(KlondikePile::Tableau(t), idx, KlondikePile::Foundation(f)) {
                        let h = KlondikeHint {
                            from: KlondikePile::Tableau(t),
                            card_index: idx,
                            to: KlondikePile::Foundation(f),
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
                }
            }
        }
        // 2. Waste -> Foundation
        if !self.waste.is_empty() {
            let idx = self.waste.len() - 1;
            for f in 0..4 {
                if self.can_move(KlondikePile::Waste, idx, KlondikePile::Foundation(f)) {
                    let h = KlondikeHint {
                        from: KlondikePile::Waste,
                        card_index: idx,
                        to: KlondikePile::Foundation(f),
                    };
                    self.hint = Some(h);
                    return Some(h);
                }
            }
        }
        // 3. Tableau -> Tableau (only meaningful moves: reveals hidden card, or empties a column for a non-King base)
        for t in 0..7 {
            if let Some(first_up) = self.tableau[t].iter().position(|c| c.face_up) {
                let card = self.tableau[t][first_up];
                for dst in 0..7 {
                    if dst == t {
                        continue;
                    }
                    // Avoid shifting a King already sitting at index 0 onto another empty column
                    if first_up == 0 && card.rank == Rank::KING && self.tableau[dst].is_empty() {
                        continue;
                    }
                    if self.can_move(
                        KlondikePile::Tableau(t),
                        first_up,
                        KlondikePile::Tableau(dst),
                    ) {
                        let h = KlondikeHint {
                            from: KlondikePile::Tableau(t),
                            card_index: first_up,
                            to: KlondikePile::Tableau(dst),
                        };
                        self.hint = Some(h);
                        return Some(h);
                    }
                }
            }
        }
        // 4. Waste -> Tableau
        if !self.waste.is_empty() {
            let idx = self.waste.len() - 1;
            for dst in 0..7 {
                if self.can_move(KlondikePile::Waste, idx, KlondikePile::Tableau(dst)) {
                    let h = KlondikeHint {
                        from: KlondikePile::Waste,
                        card_index: idx,
                        to: KlondikePile::Tableau(dst),
                    };
                    self.hint = Some(h);
                    return Some(h);
                }
            }
        }
        // 5. Stock draw / recycle
        if !self.stock.is_empty() || !self.waste.is_empty() {
            let h = KlondikeHint {
                from: KlondikePile::Stock,
                card_index: 0,
                to: KlondikePile::Waste,
            };
            self.hint = Some(h);
            return Some(h);
        }
        self.hint = None;
        None
    }

    fn check_win(&mut self) {
        self.won = self.foundations.iter().all(|f| f.len() == 13);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::card::Suit;

    #[test]
    fn initial_deal_has_valid_card_distribution() {
        let game = KlondikeGame::new(DrawMode::DrawThree, 100, false);
        assert_eq!(game.stock.len(), 24);
        assert!(game.waste.is_empty());
        for col in 0..7 {
            assert_eq!(game.tableau[col].len(), col + 1);
            for (idx, card) in game.tableau[col].iter().enumerate() {
                assert_eq!(card.face_up, idx == col);
            }
        }
    }

    #[test]
    fn draw_three_and_recycle_work_and_undo_restores_state() {
        let mut game = KlondikeGame::new(DrawMode::DrawThree, 42, false);
        assert!(game.draw_from_stock());
        assert_eq!(game.waste.len(), 3);
        assert_eq!(game.stock.len(), 21);
        assert!(game.undo());
        assert_eq!(game.waste.len(), 0);
        assert_eq!(game.stock.len(), 24);
    }

    #[test]
    fn tableau_and_foundation_rules_enforced() {
        let mut game = KlondikeGame::new(DrawMode::DrawOne, 1, false);
        game.stock.clear();
        game.waste.clear();
        for col in &mut game.tableau {
            col.clear();
        }
        game.tableau[0].push(Card::new(Suit::Spades, Rank::ACE, true));
        game.tableau[1].push(Card::new(Suit::Hearts, Rank(8), true));
        game.tableau[2].push(Card::new(Suit::Clubs, Rank(7), true));

        // Ace -> Foundation
        assert!(game.move_cards(KlondikePile::Tableau(0), 0, KlondikePile::Foundation(0)));
        assert_eq!(game.score, 10);

        // Black 7 onto Red 8
        assert!(game.move_cards(KlondikePile::Tableau(2), 0, KlondikePile::Tableau(1)));
        assert_eq!(game.tableau[1].len(), 2);

        // Cannot put Red 8 onto empty column (only King allowed)
        assert!(!game.can_move(KlondikePile::Tableau(1), 0, KlondikePile::Tableau(3)));
    }

    #[test]
    fn auto_complete_finishes_all_face_up_board() {
        let mut game = KlondikeGame::new(DrawMode::DrawOne, 1, false);
        game.stock.clear();
        game.waste.clear();
        for col in &mut game.tableau {
            col.clear();
        }
        for (i, suit) in Suit::ALL.into_iter().enumerate() {
            for r in (1..=13).rev() {
                game.tableau[i].push(Card::new(suit, Rank(r), true));
            }
        }
        assert!(game.can_auto_complete());
        let mut steps = 0;
        while game.auto_complete_step() {
            steps += 1;
            assert!(steps <= 52);
        }
        assert!(game.won);
        assert_eq!(steps, 52);
    }
}
