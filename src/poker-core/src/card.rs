use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    Two = 2,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

impl Rank {
    pub const ALL: [Rank; 13] = [
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
    ];

    pub fn char(self) -> char {
        b"23456789TJQKA"[self as usize - 2] as char
    }

    pub fn name(self) -> &'static str {
        [
            "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack",
            "queen", "king", "ace",
        ][self as usize - 2]
    }

    pub fn plural(self) -> &'static str {
        [
            "twos", "threes", "fours", "fives", "sixes", "sevens", "eights", "nines", "tens",
            "jacks", "queens", "kings", "aces",
        ][self as usize - 2]
    }

    fn from_char(c: char) -> Option<Rank> {
        Rank::ALL.into_iter().find(|r| r.char() == c)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

    pub fn char(self) -> char {
        ['c', 'd', 'h', 's'][self as usize]
    }

    pub fn symbol(self) -> char {
        ['♣', '♦', '♥', '♠'][self as usize]
    }

    pub fn is_red(self) -> bool {
        matches!(self, Suit::Diamonds | Suit::Hearts)
    }

    fn from_char(c: char) -> Option<Suit> {
        Suit::ALL.into_iter().find(|s| s.char() == c)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank.char(), self.suit.char())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseCardError(String);

impl fmt::Display for ParseCardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a card: {:?}", self.0)
    }
}

impl std::error::Error for ParseCardError {}

impl FromStr for Card {
    type Err = ParseCardError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ParseCardError(s.to_owned());
        let mut chars = s.chars();
        let (Some(r), Some(u), None) = (chars.next(), chars.next(), chars.next()) else {
            return Err(err());
        };
        Ok(Card {
            rank: Rank::from_char(r).ok_or_else(err)?,
            suit: Suit::from_char(u).ok_or_else(err)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_displays() {
        assert_eq!("As".parse::<Card>().unwrap().to_string(), "As");
    }

    #[test]
    fn parses_ten() {
        assert_eq!(
            "Td".parse::<Card>().unwrap(),
            Card {
                rank: Rank::Ten,
                suit: Suit::Diamonds
            }
        );
    }

    #[test]
    fn rejects_bad_input() {
        for s in ["", "A", "1s", "Ax", "Ass"] {
            assert!(s.parse::<Card>().is_err(), "{s}");
        }
    }

    #[test]
    fn ranks_order_ace_high() {
        assert!(Rank::Ace > Rank::King && Rank::Two < Rank::Three);
    }

    #[test]
    fn plural_names() {
        assert_eq!(Rank::Six.plural(), "sixes");
        assert_eq!(Rank::Ace.plural(), "aces");
    }

    #[test]
    fn red_suits() {
        assert!(Suit::Hearts.is_red() && Suit::Diamonds.is_red() && !Suit::Spades.is_red());
    }
}
