use agb::fixnum::{Num, num};
use agb::sound::mixer::{Mixer, SoundChannel};
use agb_tracker::Tracker;
use resources::*;

pub struct SoundController<'gba> {
    mixer: Mixer<'gba>,
    bgm: Option<(Bgm, Tracker)>,
    sfx_enabled: bool,
    bgm_enabled: bool,
}

impl<'gba> SoundController<'gba> {
    pub fn new(mixer: Mixer<'gba>) -> Self {
        Self {
            mixer,
            bgm: None,
            sfx_enabled: true,
            bgm_enabled: true,
        }
    }
}

impl<'gba> SoundController<'gba> {
    pub fn update(&mut self) {
        if let Some((_, tracker)) = &mut self.bgm {
            tracker.step(&mut self.mixer);
            if tracker.has_finished() {
                self.stop_bgm();
            }
        }
        self.mixer.frame();
    }

    pub fn set_enabled(&mut self, sfx: bool, bgm: bool) {
        self.sfx_enabled = sfx;
        self.bgm_enabled = bgm;

        if !self.bgm_enabled {
            self.stop_bgm();
        }
    }

    pub fn play_sfx(&mut self, effect: SoundEffect) {
        if !self.sfx_enabled {
            return;
        }

        let sound_data = match effect {
            SoundEffect::CrownfallMove => SFX_CF_CURSOR_MOVE,
            SoundEffect::CrownfallCapture => SFX_CF_CAPTURE,
            SoundEffect::CrownfallCursorMove => SFX_CF_CURSOR_MOVE,
            SoundEffect::CrownfallCursorSelect => SFX_CF_CURSOR_SELECT,
            SoundEffect::CrownfallCursorCancel => SFX_CF_CURSOR_CANCEL,
            SoundEffect::BlackjackBuzz => SFX_BJ_BUZZ,
            SoundEffect::BlackjackButton => SFX_BJ_BUTTON,
            SoundEffect::BlackjackBet => SFX_BJ_BET,
            SoundEffect::BlackjackCard => SFX_BJ_CARD,
            SoundEffect::GbaVoicePositive => SFX_GBA_POSITIVE,
            SoundEffect::GbaVoiceNeutral => SFX_GBA_NEUTRAL,
            SoundEffect::GbaVoiceNegative => SFX_GBA_NEGATIVE,
            SoundEffect::HelpPageChange => SFX_HELP_PAGE,
            _ => return,
        };

        let mut channel = SoundChannel::new(sound_data);
        channel.stereo();
        self.mixer.play_sound(channel);
    }

    pub fn play_bgm(&mut self, track: Bgm) {
        if !self.bgm_enabled {
            return;
        }

        if let Some((current_track, _)) = &self.bgm
            && *current_track == track
        {
            return;
        }

        self.stop_bgm();

        let track_data = match track {
            Bgm::BlackjackWin => &BGM_BJ_WIN,
            Bgm::BlackjackLose => &BGM_BJ_LOSE,
            Bgm::BlackjackDraw => &BGM_BJ_DRAW,
            Bgm::BlackjackStart => &BGM_BJ_START,
            Bgm::Crownfall => &BGM_CROWNFALL,
            Bgm::Help => &BGM_HELP,
            Bgm::Menu => &BGM_MENU,
            Bgm::QuickEventLose => &BGM_QE_LOSE,
            Bgm::QuickEventWin => &BGM_QE_WIN,
            Bgm::QuickEventGame => &BGM_QE_GAME,
            Bgm::QuickEventStart => &BGM_QE_START,
            Bgm::QuickEventWinAll => &BGM_QE_WIN_ALL,
            Bgm::QuickEventLoseAll => &BGM_QE_LOSE_ALL,
        };

        let mut tracker = Tracker::new(track_data, self.mixer.frequency());
        tracker.set_volume(track.volume());
        tracker.set_should_loop(track.loops());
        self.bgm = Some((track, tracker));
    }

    fn stop_bgm(&mut self) {
        if let Some((_, tracker)) = &mut self.bgm {
            tracker.stop(&mut self.mixer);
            self.bgm = None;
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Bgm {
    Menu,
    Crownfall,
    BlackjackWin,
    BlackjackLose,
    BlackjackDraw,
    BlackjackStart,
    QuickEventStart,
    QuickEventWin,
    QuickEventWinAll,
    QuickEventLose,
    QuickEventLoseAll,
    QuickEventGame,
    Help,
}

impl Bgm {
    pub const fn loops(self) -> bool {
        matches!(
            self,
            Bgm::Menu | Bgm::Crownfall | Bgm::Help | Bgm::QuickEventWinAll | Bgm::QuickEventLoseAll
        )
    }

    pub const fn volume(self) -> Num<i32, 8> {
        if matches!(
            self,
            Bgm::BlackjackWin | Bgm::BlackjackLose | Bgm::BlackjackDraw | Bgm::BlackjackStart
        ) {
            num!(0.5)
        } else {
            num!(1.0)
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum SoundEffect {
    CrownfallWin,
    CrownfallLose,
    CrownfallMove,
    CrownfallCapture,
    CrownfallCursorMove,
    CrownfallCursorSelect,
    CrownfallCursorCancel,
    BlackjackBuzz,
    BlackjackStart,
    BlackjackButton,
    BlackjackBet,
    BlackjackCard,
    GbaVoicePositive,
    GbaVoiceNeutral,
    GbaVoiceNegative,
    HelpPageChange,
}
