use crate::scenes::quick_events::EventSceneAction;
use agb::display::{GraphicsFrame, Priority};
use agb::display::tiled::RegularBackground;
use agb::fixnum::vec2;
use agb::input::{Button, ButtonController};
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::prelude::{create_filled_bg, create_text_bg};
use gba_agb_font_renderer::prelude::TextRenderer;
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::{bg_event, FONT_WHITE};
use crate::confetti::Confetti;
use crate::progress::{set_achievement, Achievement};
use crate::sound_controller::{Bgm, SoundController};

pub struct VictoryState {
    bg: RegularBackground,
    confetti: Confetti,
}

impl VictoryState {
    pub fn new(rng: RandomNumberGenerator) -> Self {
        Self {
            bg: create_filled_bg(&bg_event::win, Priority::P2),
            confetti: Confetti::new(rng),
        }
    }
}

impl VictoryState {
    pub fn init(&mut self) {
        set_achievement(Achievement::CompleteQuickEvents);
    }

    pub fn update(&mut self, button_controller: &ButtonController) -> Option<EventSceneAction> {
        self.confetti.update();

        if button_controller.is_just_pressed(Button::A | Button::B) {
            return Some(EventSceneAction::CloseEventGame);
        }

        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        self.confetti.show(frame);
    }
}
