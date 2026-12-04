use chrono::Datelike;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

    pub fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Rank(pub u8);

impl Rank {
    pub const ACE: Rank = Rank(1);
    pub const KING: Rank = Rank(13);

    pub const ALL: [Rank; 13] = [
        Rank(1),
        Rank(2),
        Rank(3),
        Rank(4),
        Rank(5),
        Rank(6),
        Rank(7),
        Rank(8),
        Rank(9),
        Rank(10),
        Rank(11),
        Rank(12),
        Rank(13),
    ];

    pub fn value(self) -> u8 {
        self.0
    }

    pub fn label(self) -> &'static str {
        match self.0 {
            1 => "A",
            2 => "2",
            3 => "3",
            4 => "4",
            5 => "5",
            6 => "6",
            7 => "7",
            8 => "8",
            9 => "9",
            10 => "10",
            11 => "J",
            12 => "Q",
            13 => "K",
            _ => "?",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
    pub face_up: bool,
}

impl Card {
    pub fn new(suit: Suit, rank: Rank, face_up: bool) -> Self {
        Self {
            suit,
            rank,
            face_up,
        }
    }

    pub fn is_red(self) -> bool {
        self.suit.is_red()
    }
}

/// Deterministic daily seed based on current local date and a game salt.
pub fn daily_seed(game_salt: u64) -> u64 {
    let today = chrono::Local::now().date_naive();
    let date_code =
        (today.year() as u64) * 10_000 + (today.month() as u64) * 100 + (today.day() as u64);
    date_code.wrapping_mul(6364136223846793005) ^ game_salt.wrapping_mul(1442695040888963407)
}

pub fn today_key() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn random_seed() -> u64 {
    rand::random::<u64>()
}

/// Generates a shuffled standard 52-card deck from a deterministic seed.
pub fn shuffled_standard_deck(seed: u64) -> Vec<Card> {
    let mut deck = Vec::with_capacity(52);
    for suit in Suit::ALL {
        for rank in Rank::ALL {
            deck.push(Card::new(suit, rank, false));
        }
    }
    let mut rng = StdRng::seed_from_u64(seed);
    deck.shuffle(&mut rng);
    deck
}

/// Generates a shuffled 104-card Spider Solitaire deck (1, 2, or 4 suits).
pub fn shuffled_spider_deck(suits_count: u8, seed: u64) -> Vec<Card> {
    let suits: Vec<Suit> = match suits_count {
        1 => vec![Suit::Spades; 8],
        2 => vec![
            Suit::Spades,
            Suit::Hearts,
            Suit::Spades,
            Suit::Hearts,
            Suit::Spades,
            Suit::Hearts,
            Suit::Spades,
            Suit::Hearts,
        ],
        _ => vec![
            Suit::Spades,
            Suit::Hearts,
            Suit::Diamonds,
            Suit::Clubs,
            Suit::Spades,
            Suit::Hearts,
            Suit::Diamonds,
            Suit::Clubs,
        ],
    };

    let mut deck = Vec::with_capacity(104);
    for suit in suits {
        for rank in Rank::ALL {
            deck.push(Card::new(suit, rank, false));
        }
    }
    let mut rng = StdRng::seed_from_u64(seed);
    deck.shuffle(&mut rng);
    deck
}

/// Official Microsoft FreeCell LCG deal generator (#1..#32000 and beyond).
/// Order matches classic Windows FreeCell: Clubs, Diamonds, Hearts, Spades per rank A..K.
pub fn deal_ms_freecell(deal_number: u32) -> [Vec<Card>; 8] {
    let ms_suits = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];
    let mut deck = Vec::with_capacity(52);
    for rank in Rank::ALL {
        for suit in ms_suits {
            deck.push(Card::new(suit, rank, true));
        }
    }

    let mut state: u32 = deal_number;
    let mut columns: [Vec<Card>; 8] = Default::default();
    let mut col_idx = 0usize;

    while !deck.is_empty() {
        state = state.wrapping_mul(214_013).wrapping_add(2_531_011) & 0x7FFF_FFFF;
        let rand_val = (state >> 16) as usize;
        let pick = rand_val % deck.len();
        let last = deck.len() - 1;
        deck.swap(pick, last);
        let card = deck.pop().expect("deck non-empty");
        columns[col_idx].push(card);
        col_idx = (col_idx + 1) % 8;
    }

    columns
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn standard_deck_has_52_unique_cards() {
        let deck = shuffled_standard_deck(42);
        assert_eq!(deck.len(), 52);
        let unique: HashSet<(Suit, Rank)> = deck.iter().map(|c| (c.suit, c.rank)).collect();
        assert_eq!(unique.len(), 52);
    }

    #[test]
    fn same_seed_produces_identical_deck() {
        let d1 = shuffled_standard_deck(123456789);
        let d2 = shuffled_standard_deck(123456789);
        assert_eq!(d1, d2);
    }

    #[test]
    fn spider_deck_has_104_cards_with_correct_suit_counts() {
        for suits in [1u8, 2, 4] {
            let deck = shuffled_spider_deck(suits, 99);
            assert_eq!(deck.len(), 104);
            let distinct_suits: HashSet<Suit> = deck.iter().map(|c| c.suit).collect();
            assert_eq!(distinct_suits.len(), suits as usize);
        }
    }

    #[test]
    fn ms_freecell_deal_1_matches_classic_microsoft_order() {
        // Classic Microsoft FreeCell Deal #1 first row across 8 columns:
        // JD, 2D, 9H, JC, 5D, 7H, 7C, 5H
        let cols = deal_ms_freecell(1);
        assert_eq!(cols[0].len(), 7);
        assert_eq!(cols[3].len(), 7);
        assert_eq!(cols[4].len(), 6);
        assert_eq!(cols[7].len(), 6);

        let top_row: Vec<(Rank, Suit)> = cols.iter().map(|c| (c[0].rank, c[0].suit)).collect();
        assert_eq!(
            top_row,
            vec![
                (Rank(11), Suit::Diamonds),
                (Rank(2), Suit::Diamonds),
                (Rank(9), Suit::Hearts),
                (Rank(11), Suit::Clubs),
                (Rank(5), Suit::Diamonds),
                (Rank(7), Suit::Hearts),
                (Rank(7), Suit::Clubs),
                (Rank(5), Suit::Hearts),
            ]
        );
    }
}
