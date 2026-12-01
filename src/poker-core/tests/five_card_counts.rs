use std::collections::HashMap;

use poker_core::{Card, Category, Rank, Suit, evaluate};

#[test]
fn every_five_card_hand_matches_known_counts() {
    let deck: Vec<Card> = Suit::ALL
        .into_iter()
        .flat_map(|suit| Rank::ALL.into_iter().map(move |rank| Card { rank, suit }))
        .collect();
    let mut counts: HashMap<Category, u32> = HashMap::new();
    for a in 0..52 {
        for b in a + 1..52 {
            for c in b + 1..52 {
                for d in c + 1..52 {
                    for e in d + 1..52 {
                        let hand = [deck[a], deck[b], deck[c], deck[d], deck[e]];
                        *counts.entry(evaluate(&hand).category).or_default() += 1;
                    }
                }
            }
        }
    }
    let expected = [
        (Category::HighCard, 1_302_540),
        (Category::Pair, 1_098_240),
        (Category::TwoPair, 123_552),
        (Category::ThreeOfAKind, 54_912),
        (Category::Straight, 10_200),
        (Category::Flush, 5_108),
        (Category::FullHouse, 3_744),
        (Category::FourOfAKind, 624),
        (Category::StraightFlush, 40),
    ];
    for (category, n) in expected {
        assert_eq!(
            counts.get(&category).copied().unwrap_or(0),
            n,
            "{category:?}"
        );
    }
}
