# FOM-276 poker-core Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The pure poker logic both drills and the server share: cards, dealing, a 5-of-7 hand evaluator with readable names, and the starting-hand chart.

**Architecture:** One library crate, `crates/poker-core`, no I/O, no global state. Randomness comes from the caller through `rand::Rng`, so the client, the server and the tests each pick their own RNG. Modules: `card`, `deck`, `hand`, `starting`.

**Tech Stack:** Rust 2024 (toolchain 1.100.1), `rand` 0.9 (no default features, `alloc` only), `rand_chacha` for tests.

**Spec:** `docs/superpowers/specs/2026-12-01-knowwhentoholdem-design.md`

## Global Constraints

- Answer categories, in order: High card, Pair, Two pair, Three of a kind, Straight, Flush, Full house, Four of a kind, Straight flush. Royal flush is a straight flush; only its name differs.
- The correct answer is the best 5-card hand from all cards available, standard poker rules. A hand made entirely by the board counts.
- Tiers: Premium = Sklansky-Malmuth groups 1-2, Strong = 3-4, Playable = 5-6, Fold = 7-8 and unranked.
- Balanced dealing: pick a tier uniformly, then a hand uniformly from that tier.
- `cargo build -p poker-core --target wasm32-unknown-unknown` must keep passing. No `std::time`, no OS randomness inside the crate.
- No dependency on the client or server crates.

## Review Focus

1. A 7-card hand holding two three-of-a-kinds must be a full house, not trips.
2. Three pairs in 7 cards must be two pair using the two highest pairs and the best remaining kicker.
3. A-2-3-4-5 is a straight with five high, not ace high. A-K-Q-J-T suited is named "Royal flush".
4. A flush and a straight in the same 7 cards must give the flush, unless the straight is itself a straight flush.
5. `StartingHand` must be the same for (A♠, K♠) and (K♠, A♠), and a pair can never be suited.

---

### Task 1: Cards

**Files:**
- Create: `crates/poker-core/src/card.rs`
- Modify: `crates/poker-core/src/lib.rs` (module list and re-exports only)
- Modify: `crates/poker-core/Cargo.toml` (add `rand = { version = "0.9", default-features = false, features = ["alloc"] }`, dev `rand_chacha = "0.9"`)

**Interfaces:**
- Produces:
  - `enum Rank { Two = 2, …, Ten = 10, Jack, Queen, King, Ace = 14 }`, `Copy + Ord + Hash + Debug`. `Rank::ALL: [Rank; 13]` ascending. `fn char(self) -> char` (`'2'..'9'`, `'T','J','Q','K','A'`). `fn name(self) -> &'static str` ("two" … "ace"). `fn plural(self) -> &'static str` ("twos", "sixes", "aces").
  - `enum Suit { Clubs, Diamonds, Hearts, Spades }`, `Copy + Eq + Hash + Debug`. `Suit::ALL`. `fn char(self) -> char` (`'c','d','h','s'`). `fn symbol(self) -> char` (`'♣','♦','♥','♠'`). `fn is_red(self) -> bool`.
  - `struct Card { pub rank: Rank, pub suit: Suit }`, `Copy + Eq + Hash + Debug`. `Display` writes `"As"`. `FromStr` parses `"As"`, `"Td"`, `"9c"`; error type `ParseCardError`.
  - Test helper used by later tasks: `fn cards(s: &str) -> Vec<Card>` in `crates/poker-core/src/test_util.rs`, `#[cfg(test)]`, splitting on whitespace.

- [ ] **Step 1: Write the failing tests** in `card.rs`:

```rust
#[test] fn parses_and_displays() { assert_eq!("As".parse::<Card>().unwrap().to_string(), "As"); }
#[test] fn parses_ten() { assert_eq!("Td".parse::<Card>().unwrap(), Card { rank: Rank::Ten, suit: Suit::Diamonds }); }
#[test] fn rejects_bad_input() { for s in ["", "A", "1s", "Ax", "Ass"] { assert!(s.parse::<Card>().is_err(), "{s}"); } }
#[test] fn ranks_order_ace_high() { assert!(Rank::Ace > Rank::King && Rank::Two < Rank::Three); }
#[test] fn plural_names() { assert_eq!(Rank::Six.plural(), "sixes"); assert_eq!(Rank::Ace.plural(), "aces"); }
#[test] fn red_suits() { assert!(Suit::Hearts.is_red() && Suit::Diamonds.is_red() && !Suit::Spades.is_red()); }
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p poker-core card::` → does not compile, `Card` undefined.
- [ ] **Step 3: Implement** the types above.
- [ ] **Step 4: Run, expect PASS** — `cargo test -p poker-core card::`.
- [ ] **Step 5: Commit** — `feat(FOM-276): add card, rank and suit types`.

### Task 2: Hand evaluator

**Files:**
- Create: `crates/poker-core/src/hand.rs`
- Create: `crates/poker-core/tests/five_card_counts.rs`

**Interfaces:**
- Consumes: `Card`, `Rank`, `Suit` from Task 1.
- Produces:
  - `enum Category { HighCard, Pair, TwoPair, ThreeOfAKind, Straight, Flush, FullHouse, FourOfAKind, StraightFlush }`, `Copy + Ord + Eq + Hash + Debug`, declared low to high so `Ord` is hand order. `Category::ALL`. `fn label(self) -> &'static str` ("High card", "Pair", "Two pair", "Three of a kind", "Straight", "Flush", "Full house", "Four of a kind", "Straight flush").
  - `struct Hand { pub category: Category, pub ranks: [Rank; 5], pub cards: [Card; 5] }`. `ranks` is the tiebreak order (group ranks first by size then rank, then kickers; a wheel's ranks are `5,4,3,2,A`). `cards` is the 5 cards that play, in the same order. `Ord` compares `(category, ranks)`.
  - `fn evaluate(cards: &[Card]) -> Hand`. Panics unless `5 <= cards.len() <= 7`.
  - `impl Hand { fn name(&self) -> String }`.

Approach: try all 5-card subsets (at most 21) and keep the max. Speed is not a concern at this size.

Names, exact copy:

| Hand | `name()` |
| --- | --- |
| High card A | `Ace high` |
| Pair of 7s | `Pair of sevens` |
| Two pair K and 9 | `Two pair, kings and nines` |
| Trips 4s | `Three of a kind, fours` |
| Straight to 9 | `Straight, nine high` |
| Wheel | `Straight, five high` |
| Flush, A top | `Flush, ace high` |
| Full house K over 9 | `Full house, kings full of nines` |
| Quads Q | `Four of a kind, queens` |
| Straight flush to 9 | `Straight flush, nine high` |
| A-K-Q-J-T suited | `Royal flush` |

- [ ] **Step 1: Write the failing tests** in `hand.rs` (use `test_util::cards`):

```rust
#[test] fn two_trips_is_full_house() { let h = evaluate(&cards("Ks Kd Kh 9c 9d 9s 2c")); assert_eq!(h.category, Category::FullHouse); assert_eq!(h.name(), "Full house, kings full of nines"); }
#[test] fn three_pairs_keeps_best_two_and_kicker() { let h = evaluate(&cards("Ks Kd 9c 9d 4h 4s Ac")); assert_eq!(h.category, Category::TwoPair); assert_eq!(h.ranks, [Rank::King, Rank::King, Rank::Nine, Rank::Nine, Rank::Ace]); }
#[test] fn wheel_is_five_high() { let h = evaluate(&cards("Ah 2c 3d 4s 5h 9c Kd")); assert_eq!(h.category, Category::Straight); assert_eq!(h.name(), "Straight, five high"); }
#[test] fn flush_beats_straight() { assert_eq!(evaluate(&cards("2h 6h 9h Jh 7c 8d Th")).category, Category::Flush); }
#[test] fn straight_flush_beats_flush() { assert_eq!(evaluate(&cards("5h 6h 7h 8h 9h Ah 2h")).category, Category::StraightFlush); }
#[test] fn royal_flush_name() { assert_eq!(evaluate(&cards("As Ks Qs Js Ts 2d 3c")).name(), "Royal flush"); }
#[test] fn board_only_pair_counts() { assert_eq!(evaluate(&cards("2c 7d 9s 9h Kc Jd 4s")).name(), "Pair of nines"); }
#[test] fn high_card_name() { assert_eq!(evaluate(&cards("Ah 7c 4d 9s Jd 2c 3h")).name(), "Ace high"); }
#[test] fn cards_that_play_are_the_flush() { let h = evaluate(&cards("As 7s Ks 9s Kd 4s 2h")); assert_eq!(h.name(), "Flush, ace high"); assert!(h.cards.iter().all(|c| c.suit == Suit::Spades)); }
#[test] fn ordering_matches_poker() { assert!(evaluate(&cards("Ah Ad Kc Qs 2d")) > evaluate(&cards("Kh Kd Ac Qs Jd"))); }
#[test] #[should_panic] fn rejects_four_cards() { evaluate(&cards("Ah Ad Kc Qs")); }
```

and in `tests/five_card_counts.rs`, iterating all 2,598,960 five-card hands from a full deck:

```rust
let expected = [
    (Category::HighCard, 1_302_540), (Category::Pair, 1_098_240), (Category::TwoPair, 123_552),
    (Category::ThreeOfAKind, 54_912), (Category::Straight, 10_200), (Category::Flush, 5_108),
    (Category::FullHouse, 3_744), (Category::FourOfAKind, 624), (Category::StraightFlush, 40),
];
```

- [ ] **Step 2: Run, expect FAIL** — `cargo test -p poker-core` → `evaluate` undefined.
- [ ] **Step 3: Implement** `evaluate`, `Hand`, `Category`, `name()`.
- [ ] **Step 4: Run, expect PASS** — `cargo test -p poker-core --release` (the counts test walks 2.6M hands; release keeps it to seconds).
- [ ] **Step 5: Commit** — `feat(FOM-276): add 5-of-7 hand evaluator with hand names`.

### Task 3: Deck and dealing

**Files:**
- Create: `crates/poker-core/src/deck.rs`

**Interfaces:**
- Consumes: `Card` (Task 1).
- Produces:
  - `fn full_deck() -> [Card; 52]`.
  - `struct Deal { pub hole: [Card; 2], pub board: [Card; 5] }`.
  - `fn deal<R: rand::Rng + ?Sized>(rng: &mut R) -> Deal` — 7 distinct cards, uniform.

- [ ] **Step 1: Write the failing tests:**

```rust
#[test] fn deck_has_52_distinct() { let d = full_deck(); assert_eq!(d.iter().collect::<HashSet<_>>().len(), 52); }
#[test] fn deal_has_7_distinct() { let mut rng = ChaCha8Rng::seed_from_u64(1); for _ in 0..1000 { let d = deal(&mut rng); let all: HashSet<_> = d.hole.iter().chain(&d.board).collect(); assert_eq!(all.len(), 7); } }
#[test] fn deal_is_seeded() { let a = deal(&mut ChaCha8Rng::seed_from_u64(7)); let b = deal(&mut ChaCha8Rng::seed_from_u64(7)); assert_eq!((a.hole, a.board), (b.hole, b.board)); }
```

- [ ] **Step 2: Run, expect FAIL.** — `cargo test -p poker-core deck::`
- [ ] **Step 3: Implement** with `rand::seq::SliceRandom::partial_shuffle` or `choose_multiple`.
- [ ] **Step 4: Run, expect PASS.**
- [ ] **Step 5: Commit** — `feat(FOM-276): add deck and dealing`.

### Task 4: Starting hands

**Files:**
- Create: `crates/poker-core/src/starting.rs`

**Interfaces:**
- Consumes: `Card`, `Rank`, `Suit` (Task 1), `rand::Rng`.
- Produces:
  - `struct StartingHand { pub high: Rank, pub low: Rank, pub suited: bool }`, `Copy + Eq + Hash + Debug`. Invariant: `high >= low`; `suited` is false when `high == low`.
  - `StartingHand::from_cards(a: Card, b: Card) -> StartingHand`. Panics if `a == b`.
  - `StartingHand::all() -> Vec<StartingHand>` — the 169.
  - `fn notation(self) -> String` — `"AKs"`, `"T9o"`, `"77"`.
  - `fn sklansky_group(self) -> Option<u8>` — 1..=8, `None` when unranked.
  - `enum Tier { Premium, Strong, Playable, Fold }`, `Tier::ALL`, `fn label(self) -> &'static str`.
  - `fn tier(self) -> Tier`.
  - `fn deal_balanced<R: rand::Rng + ?Sized>(rng: &mut R) -> (StartingHand, [Card; 2])` — tier uniformly, hand uniformly within it, then suits at random consistent with `suited`.

The chart, exact data (Sklansky-Malmuth, as revised; `s` suited, `o` offsuit):

| Group | Hands |
| --- | --- |
| 1 | AA KK QQ JJ AKs |
| 2 | TT AQs AJs KQs AKo |
| 3 | 99 ATs KJs QJs JTs AQo |
| 4 | 88 KTs QTs J9s T9s 98s AJo KQo |
| 5 | 77 A9s A8s A7s A6s A5s A4s A3s A2s Q9s T8s 97s 87s 76s KJo QJo JTo |
| 6 | 66 55 K9s J8s 86s 75s 54s ATo KTo QTo |
| 7 | 44 33 22 K8s K7s K6s K5s K4s K3s K2s Q8s T7s 64s 53s 43s J9o T9o 98o |
| 8 | J7s 96s 85s 74s 42s 32s A9o K9o Q9o J8o T8o 87o 76o 65o 54o |

- [ ] **Step 1: Write the failing tests:**

```rust
#[test] fn order_independent() { let a: Card = "As".parse().unwrap(); let k: Card = "Ks".parse().unwrap(); assert_eq!(StartingHand::from_cards(a, k), StartingHand::from_cards(k, a)); }
#[test] fn notation_forms() { assert_eq!(sh("As Ks").notation(), "AKs"); assert_eq!(sh("9d Th").notation(), "T9o"); assert_eq!(sh("7c 7d").notation(), "77"); }
#[test] fn pairs_are_never_suited() { assert!(StartingHand::all().iter().filter(|h| h.high == h.low).all(|h| !h.suited)); }
#[test] fn there_are_169() { assert_eq!(StartingHand::all().len(), 169); assert_eq!(StartingHand::all().iter().collect::<HashSet<_>>().len(), 169); }
#[test] fn group_sizes() { let mut n = [0; 9]; for h in StartingHand::all() { if let Some(g) = h.sklansky_group() { n[g as usize] += 1; } } assert_eq!(&n[1..], &[5, 5, 6, 8, 17, 10, 18, 15]); }
#[test] fn tiers() { assert_eq!(sh("Kh Jh").tier(), Tier::Strong); assert_eq!(sh("Ah Ad").tier(), Tier::Premium); assert_eq!(sh("7c 2d").tier(), Tier::Fold); assert_eq!(sh("5s 5d").tier(), Tier::Playable); }
#[test] fn balanced_deal_hits_every_tier_evenly() { let mut rng = ChaCha8Rng::seed_from_u64(3); let mut n = HashMap::new(); for _ in 0..40_000 { *n.entry(deal_balanced(&mut rng).0.tier()).or_insert(0) += 1; } for t in Tier::ALL { let c = n[&t]; assert!((9_000..11_000).contains(&c), "{t:?} {c}"); } }
#[test] fn balanced_deal_cards_match_hand() { let mut rng = ChaCha8Rng::seed_from_u64(4); for _ in 0..1000 { let (h, [a, b]) = deal_balanced(&mut rng); assert_ne!(a, b); assert_eq!(StartingHand::from_cards(a, b), h); } }
```

where `sh` parses two cards with `test_util::cards`.

- [ ] **Step 2: Run, expect FAIL.** — `cargo test -p poker-core starting::`
- [ ] **Step 3: Implement.** Keep the chart as one `const` table of notation strings per group, parsed once into a lookup.
- [ ] **Step 4: Run, expect PASS**, then the whole crate: `cargo test -p poker-core --release && cargo clippy -p poker-core -- -D warnings && cargo build -p poker-core --target wasm32-unknown-unknown`.
- [ ] **Step 5: Commit** — `feat(FOM-276): add starting-hand chart, tiers and balanced dealing`.
