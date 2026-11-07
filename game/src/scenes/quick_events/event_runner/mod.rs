use crate::palettes::PaletteKind;
use crate::scenes::quick_events::events::event_avoid::{AvoidVariant, EventAvoidState};
use crate::scenes::quick_events::events::event_follow::EventFollowState;
use crate::scenes::quick_events::events::event_jump::{EventJumpState, JumpVariant};
use crate::scenes::quick_events::events::event_sneak::{EventSneakState, SneakVariant};
use crate::scenes::quick_events::events::event_stop::{EventStopState, StopVariant};
use crate::sound_controller::{Bgm, SoundController};
use agb::display::GraphicsFrame;
use agb::input::ButtonController;
use agb_eb_ext::prelude::SeedGen;
use hourglass::Hourglass;
use crate::scenes::quick_events::event_runner::verb::{Verb, VerbDisplay};
use crate::scenes::quick_events::EventSceneAction;

mod hourglass;
mod verb;

#[allow(clippy::large_enum_variant)]
enum EventRunnerState {
    JumpEvent(EventJumpState),
    FollowEvent(EventFollowState),
    // AimEvent(EventAimState),
    // PreciseEvent(EventAimState),
    // CatchEvent(EventCatchState),
    // CatchMultipleEvent(EventCatchMultipleState),
    // BalanceEvent(EventBalanceState),
    SneakEvent(EventSneakState),
    AvoidEvent(EventAvoidState),
    StopEvent(EventStopState),
}

impl EventRunnerState {
    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) {
        match self {
            EventRunnerState::JumpEvent(state) => {
                state.update(button_controller, sound_controller);
            }
            EventRunnerState::AvoidEvent(state) => {
                state.update(button_controller, sound_controller);
            }
            EventRunnerState::FollowEvent(state) => {
                state.update(button_controller, sound_controller);
            }
            EventRunnerState::StopEvent(state) => {
                state.update(button_controller, sound_controller);
            }
            EventRunnerState::SneakEvent(state) => {
                state.update(button_controller, sound_controller);
            }
        }
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        match self {
            EventRunnerState::JumpEvent(state) => state.show(frame),
            EventRunnerState::AvoidEvent(state) => state.show(frame),
            EventRunnerState::FollowEvent(state) => state.show(frame),
            EventRunnerState::StopEvent(state) => state.show(frame),
            EventRunnerState::SneakEvent(state) => state.show(frame),
        }
    }

    pub fn has_failed(&self) -> bool {
        match self {
            EventRunnerState::JumpEvent(state) => state.has_failed(),
            EventRunnerState::FollowEvent(state) => state.has_failed(),
            EventRunnerState::SneakEvent(state) => state.has_failed(),
            EventRunnerState::AvoidEvent(state) => state.has_failed(),
            EventRunnerState::StopEvent(state) => state.has_failed(),
        }
    }
}

pub struct EventRunnerHost {
    hourglass: Hourglass,
    state: EventRunnerState,
    verb_display: Option<VerbDisplay>,
}

impl EventRunnerHost {
    pub fn new(event: EventAction, seed_gen: &SeedGen) -> EventRunnerHost {
        EventRunnerHost {
            hourglass: Hourglass::new(),
            verb_display: Some(VerbDisplay::new(event.verb())),
            state: event.to_state(seed_gen),
        }
    }

    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Events.update(frame);
    }

    pub fn update(&mut self, button_controller: &ButtonController, sound_controller: &mut SoundController) -> Option<EventSceneAction> {
        self.hourglass.update();
        if self.hourglass.visible {
            sound_controller.play_bgm(Bgm::QuickEventGame);
        }
        if let Some(verb) = &mut self.verb_display {
            verb.update();
            if verb.is_complete() {
                self.verb_display = None;
            }
        }
        if self.hourglass.is_finished() {
            Some(EventSceneAction::FinishEvent(self.state.has_failed()))
        } else {
            self.state.update(button_controller, sound_controller);
            None
        }
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.hourglass.show(frame);
        if let Some(verb) = &self.verb_display {
            verb.show(frame);
            if verb.is_word_assembled() {
                self.state.show(frame);
            }
        } else {
            self.state.show(frame);
        }
    }
}

#[derive(Debug, Clone)]
pub enum EventAction {
    Jump(JumpVariant),
    Avoid(AvoidVariant),
    Follow,
    Sneak(SneakVariant),
    Stop(StopVariant),
}

impl EventAction {
    fn verb(&self) -> Verb {
        match self {
            EventAction::Jump(_) => Verb::Jump,
            EventAction::Avoid(_) => Verb::Avoid,
            EventAction::Follow => Verb::Follow,
            EventAction::Sneak(_) => Verb::Sneak,
            EventAction::Stop(_) => Verb::Stop,
        }
    }

    fn to_state(self, seed: &SeedGen) -> EventRunnerState {
        match self {
            EventAction::Jump(variant) => EventRunnerState::JumpEvent(EventJumpState::new(variant)),
            EventAction::Avoid(variant) => {
                EventRunnerState::AvoidEvent(EventAvoidState::new(variant, seed.create_rng()))
            }
            EventAction::Follow => EventRunnerState::FollowEvent(EventFollowState::new()),
            EventAction::Sneak(variant) => {
                EventRunnerState::SneakEvent(EventSneakState::new(variant))
            }
            EventAction::Stop(variant) => {
                EventRunnerState::StopEvent(EventStopState::new(variant, seed.create_rng()))
            }
        }
    }
}
