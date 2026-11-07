//scenes fade to blank then swap to this scene for 1 frame
//so there's no visual artifacts and no memory issues
//from having two scenes in memory at once

use crate::scenes::SceneAction;
use crate::sound_controller::SoundController;
use agb::display::GraphicsFrame;
use agb::input::ButtonController;
use agb_eb_ext::transitions::reset_fade;

pub struct TransitionState {}

impl TransitionState {
    pub fn new() -> Self {
        Self {}
    }
}

impl TransitionState {
    pub fn init(&mut self) {}

    pub fn update(&mut self) -> Option<SceneAction> {
        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        reset_fade(&[], frame);
    }
}
