use crate::scenes::quick_events::EventSceneAction;
use crate::sound_controller::{Bgm, SoundController};
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::vec2;
use agb::input::{Button, ButtonController};
use agb_eb_ext::backgrounds::create_text_bg;
use agb_eb_ext::prelude::create_filled_bg;
use agb_eb_ext::transitions::reset_fade;
use gba_agb_font_renderer::prelude::TextRenderer;
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::{FONT_WHITE, bg_event};

pub struct GameOverState {
    bg: RegularBackground,
}

impl GameOverState {
    pub fn new() -> Self {
        Self {
            bg: create_filled_bg(&bg_event::fail, Priority::P1),
        }
    }
}

impl GameOverState {
    pub fn init(&mut self, sound_controller: &mut SoundController) {
        sound_controller.play_bgm(Bgm::QuickEventLoseAll)
    }

    pub fn update(&mut self, button_controller: &ButtonController) -> Option<EventSceneAction> {
        if button_controller.is_just_pressed(Button::A | Button::B) {
            return Some(EventSceneAction::CloseEventGame);
        }

        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
    }
}
