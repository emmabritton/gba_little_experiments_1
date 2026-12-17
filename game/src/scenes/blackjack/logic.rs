//! Pure blackjack rules — no rendering, input, or sound.
//! Owns the deck, discard pile, hands, balance and bet; the scene in `mod.rs`
//! drives it and handles animation/presentation.

use crate::progress::{Achievement, set_achievement};
use crate::scenes::blackjack::card::*;
use crate::scenes::blackjack::*;
use arrayvec::ArrayVec;
use core::cmp::Ordering;

pub const MIN_BET: Money = 100;
pub const BET_CHANGE: Money = 100;
//dealer stands on any total >= this value
pub const DEALER_STAND_VALUE: u8 = 17;
//hand can't grow past this many cards (matches ArrayVec capacity, forces a stand instead of panicking)
pub const MAX_HAND_SIZE: usize = 5;
//a fresh deck replaces the deck + discard pile if the deck runs this low
pub const DECK_RESHUFFLE_THRESHOLD: u8 = 10;
//cards dealt (alternating player/dealer) at the start of a round
pub const INITIAL_DEAL_COUNT: u8 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turn {
    Player,
    Dealer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandStatus {
    Active,
    Stand,
    Bust,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoundOutcome {
    PlayerBust,
    DealerBust,
    PlayerHigher,
    DealerHigher,
    //21 on the opening two cards; pays 3:2 instead of 1:1
    PlayerNatural,
    Push,
    Forfeit,
}

pub struct RoundResult {
    pub credit: Money,
    pub player_had_21: bool,
}

pub struct BlackjackGame {
    deck: CardDeck,
    discard: CardDeck,
    balance: Money,
    bet: Money,
    player_hand: ArrayVec<PlayingCard, MAX_HAND_SIZE>,
    dealer_hand: ArrayVec<PlayingCard, MAX_HAND_SIZE>,
    turn: Turn,
    player_status: HandStatus,
    dealer_status: HandStatus,
}

impl BlackjackGame {
    pub fn new(deck: CardDeck, balance: Money) -> Self {
        Self {
            deck,
            discard: CardDeck::new_discard(),
            balance,
            bet: MIN_BET,
            player_hand: ArrayVec::new(),
            dealer_hand: ArrayVec::new(),
            turn: Turn::Player,
            player_status: HandStatus::Active,
            dealer_status: HandStatus::Active,
        }
    }

    #[inline]
    pub fn balance(&self) -> Money {
        self.balance
    }

    #[inline]
    pub fn bet(&self) -> Money {
        self.bet
    }

    #[inline]
    pub fn deck_count(&self) -> u8 {
        self.deck.count()
    }

    #[inline]
    pub fn discard_count(&self) -> u8 {
        self.discard.count()
    }

    #[inline]
    pub fn player_hand(&self) -> &[PlayingCard] {
        &self.player_hand
    }

    #[inline]
    pub fn dealer_hand(&self) -> &[PlayingCard] {
        &self.dealer_hand
    }

    #[inline]
    pub fn turn(&self) -> Turn {
        self.turn
    }

    #[inline]
    pub fn player_status(&self) -> HandStatus {
        self.player_status
    }

    #[inline]
    pub fn dealer_status(&self) -> HandStatus {
        self.dealer_status
    }

    pub fn lower_bet(&mut self) -> bool {
        let new_value = self.bet.saturating_sub(BET_CHANGE);
        let accepted = new_value >= MIN_BET;
        self.bet = new_value.max(MIN_BET);
        accepted
    }

    pub fn raise_bet(&mut self) -> bool {
        let new_value = self.bet + BET_CHANGE;
        let accepted = new_value <= self.balance;
        self.bet = new_value.min(self.balance);
        accepted
    }

    #[inline]
    pub fn reset_bet(&mut self) {
        self.bet = MIN_BET;
    }

    #[inline]
    pub fn is_out_of_money(&self) -> bool {
        self.balance < MIN_BET
    }

    #[inline]
    pub fn needs_shuffle(&self) -> bool {
        self.deck.count() < DECK_RESHUFFLE_THRESHOLD
    }

    pub fn replace_deck(&mut self, deck: CardDeck) {
        self.deck = deck;
        self.discard = CardDeck::new_discard();
    }

    pub fn start_round(&mut self) {
        self.balance -= self.bet;
        self.player_hand.clear();
        self.dealer_hand.clear();
        self.turn = Turn::Player;
        self.player_status = HandStatus::Active;
        self.dealer_status = HandStatus::Active;
    }

    pub fn initial_deal_target(&self) -> Turn {
        if self.player_hand.len() <= self.dealer_hand.len() {
            Turn::Player
        } else {
            Turn::Dealer
        }
    }

    #[inline]
    pub fn draw_card(&mut self) -> PlayingCard {
        self.deck.get_top_card()
    }

    pub fn land_card(&mut self, turn: Turn, card: PlayingCard) {
        match turn {
            Turn::Player => {
                self.player_hand.push(card);
                if hand_value(&self.player_hand) > 21 {
                    self.player_status = HandStatus::Bust;
                } else if self.player_hand.len() >= MAX_HAND_SIZE {
                    self.player_status = HandStatus::Stand;
                    self.turn = Turn::Dealer;
                }
            }
            Turn::Dealer => {
                self.dealer_hand.push(card);
                if hand_value(&self.dealer_hand) > 21 {
                    self.dealer_status = HandStatus::Bust;
                } else if self.dealer_hand.len() >= MAX_HAND_SIZE {
                    self.dealer_status = HandStatus::Stand;
                }
            }
        }
    }

    pub fn natural_outcome(&self) -> Option<RoundOutcome> {
        match (
            Self::is_natural(&self.player_hand),
            Self::is_natural(&self.dealer_hand),
        ) {
            (true, true) => Some(RoundOutcome::Push),
            (true, false) => Some(RoundOutcome::PlayerNatural),
            (false, true) => Some(RoundOutcome::DealerHigher),
            (false, false) => None,
        }
    }

    #[inline]
    fn is_natural(hand: &[PlayingCard]) -> bool {
        hand.len() == 2 && hand_value(hand) == 21
    }

    #[inline]
    pub fn player_can_hit(&self) -> bool {
        self.turn == Turn::Player
            && self.player_status == HandStatus::Active
            && self.player_hand.len() < MAX_HAND_SIZE
    }

    #[inline]
    pub fn player_stand(&mut self) {
        self.player_status = HandStatus::Stand;
        self.turn = Turn::Dealer;
    }

    pub fn bust_outcome(&self) -> Option<RoundOutcome> {
        if self.player_status == HandStatus::Bust {
            Some(RoundOutcome::PlayerBust)
        } else if self.dealer_status == HandStatus::Bust {
            Some(RoundOutcome::DealerBust)
        } else {
            None
        }
    }

    #[inline]
    pub fn dealer_wants_card(&self) -> bool {
        hand_value(&self.dealer_hand) < DEALER_STAND_VALUE && self.dealer_hand.len() < MAX_HAND_SIZE
    }

    pub fn dealer_stand(&mut self) -> RoundOutcome {
        self.dealer_status = HandStatus::Stand;
        match hand_value(&self.player_hand).cmp(&hand_value(&self.dealer_hand)) {
            Ordering::Greater => RoundOutcome::PlayerHigher,
            Ordering::Less => RoundOutcome::DealerHigher,
            Ordering::Equal => RoundOutcome::Push,
        }
    }

    pub fn resolve_round(&mut self, outcome: RoundOutcome) -> RoundResult {
        let player_had_21 = hand_value(&self.player_hand) == 21;

        let credit = match outcome {
            RoundOutcome::PlayerBust | RoundOutcome::DealerHigher | RoundOutcome::Forfeit => 0,
            RoundOutcome::DealerBust | RoundOutcome::PlayerHigher => self.bet.saturating_mul(2),
            RoundOutcome::PlayerNatural => self.bet.saturating_mul(2),
            RoundOutcome::Push => self.bet,
        };
        self.balance += credit;
        self.balance = self.balance.min(99999);

        if self.balance >= 2000 {
            set_achievement(Achievement::ReachedBlackjack2k);
            if self.balance >= 5000 {
                set_achievement(Achievement::ReachedBlackjack5k);
                if self.balance >= 10_000 {
                    set_achievement(Achievement::ReachedBlackjack10k);
                    if self.balance >= 20_000 {
                        set_achievement(Achievement::ReachedBlackjack20k);
                        if self.balance >= 99_999 {
                            set_achievement(Achievement::ReachedBlackjack99999);
                        }
                    }
                }
            }
        }

        RoundResult {
            credit,
            player_had_21,
        }
    }

    pub fn discard_hands(&mut self) {
        while let Some(card) = self.player_hand.pop() {
            self.discard.push_card(card);
        }
        while let Some(card) = self.dealer_hand.pop() {
            self.discard.push_card(card);
        }
    }
}
