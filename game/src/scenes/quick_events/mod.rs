pub mod event_runner;
pub mod events;
mod game_over;
mod prepare;
mod transition;
mod victory;

use crate::scenes::SceneAction;
use crate::scenes::quick_events::event_runner::{EventAction, EventRunnerHost};
use crate::scenes::quick_events::game_over::GameOverState;
use crate::scenes::quick_events::prepare::PrepareState;
use crate::scenes::quick_events::transition::EventTransitionState;
use crate::scenes::quick_events::victory::VictoryState;
use crate::sound_controller::{Bgm, SoundController};
use agb::display::GraphicsFrame;
use agb::input::ButtonController;
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::prelude::SeedGen;
use agb_eb_ext::rng::shuffle;
use alloc::vec;
use alloc::vec::Vec;
use events::event_avoid::AvoidVariant;
use events::event_jump::JumpVariant;
use events::event_sneak::SneakVariant;
use events::event_stop::StopVariant;
use crate::palettes::PaletteKind;

#[allow(clippy::large_enum_variant)]
enum EventSceneState {
    Transition(EventTransitionState),
    Runner(EventRunnerHost),
    GameOver(GameOverState),
    Victory(VictoryState),
    Prepare(PrepareState),
}

impl EventSceneState {
    pub fn init(&mut self, frame: &mut GraphicsFrame) {
        match self {
            EventSceneState::Transition(state) => state.init(),
            EventSceneState::Prepare(state) => state.init(),
            EventSceneState::Victory(state) => state.init(),
            EventSceneState::GameOver(state) => state.init(),
            EventSceneState::Runner(state) => state.init(frame),
        }
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<EventSceneAction> {
        match self {
            EventSceneState::Transition(state) => state.update(),
            EventSceneState::Prepare(state) => state.update(),
            EventSceneState::Victory(state) => state.update(button_controller),
            EventSceneState::GameOver(state) => state.update(button_controller),
            EventSceneState::Runner(state) => state.update(button_controller, sound_controller),
        }
    }

    pub fn show(&mut self, frame: &mut GraphicsFrame) {
        match self {
            EventSceneState::Transition(state) => state.show(frame),
            EventSceneState::Prepare(state) => state.show(frame),
            EventSceneState::Victory(state) => state.show(frame),
            EventSceneState::GameOver(state) => state.show(frame),
            EventSceneState::Runner(state) => state.show(frame),
        }
    }
}

pub struct EventSceneHost {
    state: EventSceneState,
    pending_action: Option<EventSceneAction>,
    event_queue: Vec<EventAction>,
    lives: u8,
}

impl EventSceneHost {
    pub fn new(rnd_seed: &SeedGen) -> Self {
        Self {
            state: EventSceneState::Transition(EventTransitionState::new()),
            pending_action: Some(EventSceneAction::Prepare),
            event_queue: build_queue(rnd_seed.create_rng()),
            lives: 4,
        }
    }
}

fn build_queue(mut rng: RandomNumberGenerator) -> Vec<EventAction> {
    let mut easy = vec![
        EventAction::Stop(StopVariant::Flat),
        EventAction::Jump(JumpVariant::Normal),
        EventAction::Avoid(AvoidVariant::Random),
        EventAction::Sneak(SneakVariant::Normal),
    ];
    let mut medium = vec![
        EventAction::Stop(StopVariant::Curve),
        EventAction::Jump(JumpVariant::Long),
        EventAction::Avoid(AvoidVariant::Chase),
    ];
    let mut hard = vec![
        EventAction::Stop(StopVariant::Slope),
        EventAction::Jump(JumpVariant::High),
        EventAction::Sneak(SneakVariant::Hard),
    ];
    shuffle(&mut rng, &mut easy);
    shuffle(&mut rng, &mut medium);
    shuffle(&mut rng, &mut hard);

    hard.into_iter().chain(medium).chain(easy).collect()
}

impl EventSceneHost {
    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Events.update(frame);
        sound_controller.play_bgm(Bgm::QuickEventStart);
    }

    #[inline]
    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
        frame: &mut GraphicsFrame,
        seed_gen: &SeedGen,
    ) -> Option<SceneAction> {
        if let Some(action) = self.pending_action.take() {
            self.state = match action {
                EventSceneAction::FinishEvent(failed) => {
                    if failed {
                        self.lives = self.lives.saturating_sub(1);
                    }
                    if self.lives == 0 {
                        sound_controller.play_bgm(Bgm::QuickEventLoseAll);
                        EventSceneState::GameOver(GameOverState::new())
                    } else if self.event_queue.is_empty() {
                        sound_controller.play_bgm(Bgm::QuickEventWinAll);
                        EventSceneState::Victory(VictoryState::new(seed_gen.create_rng()))
                    } else {
                        if failed {
                            sound_controller.play_bgm(Bgm::QuickEventLose);
                        } else{
                            sound_controller.play_bgm(Bgm::QuickEventWin);
                        }
                        EventSceneState::Prepare(PrepareState::new(self.lives))
                    }
                }
                EventSceneAction::NextEvent => match self.event_queue.pop() {
                    Some(action) => EventSceneState::Runner(EventRunnerHost::new(action, seed_gen)),
                    None => panic!("NextEvent called without any events"),
                },
                EventSceneAction::Prepare => {
                    EventSceneState::Prepare(PrepareState::new(self.lives))
                }
                EventSceneAction::CloseEventGame => return Some(SceneAction::Menu),
                _ => panic!("EventSceneHost::update called {action:?}"),
            };
            self.state.init(frame);
        } else {
            self.pending_action = self.state.update(button_controller, sound_controller);
            if self.pending_action.is_some() {
                self.state = EventSceneState::Transition(EventTransitionState::new())
            }
        }
        None
    }

    #[inline]
    pub fn show(&mut self, frame: &mut GraphicsFrame) {
        self.state.show(frame);
    }
}

#[derive(Debug, Clone)]
pub enum EventSceneAction {
    FinishEvent(bool),
    Prepare,
    NextEvent,
    CloseEventGame,
}
