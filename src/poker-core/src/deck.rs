use rand::Rng;
use rand::seq::SliceRandom;

use crate::{Card, Rank, Suit};

#[derive(Clone, Copy, Debug)]
pub struct Deal {
    pub hole: [Card; 2],
    pub board: [Card; 5],
}

pub fn full_deck() -> [Card; 52] {
    std::array::from_fn(|i| Card {
        rank: Rank::ALL[i % 13],
        suit: Suit::ALL[i / 13],
    })
}

pub fn deal<R: Rng + ?Sized>(rng: &mut R) -> Deal {
    let mut deck = full_deck();
    let (picked, _) = deck.partial_shuffle(rng, 7);
    Deal {
        hole: [picked[0], picked[1]],
        board: [picked[2], picked[3], picked[4], picked[5], picked[6]],
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;

    #[test]
    fn deck_has_52_distinct() {
        assert_eq!(full_deck().iter().collect::<HashSet<_>>().len(), 52);
    }

    #[test]
    fn deal_has_7_distinct() {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        for _ in 0..1000 {
            let d = deal(&mut rng);
            let all: HashSet<_> = d.hole.iter().chain(&d.board).collect();
            assert_eq!(all.len(), 7);
        }
    }

    #[test]
    fn deal_is_seeded() {
        let a = deal(&mut ChaCha8Rng::seed_from_u64(7));
        let b = deal(&mut ChaCha8Rng::seed_from_u64(7));
        assert_eq!((a.hole, a.board), (b.hole, b.board));
    }
}
