use std::sync::OnceLock;

use rand::Rng;
use rand::seq::{IndexedRandom, SliceRandom};

use crate::{Card, Rank, Suit};

// Sklansky-Malmuth starting-hand groups, as revised. Index 0 is group 1.
const CHART: [&str; 8] = [
    "AA KK QQ JJ AKs",
    "TT AQs AJs KQs AKo",
    "99 ATs KJs QJs JTs AQo",
    "88 KTs QTs J9s T9s 98s AJo KQo",
    "77 A9s A8s A7s A6s A5s A4s A3s A2s Q9s T8s 97s 87s 76s KJo QJo JTo",
    "66 55 K9s J8s 86s 75s 54s ATo KTo QTo",
    "44 33 22 K8s K7s K6s K5s K4s K3s K2s Q8s T7s 64s 53s 43s J9o T9o 98o",
    "J7s 96s 85s 74s 42s 32s A9o K9o Q9o J8o T8o 87o 76o 65o 54o",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StartingHand {
    pub high: Rank,
    pub low: Rank,
    pub suited: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tier {
    Premium,
    Strong,
    Playable,
    Fold,
}

impl Tier {
    pub const ALL: [Tier; 4] = [Tier::Premium, Tier::Strong, Tier::Playable, Tier::Fold];

    pub fn label(self) -> &'static str {
        match self {
            Tier::Premium => "Premium",
            Tier::Strong => "Strong",
            Tier::Playable => "Playable",
            Tier::Fold => "Fold",
        }
    }
}

impl StartingHand {
    pub fn from_cards(a: Card, b: Card) -> StartingHand {
        assert_ne!(a, b, "a starting hand needs two different cards");
        StartingHand {
            high: a.rank.max(b.rank),
            low: a.rank.min(b.rank),
            suited: a.rank != b.rank && a.suit == b.suit,
        }
    }

    pub fn all() -> Vec<StartingHand> {
        let mut hands = Vec::with_capacity(169);
        for (i, &high) in Rank::ALL.iter().enumerate() {
            for &low in &Rank::ALL[..=i] {
                if high == low {
                    hands.push(StartingHand {
                        high,
                        low,
                        suited: false,
                    });
                } else {
                    for suited in [true, false] {
                        hands.push(StartingHand { high, low, suited });
                    }
                }
            }
        }
        hands
    }

    pub fn chart() -> [[StartingHand; 13]; 13] {
        let rank = |i: usize| Rank::ALL[12 - i];
        std::array::from_fn(|row| {
            std::array::from_fn(|col| StartingHand {
                high: rank(row.min(col)),
                low: rank(row.max(col)),
                suited: col > row,
            })
        })
    }

    pub fn notation(self) -> String {
        let mut s = String::with_capacity(3);
        s.push(self.high.char());
        s.push(self.low.char());
        if self.high != self.low {
            s.push(if self.suited { 's' } else { 'o' });
        }
        s
    }

    pub fn sklansky_group(self) -> Option<u8> {
        let notation = self.notation();
        CHART
            .iter()
            .position(|group| group.split_whitespace().any(|h| h == notation))
            .map(|i| i as u8 + 1)
    }

    pub fn tier(self) -> Tier {
        match self.sklansky_group() {
            Some(1 | 2) => Tier::Premium,
            Some(3 | 4) => Tier::Strong,
            Some(5 | 6) => Tier::Playable,
            _ => Tier::Fold,
        }
    }
}

fn hands_in(tier: Tier) -> &'static [StartingHand] {
    static BY_TIER: OnceLock<[Vec<StartingHand>; 4]> = OnceLock::new();
    let by_tier = BY_TIER.get_or_init(|| {
        Tier::ALL.map(|t| {
            StartingHand::all()
                .into_iter()
                .filter(|h| h.tier() == t)
                .collect()
        })
    });
    &by_tier[tier as usize]
}

pub fn deal_balanced<R: Rng + ?Sized>(rng: &mut R) -> (StartingHand, [Card; 2]) {
    let tier = *Tier::ALL.choose(rng).expect("tiers");
    let hand = *hands_in(tier).choose(rng).expect("every tier has hands");

    let mut suits = Suit::ALL;
    suits.shuffle(rng);
    let second = if hand.suited { suits[0] } else { suits[1] };
    let mut cards = [
        Card {
            rank: hand.high,
            suit: suits[0],
        },
        Card {
            rank: hand.low,
            suit: second,
        },
    ];
    cards.shuffle(rng);
    (hand, cards)
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::test_util::cards;

    fn sh(s: &str) -> StartingHand {
        let c = cards(s);
        StartingHand::from_cards(c[0], c[1])
    }

    #[test]
    fn chart_layout() {
        let chart = StartingHand::chart();
        let at = |r: usize, c: usize| chart[r][c].notation();
        assert_eq!(at(0, 0), "AA");
        assert_eq!(at(0, 1), "AKs");
        assert_eq!(at(1, 0), "AKo");
        assert_eq!(at(12, 12), "22");
        assert_eq!(at(0, 12), "A2s");
        assert_eq!(at(12, 0), "A2o");
        assert_eq!(at(4, 6), "T8s");
        let mut seen: Vec<String> = chart.iter().flatten().map(|h| h.notation()).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 169);
    }

    #[test]
    fn order_independent() {
        assert_eq!(sh("As Ks"), sh("Ks As"));
    }

    #[test]
    fn notation_forms() {
        assert_eq!(sh("As Ks").notation(), "AKs");
        assert_eq!(sh("9d Th").notation(), "T9o");
        assert_eq!(sh("7c 7d").notation(), "77");
    }

    #[test]
    fn pairs_are_never_suited() {
        assert!(
            StartingHand::all()
                .iter()
                .filter(|h| h.high == h.low)
                .all(|h| !h.suited)
        );
    }

    #[test]
    fn there_are_169() {
        let all = StartingHand::all();
        assert_eq!(all.len(), 169);
        assert_eq!(all.iter().collect::<HashSet<_>>().len(), 169);
    }

    #[test]
    fn group_sizes() {
        let mut n = [0; 9];
        for h in StartingHand::all() {
            if let Some(g) = h.sklansky_group() {
                n[g as usize] += 1;
            }
        }
        assert_eq!(&n[1..], &[5, 5, 6, 8, 17, 10, 18, 15]);
    }

    #[test]
    fn tiers() {
        assert_eq!(sh("Kh Jh").tier(), Tier::Strong);
        assert_eq!(sh("Ah Ad").tier(), Tier::Premium);
        assert_eq!(sh("7c 2d").tier(), Tier::Fold);
        assert_eq!(sh("5s 5d").tier(), Tier::Playable);
    }

    #[test]
    fn balanced_deal_hits_every_tier_evenly() {
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        let mut n = HashMap::new();
        for _ in 0..40_000 {
            *n.entry(deal_balanced(&mut rng).0.tier()).or_insert(0) += 1;
        }
        for t in Tier::ALL {
            let c = n[&t];
            assert!((9_000..11_000).contains(&c), "{t:?} {c}");
        }
    }

    #[test]
    fn balanced_deal_cards_match_hand() {
        let mut rng = ChaCha8Rng::seed_from_u64(4);
        for _ in 0..1000 {
            let (h, [a, b]) = deal_balanced(&mut rng);
            assert_ne!(a, b);
            assert_eq!(StartingHand::from_cards(a, b), h);
        }
    }
}
