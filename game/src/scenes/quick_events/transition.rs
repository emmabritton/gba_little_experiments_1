//scenes fade to blank then swap to this scene for 1 frame
//so there's no visual artifacts and no memory issues
//from having two scenes in memory at once

use crate::scenes::quick_events::EventSceneAction;
use agb::display::GraphicsFrame;
use agb_eb_ext::transitions::reset_fade;

pub struct EventTransitionState {}

impl EventTransitionState {
    pub fn new() -> Self {
        Self {}
    }
}

impl EventTransitionState {
    pub fn init(&mut self) {}

    pub fn update(&mut self) -> Option<EventSceneAction> {
        None
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        reset_fade(&[], frame);
    }
}
