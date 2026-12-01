use std::cmp::Ordering;

use crate::{Card, Rank};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    HighCard,
    Pair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
}

impl Category {
    pub const ALL: [Category; 9] = [
        Category::HighCard,
        Category::Pair,
        Category::TwoPair,
        Category::ThreeOfAKind,
        Category::Straight,
        Category::Flush,
        Category::FullHouse,
        Category::FourOfAKind,
        Category::StraightFlush,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::HighCard => "High card",
            Category::Pair => "Pair",
            Category::TwoPair => "Two pair",
            Category::ThreeOfAKind => "Three of a kind",
            Category::Straight => "Straight",
            Category::Flush => "Flush",
            Category::FullHouse => "Full house",
            Category::FourOfAKind => "Four of a kind",
            Category::StraightFlush => "Straight flush",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub category: Category,
    pub ranks: [Rank; 5],
    pub cards: [Card; 5],
}

impl PartialEq for Hand {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Hand {}

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Hand {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.category, self.ranks).cmp(&(other.category, other.ranks))
    }
}

impl Hand {
    pub fn name(&self) -> String {
        let [a, b, ..] = self.ranks;
        match self.category {
            Category::HighCard => format!("{} high", capitalize(a.name())),
            Category::Pair => format!("Pair of {}", a.plural()),
            Category::TwoPair => format!("Two pair, {} and {}", a.plural(), self.ranks[2].plural()),
            Category::ThreeOfAKind => format!("Three of a kind, {}", a.plural()),
            Category::Straight => format!("Straight, {} high", a.name()),
            Category::Flush => format!("Flush, {} high", a.name()),
            Category::FullHouse => {
                format!(
                    "Full house, {} full of {}",
                    a.plural(),
                    self.ranks[3].plural()
                )
            }
            Category::FourOfAKind => format!("Four of a kind, {}", a.plural()),
            Category::StraightFlush if a == Rank::Ace && b == Rank::King => "Royal flush".into(),
            Category::StraightFlush => format!("Straight flush, {} high", a.name()),
        }
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub fn evaluate(cards: &[Card]) -> Hand {
    best_hand(cards, cards.len())
}

/// Like [`evaluate`], but when hole and board cards make the same hand, the
/// returned `cards` use as few hole cards as possible.
pub fn evaluate_split(hole: &[Card], board: &[Card]) -> Hand {
    let all: Vec<Card> = board.iter().chain(hole).copied().collect();
    best_hand(&all, board.len())
}

// Cards at index `first_hole` and later are hole cards.
fn best_hand(cards: &[Card], first_hole: usize) -> Hand {
    assert!(
        (5..=7).contains(&cards.len()),
        "evaluate needs 5 to 7 cards, got {}",
        cards.len()
    );
    let n = cards.len();
    let mut best: Option<(Hand, usize)> = None;
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                for d in c + 1..n {
                    for e in d + 1..n {
                        let picked = [a, b, c, d, e];
                        let hand = evaluate_five(picked.map(|i| cards[i]));
                        let hole_used = picked.iter().filter(|&&i| i >= first_hole).count();
                        let better = match best {
                            None => true,
                            Some((b, used)) => hand > b || (hand == b && hole_used < used),
                        };
                        if better {
                            best = Some((hand, hole_used));
                        }
                    }
                }
            }
        }
    }
    best.expect("at least one five-card hand").0
}

fn evaluate_five(mut cards: [Card; 5]) -> Hand {
    cards.sort_by_key(|c| std::cmp::Reverse(c.rank));

    let flush = cards.iter().all(|c| c.suit == cards[0].suit);
    let distinct = cards.windows(2).all(|w| w[0].rank != w[1].rank);
    let straight = if !distinct {
        false
    } else if cards[0].rank as u8 - cards[4].rank as u8 == 4 {
        true
    } else if cards[0].rank == Rank::Ace && cards[1].rank == Rank::Five {
        cards.rotate_left(1);
        true
    } else {
        false
    };

    if straight {
        let ranks = cards.map(|c| c.rank);
        let category = if flush {
            Category::StraightFlush
        } else {
            Category::Straight
        };
        return Hand {
            category,
            ranks,
            cards,
        };
    }

    // Group by rank: bigger groups first, then higher rank.
    let snapshot = cards;
    cards.sort_by(|x, y| {
        let count = |r: Rank| cards_with(&snapshot, r);
        count(y.rank).cmp(&count(x.rank)).then(y.rank.cmp(&x.rank))
    });
    let ranks = cards.map(|c| c.rank);
    let sizes = group_sizes(&ranks);
    let category = match sizes.as_slice() {
        [4, 1] => Category::FourOfAKind,
        [3, 2] => Category::FullHouse,
        _ if flush => Category::Flush,
        [3, 1, 1] => Category::ThreeOfAKind,
        [2, 2, 1] => Category::TwoPair,
        [2, 1, 1, 1] => Category::Pair,
        _ => Category::HighCard,
    };
    Hand {
        category,
        ranks,
        cards,
    }
}

fn cards_with(cards: &[Card; 5], rank: Rank) -> usize {
    cards.iter().filter(|c| c.rank == rank).count()
}

fn group_sizes(sorted: &[Rank; 5]) -> Vec<usize> {
    let mut sizes = Vec::with_capacity(5);
    let mut i = 0;
    while i < 5 {
        let j = (i..5).find(|&j| sorted[j] != sorted[i]).unwrap_or(5);
        sizes.push(j - i);
        i = j;
    }
    sizes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::cards;
    use crate::{Rank, Suit};

    #[test]
    fn two_trips_is_full_house() {
        let h = evaluate(&cards("Ks Kd Kh 9c 9d 9s 2c"));
        assert_eq!(h.category, Category::FullHouse);
        assert_eq!(h.name(), "Full house, kings full of nines");
    }

    #[test]
    fn three_pairs_keeps_best_two_and_kicker() {
        let h = evaluate(&cards("Ks Kd 9c 9d 4h 4s Ac"));
        assert_eq!(h.category, Category::TwoPair);
        assert_eq!(
            h.ranks,
            [Rank::King, Rank::King, Rank::Nine, Rank::Nine, Rank::Ace]
        );
    }

    #[test]
    fn wheel_is_five_high() {
        let h = evaluate(&cards("Ah 2c 3d 4s 5h 9c Kd"));
        assert_eq!(h.category, Category::Straight);
        assert_eq!(h.name(), "Straight, five high");
    }

    #[test]
    fn flush_beats_straight() {
        assert_eq!(
            evaluate(&cards("2h 6h 9h Jh 7c 8d Th")).category,
            Category::Flush
        );
    }

    #[test]
    fn straight_flush_beats_flush() {
        assert_eq!(
            evaluate(&cards("5h 6h 7h 8h 9h Ah 2h")).category,
            Category::StraightFlush
        );
    }

    #[test]
    fn royal_flush_name() {
        assert_eq!(
            evaluate(&cards("As Ks Qs Js Ts 2d 3c")).name(),
            "Royal flush"
        );
    }

    #[test]
    fn board_only_pair_counts() {
        assert_eq!(
            evaluate(&cards("2c 7d 9s 9h Kc Jd 4s")).name(),
            "Pair of nines"
        );
    }

    #[test]
    fn high_card_name() {
        assert_eq!(evaluate(&cards("Ah 7c 4d 9s Jd 2c 3h")).name(), "Ace high");
    }

    #[test]
    fn cards_that_play_are_the_flush() {
        let h = evaluate(&cards("As 7s Ks 9s Kd 4s 2h"));
        assert_eq!(h.name(), "Flush, ace high");
        assert!(h.cards.iter().all(|c| c.suit == Suit::Spades));
    }

    #[test]
    fn ordering_matches_poker() {
        assert!(evaluate(&cards("Ah Ad Kc Qs 2d")) > evaluate(&cards("Kh Kd Ac Qs Jd")));
    }

    #[test]
    fn ties_prefer_board_cards() {
        let hole = cards("9h Kd");
        let board = cards("5c 6d 7s 8h 9c");
        let h = evaluate_split(&hole, &board);
        assert_eq!(h.name(), "Straight, nine high");
        assert!(h.cards.iter().all(|c| board.contains(c)), "{:?}", h.cards);
    }

    #[test]
    fn split_uses_hole_cards_when_they_play() {
        let hole = cards("Ah Kh");
        let board = cards("2h 7h 9h Jc 3d");
        let h = evaluate_split(&hole, &board);
        assert_eq!(h.name(), "Flush, ace high");
        assert!(h.cards.contains(&hole[0]) && h.cards.contains(&hole[1]));
    }

    #[test]
    #[should_panic]
    fn rejects_four_cards() {
        evaluate(&cards("Ah Ad Kc Qs"));
    }

    #[test]
    fn names_for_each_category() {
        let cases = [
            ("7h 7c 2d 9s Kc", "Pair of sevens"),
            ("Kh Kc 9d 9s 2c", "Two pair, kings and nines"),
            ("4h 4c 4d 9s Kc", "Three of a kind, fours"),
            ("5h 6c 7d 8s 9c", "Straight, nine high"),
            ("Qh Qc Qd Qs 2c", "Four of a kind, queens"),
            ("5h 6h 7h 8h 9h", "Straight flush, nine high"),
        ];
        for (hand, name) in cases {
            assert_eq!(evaluate(&cards(hand)).name(), name, "{hand}");
        }
    }
}
