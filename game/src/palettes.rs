use crate::PALETTE_FONT;
use agb::display::{GraphicsFrame, Rgb15};
use resources::*;

#[derive(Copy, Clone, Debug)]
pub enum PaletteKind {
    Menu,
    Crownfall,
    Blackjack,
    HelpCf,
    Events,
}

impl PaletteKind {
    pub fn update(self, frame: &mut GraphicsFrame) {
        match self {
            PaletteKind::Menu => {
                frame.set_background_palettes(bg_menu::PALETTES);
            }
            PaletteKind::Crownfall => frame.set_background_palettes(bg_crownfall::PALETTES),
            PaletteKind::Blackjack => frame.set_background_palettes(bg_blackjack::PALETTES),
            PaletteKind::HelpCf => frame.set_background_palettes(bg_help_cf::PALETTES),
            PaletteKind::Events => frame.set_background_palettes(bg_event::PALETTES),
        }

        frame.set_background_palette_colour(PALETTE_FONT as usize, 15, Rgb15::BLACK);
        frame.set_background_palette_colour(PALETTE_FONT as usize, 14, Rgb15::WHITE);
    }
}
