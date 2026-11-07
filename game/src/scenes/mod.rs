use crate::scenes::blackjack::BlackjackState;
use crate::scenes::crownfall::CrownfallState;
use crate::scenes::crownfall::npcs::create_cf_gba_npc;
use crate::scenes::crownfall_menu::CrownfallMenuState;
use crate::scenes::help::{HelpMode, HelpState};
use crate::scenes::menu::MenuState;
use crate::scenes::quick_events::EventSceneHost;
use crate::scenes::transition::TransitionState;
use crate::sound_controller::SoundController;
use agb::display::GraphicsFrame;
use agb::input::ButtonController;
use agb_eb_ext::rng::SeedGen;
use eb_crownfall_engine::CrownfallRules;
use eb_crownfall_engine::ai::{CrownfallDifficulty, CrownfallPersonality};

pub mod blackjack;
pub mod crownfall;
pub mod crownfall_menu;
pub mod help;
pub mod menu;
pub mod quick_events;
pub mod transition;

#[allow(clippy::large_enum_variant)]
pub enum SceneState {
    Transition(TransitionState),
    Crownfall(CrownfallState),
    CrownfallMenu(CrownfallMenuState),
    Menu(MenuState),
    Help(HelpState),
    Blackjack(BlackjackState),
    Events(EventSceneHost),
}

impl SceneState {
    #[inline]
    pub fn init(&mut self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        match self {
            SceneState::Transition(state) => state.init(),
            SceneState::Crownfall(state) => state.init(frame, sound_controller),
            SceneState::CrownfallMenu(state) => state.init(frame, sound_controller),
            SceneState::Menu(state) => state.init(frame, sound_controller),
            SceneState::Blackjack(state) => state.init(frame, sound_controller),
            SceneState::Help(state) => state.init(frame, sound_controller),
            SceneState::Events(host) => host.init(frame, sound_controller),
        }
    }

    #[inline]
    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
        frame: &mut GraphicsFrame,
        seed_gen: &SeedGen,
    ) -> Option<SceneAction> {
        match self {
            SceneState::Transition(state) => state.update(),
            SceneState::Crownfall(state) => state.update(button_controller, sound_controller),
            SceneState::CrownfallMenu(state) => state.update(button_controller, sound_controller),
            SceneState::Menu(state) => state.update(button_controller, sound_controller),
            SceneState::Blackjack(state) => state.update(button_controller, sound_controller),
            SceneState::Help(state) => state.update(button_controller, sound_controller),
            SceneState::Events(host) => {
                host.update(button_controller, sound_controller, frame, seed_gen)
            }
        }
    }

    #[inline]
    pub fn show(&mut self, frame: &mut GraphicsFrame) {
        match self {
            SceneState::Transition(state) => state.show(frame),
            SceneState::Crownfall(state) => state.show(frame),
            SceneState::CrownfallMenu(state) => state.show(frame),
            SceneState::Menu(state) => state.show(frame),
            SceneState::Blackjack(state) => state.show(frame),
            SceneState::Help(state) => state.show(frame),
            SceneState::Events(host) => host.show(frame),
        }
    }
}

pub struct SceneHost {
    state: SceneState,
    seed_gen: SeedGen,
    pending_action: Option<SceneAction>,
}

impl SceneHost {
    pub fn new() -> Self {
        Self {
            state: SceneState::Transition(TransitionState::new()),
            seed_gen: SeedGen::new([1, 2, 3, 4]),
            pending_action: Some(SceneAction::Menu),
        }
    }
}

impl SceneHost {
    #[inline]
    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
        frame: &mut GraphicsFrame,
    ) {
        self.seed_gen.update(button_controller);
        if let Some(action) = self.pending_action.take() {
            self.state = match action {
                SceneAction::Menu => SceneState::Menu(MenuState::new()),
                SceneAction::SetupCrownfall => SceneState::CrownfallMenu(CrownfallMenuState::new()),
                SceneAction::Crownfall(ruleset, diff, personality) => {
                    SceneState::Crownfall(CrownfallState::new(
                        create_cf_gba_npc(ruleset, diff, personality),
                        self.seed_gen.create_rng(),
                    ))
                }
                SceneAction::Blackjack => {
                    SceneState::Blackjack(BlackjackState::new(self.seed_gen.create_rng(), 1000))
                }
                SceneAction::QuickEvents => SceneState::Events(EventSceneHost::new(&self.seed_gen)),
                SceneAction::Help(mode) => SceneState::Help(HelpState::new(mode)),
            };
            self.state.init(frame, sound_controller);
        } else {
            self.pending_action =
                self.state
                    .update(button_controller, sound_controller, frame, &self.seed_gen);
            if self.pending_action.is_some() {
                self.state = SceneState::Transition(TransitionState::new())
            }
        }
    }

    #[inline]
    pub fn show(&mut self, frame: &mut GraphicsFrame) {
        self.state.show(frame);
    }
}

#[derive(Debug, Clone)]
pub enum SceneAction {
    Blackjack,
    SetupCrownfall,
    Crownfall(CrownfallRules, CrownfallDifficulty, CrownfallPersonality),
    QuickEvents,
    Menu,
    Help(HelpMode),
}
