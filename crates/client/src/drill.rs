use poker_core::{
    Card, Category, Deal, Hand, StartingHand, Tier, deal, deal_balanced, evaluate_split,
};
use rand::Rng;

use crate::stats::{Answer, Stats};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Street {
    Preflop,
    Flop,
    Turn,
    River,
}

impl Street {
    pub fn board_len(self) -> usize {
        match self {
            Street::Preflop => 0,
            Street::Flop => 3,
            Street::Turn => 4,
            Street::River => 5,
        }
    }

    pub fn next(self) -> Option<Street> {
        match self {
            Street::Preflop => Some(Street::Flop),
            Street::Flop => Some(Street::Turn),
            Street::Turn => Some(Street::River),
            Street::River => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ReadFeedback {
    pub right: bool,
    pub picked: Category,
    pub hand: Hand,
    pub ms: f64,
}

#[derive(Clone, Debug)]
pub struct ReadDrill {
    pub deal: Deal,
    pub street: Street,
    pub feedback: Option<ReadFeedback>,
    pub stats: Stats<Category>,
    shown_at: Option<f64>,
}

impl ReadDrill {
    pub fn new<R: Rng + ?Sized>(rng: &mut R) -> ReadDrill {
        ReadDrill {
            deal: deal(rng),
            street: Street::Preflop,
            feedback: None,
            stats: Stats::default(),
            shown_at: None,
        }
    }

    pub fn visible_board(&self) -> &[Card] {
        &self.deal.board[..self.street.board_len()]
    }

    fn open(&self) -> bool {
        self.street != Street::Preflop && self.feedback.is_none()
    }

    pub fn shown(&mut self, now_ms: f64) {
        if self.open() && self.shown_at.is_none() {
            self.shown_at = Some(now_ms);
        }
    }

    pub fn answer(&mut self, picked: Category, now_ms: f64) -> bool {
        let Some(shown_at) = self.shown_at.filter(|_| self.open()) else {
            return false;
        };
        let hand = evaluate_split(&self.deal.hole, self.visible_board());
        let ms = now_ms - shown_at;
        let answer = Answer {
            picked,
            correct: hand.category,
            ms,
        };
        self.stats.record(answer);
        self.feedback = Some(ReadFeedback {
            right: answer.right(),
            picked,
            hand,
            ms,
        });
        true
    }

    pub fn advance<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        if self.open() {
            return;
        }
        match self.street.next() {
            Some(next) => self.street = next,
            None => {
                self.deal = deal(rng);
                self.street = Street::Preflop;
            }
        }
        self.feedback = None;
        self.shown_at = None;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StartFeedback {
    pub right: bool,
    pub picked: Tier,
    pub correct: Tier,
    pub ms: f64,
}

#[derive(Clone, Debug)]
pub struct StartDrill {
    pub hand: StartingHand,
    pub cards: [Card; 2],
    pub feedback: Option<StartFeedback>,
    pub stats: Stats<Tier>,
    shown_at: Option<f64>,
}

impl StartDrill {
    pub fn new<R: Rng + ?Sized>(rng: &mut R) -> StartDrill {
        let (hand, cards) = deal_balanced(rng);
        StartDrill {
            hand,
            cards,
            feedback: None,
            stats: Stats::default(),
            shown_at: None,
        }
    }

    pub fn shown(&mut self, now_ms: f64) {
        if self.feedback.is_none() && self.shown_at.is_none() {
            self.shown_at = Some(now_ms);
        }
    }

    pub fn answer(&mut self, picked: Tier, now_ms: f64) -> bool {
        let Some(shown_at) = self.shown_at.filter(|_| self.feedback.is_none()) else {
            return false;
        };
        let correct = self.hand.tier();
        let ms = now_ms - shown_at;
        let answer = Answer {
            picked,
            correct,
            ms,
        };
        self.stats.record(answer);
        self.feedback = Some(StartFeedback {
            right: answer.right(),
            picked,
            correct,
            ms,
        });
        true
    }

    pub fn advance<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        if self.feedback.is_none() {
            return;
        }
        let (hand, cards) = deal_balanced(rng);
        self.hand = hand;
        self.cards = cards;
        self.feedback = None;
        self.shown_at = None;
    }
}

pub fn start_feedback_text(hand: StartingHand, fb: &StartFeedback) -> String {
    let verdict = if fb.right { "Right" } else { "Wrong" };
    let group = match hand.sklansky_group() {
        Some(g) => format!("group {g}"),
        None => "unranked".to_owned(),
    };
    format!(
        "{verdict}: {} is {} ({group})",
        hand.notation(),
        fb.correct.label()
    )
}

#[cfg(test)]
mod tests {
    use poker_core::{Card, Category, Deal, StartingHand, Tier};
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    fn rng() -> SmallRng {
        SmallRng::seed_from_u64(9)
    }

    fn cards(s: &str) -> Vec<Card> {
        s.split_whitespace().map(|c| c.parse().unwrap()).collect()
    }

    fn read_with(hole: &str, board: &str) -> ReadDrill {
        let mut d = ReadDrill::new(&mut rng());
        let h = cards(hole);
        let b = cards(board);
        d.deal = Deal {
            hole: [h[0], h[1]],
            board: [b[0], b[1], b[2], b[3], b[4]],
        };
        d
    }

    fn sh(s: &str) -> StartingHand {
        let c = cards(s);
        StartingHand::from_cards(c[0], c[1])
    }

    #[test]
    fn preflop_takes_no_answer() {
        let mut d = read_with("Ah Kd", "2c 7d 9s Jh 3c");
        d.shown(0.);
        assert!(!d.answer(Category::HighCard, 10.));
        assert_eq!(d.stats.total(), 0);
    }

    #[test]
    fn flop_judges_five_cards() {
        let mut d = read_with("9h Kd", "9c 7d 2s Kh 3c");
        d.advance(&mut rng());
        d.shown(1000.);
        assert!(d.answer(Category::Pair, 1400.));
        let fb = d.feedback.unwrap();
        assert!(fb.right);
        assert_eq!(fb.hand.name(), "Pair of nines");
        assert_eq!(fb.ms, 400.);
    }

    #[test]
    fn turn_does_not_see_the_river() {
        let mut d = read_with("9h Kd", "9c 7d 2s Qh Kc");
        d.advance(&mut rng());
        d.shown(0.);
        d.answer(Category::Pair, 1.);
        d.advance(&mut rng());
        d.shown(2.);
        d.answer(Category::Pair, 3.);
        assert_eq!(d.feedback.unwrap().hand.name(), "Pair of nines");
    }

    #[test]
    fn second_answer_while_feedback_is_ignored() {
        let mut d = read_with("9h Kd", "9c 7d 2s Qh Kc");
        d.advance(&mut rng());
        d.shown(0.);
        d.answer(Category::Pair, 1.);
        assert!(!d.answer(Category::Flush, 2.));
        assert_eq!(d.stats.total(), 1);
    }

    #[test]
    fn answer_before_shown_is_ignored() {
        let mut d = read_with("9h Kd", "9c 7d 2s Qh Kc");
        d.advance(&mut rng());
        assert!(!d.answer(Category::Pair, 1.));
    }

    #[test]
    fn river_feedback_then_new_deal() {
        let mut d = read_with("9h Kd", "9c 7d 2s Qh Kc");
        let mut r = rng();
        for _ in 0..3 {
            d.advance(&mut r);
            d.shown(0.);
            d.answer(Category::Pair, 1.);
        }
        assert_eq!(d.street, Street::River);
        d.advance(&mut r);
        assert_eq!(d.street, Street::Preflop);
        assert!(d.feedback.is_none());
        assert_eq!(d.stats.total(), 3);
    }

    #[test]
    fn start_drill_feedback_text() {
        let fb = StartFeedback {
            right: false,
            picked: Tier::Fold,
            correct: Tier::Strong,
            ms: 2100.,
        };
        assert_eq!(
            start_feedback_text(sh("Kh Jh"), &fb),
            "Wrong: KJs is Strong (group 3)"
        );
    }

    #[test]
    fn start_drill_unranked_text() {
        let fb = StartFeedback {
            right: true,
            picked: Tier::Fold,
            correct: Tier::Fold,
            ms: 1.,
        };
        assert_eq!(
            start_feedback_text(sh("7c 2d"), &fb),
            "Right: 72o is Fold (unranked)"
        );
    }

    #[test]
    fn start_drill_one_answer_per_hand() {
        let mut d = StartDrill::new(&mut rng());
        d.shown(0.);
        assert!(d.answer(Tier::Fold, 5.));
        assert!(!d.answer(Tier::Strong, 6.));
        d.advance(&mut rng());
        assert!(d.feedback.is_none());
    }
}
