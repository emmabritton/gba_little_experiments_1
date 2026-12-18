use crate::scenes::quick_events::EventSceneAction;
use agb::display::tiled::RegularBackground;
use agb::display::{GraphicsFrame, Priority};
use agb::input::{Button, ButtonController};
use agb_eb_ext::prelude::create_filled_bg;
use resources::bg_event;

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
    pub fn init(&mut self) {}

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
