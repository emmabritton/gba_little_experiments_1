use crate::scenes::help::{HelpPage, Row};

pub static HELP_BJ: &[HelpPage] = &[
    HelpPage {
        rows: &[
            Row::Text(b"Blackjack is a card game where you are trying to make a hand worth as close as possible to 21 without going over, the dealer is trying to this as well."),
            Row::Text(b"Hit draws a card.\nStand ends the round.\nAce cards (A) are worth 11, unless it would take your hand over 21 then they are worth 1."),
            Row::Text(b"You can draw a maximum of 5 cards at a time."),
        ]
    },
    HelpPage {
        rows: &[
            Row::Text(b"You lose if you go over 21 or the dealer has a higher hand (without going over 21). If your hand is worth 21 you get double the reward.")
        ]
    }
];
