use std::fmt;

// card lib
use bevy::prelude::*;
use rand::{seq::SliceRandom, thread_rng};
use itertools::Itertools;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suits {
    Hearts,
    Diamonds,
    Spades,
    Clubs
}

impl fmt::Display for Suits {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ranks {
    Ace,
    Two,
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
}

impl fmt::Display for Ranks {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}


#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct CardValue (
    Suits,
    Ranks,
);

impl fmt::Display for CardValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} of {}", self.1, self.0)
    }
}

#[derive(Component, Clone, PartialEq, Eq, Debug, Default)]
pub struct Cards(pub Vec<CardValue>);

impl fmt::Display for Cards {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let output = self.0.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
        write!(f, "{}", output)
    }
}

impl Cards {
    pub fn new() -> Self 
    {
        Self(vec![])
    }

    pub fn standard_deck() -> Self
    {
        use Ranks::*;
        use Suits::*;
        Self(vec![
            // Clubs
            CardValue(Clubs, Ace),
            CardValue(Clubs, Two),
            CardValue(Clubs, Three),
            CardValue(Clubs, Four),
            CardValue(Clubs, Five),
            CardValue(Clubs, Six),
            CardValue(Clubs, Seven),
            CardValue(Clubs, Eight),
            CardValue(Clubs, Nine),
            CardValue(Clubs, Ten),
            CardValue(Clubs, Jack),
            CardValue(Clubs, Queen),
            CardValue(Clubs, King),
            // Spades
            CardValue(Spades, Ace),
            CardValue(Spades, Two),
            CardValue(Spades, Three),
            CardValue(Spades, Four),
            CardValue(Spades, Five),
            CardValue(Spades, Six),
            CardValue(Spades, Seven),
            CardValue(Spades, Eight),
            CardValue(Spades, Nine),
            CardValue(Spades, Ten),
            CardValue(Spades, Jack),
            CardValue(Spades, Queen),
            CardValue(Spades, King),
            // Diamonds
            CardValue(Diamonds, Ace),
            CardValue(Diamonds, Two),
            CardValue(Diamonds, Three),
            CardValue(Diamonds, Four),
            CardValue(Diamonds, Five),
            CardValue(Diamonds, Six),
            CardValue(Diamonds, Seven),
            CardValue(Diamonds, Eight),
            CardValue(Diamonds, Nine),
            CardValue(Diamonds, Ten),
            CardValue(Diamonds, Jack),
            CardValue(Diamonds, Queen),
            CardValue(Diamonds, King),
            // Hearts
            CardValue(Hearts, Ace),
            CardValue(Hearts, Two),
            CardValue(Hearts, Three),
            CardValue(Hearts, Four),
            CardValue(Hearts, Five),
            CardValue(Hearts, Six),
            CardValue(Hearts, Seven),
            CardValue(Hearts, Eight),
            CardValue(Hearts, Nine),
            CardValue(Hearts, Ten),
            CardValue(Hearts, Jack),
            CardValue(Hearts, Queen),
            CardValue(Hearts, King),
        ])
    }

    pub fn shuffle(self) -> Self
    {
        let mut new_cards = self.clone();
        new_cards.0.shuffle(&mut thread_rng());
        new_cards
    }

    pub fn combine(self, other: Self) -> Self
    {
        self.0.iter().cloned().chain(other.0.iter().cloned()).collect()
    }

    pub fn deal(mut self, count: usize) -> (Self, Self) {
        (Cards(self.0.drain(0..count).collect()), self)
    }
}

impl FromIterator<CardValue> for Cards {
    fn from_iter<T: IntoIterator<Item = CardValue>>(iter: T) -> Self {
        Cards(iter.into_iter().collect())
    }
}