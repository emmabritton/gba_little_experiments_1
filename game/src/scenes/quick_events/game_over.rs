use crate::scenes::quick_events::EventSceneAction;
use agb::display::GraphicsFrame;
use agb::display::tiled::RegularBackground;
use agb::fixnum::vec2;
use agb::input::{Button, ButtonController};
use agb_eb_ext::backgrounds::create_text_bg;
use agb_eb_ext::transitions::reset_fade;
use gba_agb_font_renderer::prelude::TextRenderer;
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::FONT_WHITE;
use crate::sound_controller::{Bgm, SoundController};

pub struct GameOverState {
    bg: RegularBackground,
}

impl GameOverState {
    pub fn new() -> Self {
        let mut bg = create_text_bg();
        let mut text_renderer = TextRenderer::default();
        text_renderer.draw_text(
            b"Game over",
            &FONT_WHITE,
            &mut bg,
            vec2(8, 8),
            &TextFormat::new(TextOverflow::Nothing, TextAlign::Left, (100, 100)),
        );

        Self { bg }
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
