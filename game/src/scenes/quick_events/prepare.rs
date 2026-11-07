use crate::scenes::quick_events::EventSceneAction;
use agb::display::GraphicsFrame;
use agb::display::tiled::RegularBackground;
use agb::fixnum::vec2;
use agb_eb_ext::backgrounds::create_text_bg;
use alloc::format;
use gba_agb_font_renderer::prelude::TextRenderer;
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::FONT_WHITE;

const TIME_BETWEEN: u8 = 108;

pub struct PrepareState {
    bg: RegularBackground,
    countdown: u8,
}

impl PrepareState {
    pub fn new(lives: u8) -> Self {
        let mut bg = create_text_bg();
        let mut text_renderer = TextRenderer::default();
        text_renderer.draw_text(
            b"Get ready",
            &FONT_WHITE,
            &mut bg,
            vec2(8, 8),
            &TextFormat::new(TextOverflow::Nothing, TextAlign::Left, (100, 100)),
        );
        text_renderer.draw_text(
            format!("lives: {lives}").as_bytes(),
            &FONT_WHITE,
            &mut bg,
            vec2(8, 20),
            &TextFormat::new(TextOverflow::Nothing, TextAlign::Left, (100, 100)),
        );

        Self {
            bg,
            countdown: TIME_BETWEEN,
        }
    }
}

impl PrepareState {
    pub fn init(&mut self) {}

    pub fn update(&mut self) -> Option<EventSceneAction> {
        if self.countdown > 0 {
            self.countdown -= 1;
        } else {
            return Some(EventSceneAction::NextEvent);
        }
        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
    }
}
