use crate::scenes::help::{HelpPage, InsetImage, Row};
use resources::bg_help_cf;

pub static HELP_CF: &[HelpPage] = &[
    HelpPage {
        rows: &[
            Row::Text(b"Crownfall is a two-player strategy game played on a 7x7 board. Each player commands a Crown, six Knights, and three Spies, and must protect their own Crown while working to eliminate the opponent's forces"),
            Row::Leading(InsetImage{
                tile_data: &bg_help_cf::insets,
                tile_idx: 48,
                height: 6,
            }, b"Crown and Spies (daggers) move and attack up, down, left, or right. Diagonal moves are not permitted.")
        ]
    },
    HelpPage {
        rows: &[
            Row::Text(b"Two tiles are adjacent if they share an edge. Diagonal tiles are never adjacent."),
            Row::Leading(InsetImage{
                tile_data: &bg_help_cf::insets,
                tile_idx: 0,
                height: 6,
            },b"Knights (shields) move left, right or up, they can never move backward. Knights attack diagonally forward."),
        ]
    },
    HelpPage {
        rows: &[
            Row::Text(b"A player loses if their crown has enemy units on any of the eight surrounding tiles, or if they only have 1 non crown unit remaining."),
            Row::Text(b"The game ends in a draw at 200 turns or if no captures occur for 40 turns."),
        ]
    }
];
