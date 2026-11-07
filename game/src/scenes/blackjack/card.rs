use agb::display::object::{Sprite, Tag};
use agb::rng::RandomNumberGenerator;
use arrayvec::ArrayVec;
use resources::sprites_blackjack;

#[repr(u8)]
#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
pub enum Suit {
    Heart = 0b00,
    Spade = 0b01,
    Diamond = 0b10,
    Club = 0b11,
}

impl Suit {
    fn tag(self) -> &'static Tag {
        match self {
            Suit::Heart => &sprites_blackjack::BJ_HEART,
            Suit::Spade => &sprites_blackjack::BJ_SPADE,
            Suit::Diamond => &sprites_blackjack::BJ_DIAMOND,
            Suit::Club => &sprites_blackjack::BJ_CLUB,
        }
    }

    fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0b00 => Suit::Heart,
            0b01 => Suit::Spade,
            0b10 => Suit::Diamond,
            _ => Suit::Club,
        }
    }
}

const SUITS: [Suit; 4] = [Suit::Heart, Suit::Spade, Suit::Diamond, Suit::Club];

#[repr(u8)]
#[derive(Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Debug, Hash)]
#[rustfmt::skip]
pub enum Rank {
    Ace =   0b0000_0000,
    Two =   0b0000_0001,
    Three = 0b0000_0010,
    Four =  0b0000_0011,
    Five =  0b0000_0100,
    Six =   0b0000_0101,
    Seven = 0b0000_0110,
    Eight = 0b0000_0111,
    Nine =  0b0000_1000,
    Ten =   0b0000_1001,
    Jack =  0b0000_1010,
    Queen = 0b0000_1011,
    King =  0b0000_1100,
}

impl Rank {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b0000_1111 {
            0b0000_0000 => Rank::Ace,
            0b0000_0001 => Rank::Two,
            0b0000_0010 => Rank::Three,
            0b0000_0011 => Rank::Four,
            0b0000_0100 => Rank::Five,
            0b0000_0101 => Rank::Six,
            0b0000_0110 => Rank::Seven,
            0b0000_0111 => Rank::Eight,
            0b0000_1000 => Rank::Nine,
            0b0000_1001 => Rank::Ten,
            0b0000_1010 => Rank::Jack,
            0b0000_1011 => Rank::Queen,
            _ => Rank::King,
        }
    }

    fn blackjack_value(self) -> u8 {
        match self {
            Rank::Ace => 1,
            Rank::Jack | Rank::Queen | Rank::King => 10,
            _ => self as u8 + 1,
        }
    }
}

const RANKS: [Rank; 13] = [
    Rank::Ace,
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
];

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[repr(transparent)]
pub struct PlayingCard(u8);

impl PlayingCard {
    pub fn new(suit: Suit, rank: Rank) -> Self {
        Self(((suit as u8) << 6) | (rank as u8))
    }
}

impl PlayingCard {
    pub fn get_suit(self) -> Suit {
        Suit::from_bits(self.0 >> 6)
    }

    pub fn get_rank(self) -> Rank {
        Rank::from_bits(self.0)
    }

    pub fn sprite(self) -> &'static Sprite {
        self.get_suit().tag().sprite(self.get_rank() as u8 as usize)
    }
}

pub struct CardDeck {
    cards: ArrayVec<PlayingCard, 52>,
}

impl CardDeck {
    pub fn new(rng: &mut RandomNumberGenerator) -> Self {
        let mut cards = ArrayVec::new();
        for &suit in SUITS.iter() {
            for &rank in RANKS.iter() {
                cards.push(PlayingCard::new(suit, rank));
            }
        }

        //fisher-yates shuffle, using a bitmask + rejection sampling instead of a modulo
        for i in (1..cards.len()).rev() {
            let mask = (i + 1).next_power_of_two() - 1;
            let j = loop {
                let candidate = (rng.next_i32() as u32 as usize) & mask;
                if candidate <= i {
                    break candidate;
                }
            };
            cards.swap(i, j);
        }

        Self { cards }
    }

    #[inline]
    pub fn new_discard() -> Self {
        Self {
            cards: ArrayVec::new(),
        }
    }
}

impl CardDeck {
    #[inline]
    pub fn get_top_card(&mut self) -> PlayingCard {
        self.cards.pop().expect("deck is empty")
    }

    #[inline]
    pub fn push_card(&mut self, card: PlayingCard) {
        self.cards.push(card);
    }

    #[inline]
    pub fn count(&self) -> u8 {
        self.cards.len() as u8
    }
}

pub fn hand_value(hand: &[PlayingCard]) -> u8 {
    let mut total = 0u8;
    let mut soft_aces = 0u8;
    for card in hand {
        let rank = card.get_rank();
        if rank == Rank::Ace {
            soft_aces += 1;
        }
        total += rank.blackjack_value();
    }
    while soft_aces > 0 && total + 10 <= 21 {
        total += 10;
        soft_aces -= 1;
    }
    total
}
