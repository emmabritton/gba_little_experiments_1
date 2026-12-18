use crate::GbaStr;
use crate::sound_controller::SoundEffect;
use agb::display::object::Sprite;
use eb_crownfall_engine::CrownfallRules;
use eb_crownfall_engine::ai::{CrownfallDifficulty, CrownfallPersonality};
use resources::sprites_crownfall;

#[derive(Clone, Debug, Copy, Eq, PartialEq)]
pub enum CrownfallNpcKind {
    Gba,
}

pub(super) struct NpcFace {
    pub happy: &'static Sprite,
    pub sad: &'static Sprite,
    pub neutral: &'static Sprite,
    pub angry: &'static Sprite,
    pub excited: &'static Sprite,
}

pub(super) struct NpcVoice {
    pub positive: SoundEffect,
    pub neutral: SoundEffect,
    pub negative: SoundEffect,
}

#[derive(Clone, Debug)]
pub struct CrownfallNpc {
    pub kind: CrownfallNpcKind,
    pub name: GbaStr,
    pub difficulty: CrownfallDifficulty,
    pub personality: CrownfallPersonality,
    pub rules: CrownfallRules,
    //0..255
    //0 prefers angry, 255 prefers excited
    pub mood_bias: u8,
}

static GBA_IMAGE: NpcFace = NpcFace {
    happy: sprites_crownfall::GBA_HAPPY.sprite(0),
    sad: sprites_crownfall::GBA_SAD.sprite(0),
    neutral: sprites_crownfall::GBA_NEUTRAL.sprite(0),
    angry: sprites_crownfall::GBA_ANGRY.sprite(0),
    excited: sprites_crownfall::GBA_EXCITED.sprite(0),
};

static GBA_VOICE: NpcVoice = NpcVoice {
    positive: SoundEffect::GbaVoicePositive,
    neutral: SoundEffect::GbaVoiceNeutral,
    negative: SoundEffect::GbaVoiceNegative,
};

pub fn create_cf_gba_npc(
    rules: CrownfallRules,
    difficulty: CrownfallDifficulty,
    personality: CrownfallPersonality,
) -> CrownfallNpc {
    CrownfallNpc {
        kind: CrownfallNpcKind::Gba,
        name: b"Computer",
        difficulty,
        personality,
        rules,
        mood_bias: 150,
    }
}

impl CrownfallNpcKind {
    pub(super) fn voice(self) -> &'static NpcVoice {
        match self {
            CrownfallNpcKind::Gba => &GBA_VOICE,
        }
    }

    pub(super) fn image(self) -> &'static NpcFace {
        match self {
            CrownfallNpcKind::Gba => &GBA_IMAGE,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum Mood {
    Happy,
    Neutral,
    Sad,
    Angry,
    Excited,
}

impl Mood {
    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

const HAPPY: u8 = Mood::Happy.bit();
const NEUTRAL: u8 = Mood::Neutral.bit();
const SAD: u8 = Mood::Sad.bit();
const ANGRY: u8 = Mood::Angry.bit();
const EXCITED: u8 = Mood::Excited.bit();
const ANY: u8 = HAPPY | NEUTRAL | SAD | ANGRY | EXCITED;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum GameEvent {
    PlayerTookPiece,
    NpcTookPiece,
    NoCaptureFor20Turns,
    TookAllPlayerKnights,
    StartOfGame,
    PlayerWin,
    PlayerLose,
    Draw,
}

struct BarkRule {
    event: GameEvent,
    //bitmask of Mood
    moods: u8,
    //out of 256; pct(100) == 256 == always
    chance: u16,
    msg: GbaStr,
}

//percent → chance out of 256, evaluated at compile time
const fn pct(percent: u16) -> u16 {
    (percent * 256) / 100
}

const fn rule(event: GameEvent, moods: u8, chance: u16, msg: GbaStr) -> BarkRule {
    BarkRule {
        event,
        moods,
        chance,
        msg,
    }
}

//chances for rules matching the same (event, mood) stack cumulatively against
//one roll: pct(20) + pct(40) → 20% first, 40% second, 40% silence.
//keep each combo's total <= 100%; anything past 256 can never be picked
static GBA_BARKS: &[BarkRule] = &[
    rule(GameEvent::StartOfGame, ANY, pct(42), b"LET'S HAVE FUN"),
    rule(GameEvent::StartOfGame, ANY, pct(22), b"LET'S GO!"),
    rule(GameEvent::StartOfGame, ANY, pct(32), b"GOOD LUCK!"),
    rule(GameEvent::StartOfGame, ANY, pct(4), b"I AM A CHESS MASTER!"),
    rule(
        GameEvent::PlayerTookPiece,
        HAPPY,
        pct(70),
        b"HA, JUST YOU WAIT",
    ),
    rule(GameEvent::PlayerTookPiece, SAD, pct(70), b"NOOO.."),
    rule(GameEvent::PlayerTookPiece, ANGRY, pct(70), b"COME ON!"),
    rule(GameEvent::PlayerTookPiece, EXCITED, pct(70), b"HEY!"),
    rule(GameEvent::NpcTookPiece, HAPPY, pct(70), b"GOT YOU"),
    rule(GameEvent::NpcTookPiece, SAD, pct(70), b"I WILL WIN"),
    rule(
        GameEvent::NpcTookPiece,
        ANGRY,
        pct(70),
        b"I'M COMING FOR YOU",
    ),
    rule(GameEvent::NpcTookPiece, EXCITED, pct(70), b"YES!"),
    rule(
        GameEvent::NoCaptureFor20Turns,
        ANGRY,
        pct(70),
        b"STOP MESSING ABOUT",
    ),
    rule(GameEvent::PlayerWin, HAPPY, pct(70), b"CONGRATS!"),
    rule(
        GameEvent::PlayerWin,
        EXCITED | NEUTRAL,
        pct(70),
        b"LET'S PLAY AGAIN",
    ),
    rule(GameEvent::PlayerWin, SAD, pct(70), b"WHATEVER"),
    rule(GameEvent::PlayerWin, ANGRY, pct(70), b"HOW?"),
    rule(
        GameEvent::PlayerLose,
        NEUTRAL,
        pct(100),
        b"BETTER LUCK NEXT TIME",
    ),
    rule(
        GameEvent::PlayerLose,
        HAPPY | EXCITED,
        pct(100),
        b"GOOD GAME!",
    ),
    rule(
        GameEvent::PlayerLose,
        SAD | ANGRY,
        pct(100),
        b"WRECKED, LOSER!",
    ),
];

impl CrownfallNpcKind {
    fn barks(self) -> &'static [BarkRule] {
        match self {
            CrownfallNpcKind::Gba => GBA_BARKS,
        }
    }
}

pub(super) fn message_for(
    rng_num: u8,
    npc_kind: CrownfallNpcKind,
    mood: Mood,
    event: GameEvent,
) -> Option<GbaStr> {
    let mut threshold: u16 = 0;
    for r in npc_kind.barks() {
        if r.event == event && r.moods & mood.bit() != 0 {
            threshold += r.chance;
            if (rng_num as u16) < threshold {
                return Some(r.msg);
            }
        }
    }
    None
}
