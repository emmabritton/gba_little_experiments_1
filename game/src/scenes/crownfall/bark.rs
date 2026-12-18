use super::npcs::{CrownfallNpc, CrownfallNpcKind, GameEvent, Mood, message_for};
use super::{AI_PLAYER, HUMAN, SPEECH_BUBBLE_START, SPEECH_FORMAT};
use crate::PALETTE_FONT;
use crate::sound_controller::{SoundController, SoundEffect};
use crate::{CHAR_SPACING, GbaStr, LINE_SPACING};
use agb::display::tiled::{RegularBackground, RegularBackgroundSize, TileFormat, TileSetting};
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Vector2D, vec2};
use agb::rng::RandomNumberGenerator;
use alloc::vec::Vec;
use eb_crownfall_engine::{
    CrownfallBoardState, CrownfallGame, CrownfallGameState, CrownfallPieceKind, CrownfallTurnResult,
};
use gba_agb_font_renderer::prelude::{AgbFont, PrintableFont, TypewriterRenderer};
use resources::{FONT_BLACKJACK_BLACK, bg_crownfall};

const FONT: &PrintableFont = &FONT_BLACKJACK_BLACK;

const BUBBLE_WRAP_PX: u32 = 48;
const BUBBLE_MAX_INTERIOR: Vector2D<i32> = vec2(7, 5);
const VOICE_FRAMES: u8 = 4;
const LINGER_FRAMES: u16 = 300;
const NO_CAPTURE_BARK_INTERVAL: u16 = 20;

#[derive(Debug)]
enum BarkPhase {
    Idle,
    Talking { voice_timer: u8 },
    Linger { frames: u16 },
}

pub(super) struct CrownfallBarker {
    bg_bubble: RegularBackground,
    typewriter: TypewriterRenderer,
    phase: BarkPhase,
    pub(super) mood: Mood,
    bubble_size: Vector2D<i32>,
    knights_fired: bool,
    prev_counts: (i32, i32),
    rng: RandomNumberGenerator,
}

impl CrownfallBarker {
    pub(super) fn new(rng: RandomNumberGenerator, board: &CrownfallBoardState) -> Self {
        Self {
            bg_bubble: RegularBackground::new(
                Priority::P1,
                RegularBackgroundSize::Background32x32,
                TileFormat::FourBpp,
            ),
            typewriter: TypewriterRenderer::new(1, VOICE_FRAMES, &SPEECH_FORMAT),
            phase: BarkPhase::Idle,
            mood: Mood::Neutral,
            bubble_size: vec2(0, 0),
            knights_fired: false,
            prev_counts: count_material(board),
            rng,
        }
    }

    pub(super) fn on_game_start(&mut self, npc: &CrownfallNpc) {
        self.roll_and_bark(npc, GameEvent::StartOfGame);
    }

    pub(super) fn on_turn_result(
        &mut self,
        game: &CrownfallGame,
        npc: &CrownfallNpc,
        result: Option<CrownfallTurnResult>,
    ) {
        let counts = count_material(&game.board);
        let material_event = match result {
            Some(CrownfallTurnResult::Capture { .. })
            | Some(CrownfallTurnResult::Victory { .. }) => {
                if counts.0 < self.prev_counts.0 {
                    Some(GameEvent::PlayerTookPiece)
                } else if counts.1 < self.prev_counts.1 {
                    let player_knights = game
                        .board
                        .cells()
                        .iter()
                        .flatten()
                        .filter(|p| {
                            p.player() == HUMAN && matches!(p.kind(), CrownfallPieceKind::Knight)
                        })
                        .count();
                    if player_knights == 0 && !self.knights_fired {
                        self.knights_fired = true;
                        Some(GameEvent::TookAllPlayerKnights)
                    } else {
                        Some(GameEvent::NpcTookPiece)
                    }
                } else {
                    None
                }
            }
            Some(CrownfallTurnResult::PieceMove { .. }) => (game.moves_since_capture > 0
                && game
                    .moves_since_capture
                    .is_multiple_of(NO_CAPTURE_BARK_INTERVAL))
            .then_some(GameEvent::NoCaptureFor20Turns),
            _ => None,
        };
        let event = match &game.state {
            CrownfallGameState::Victory(winner, _) => Some(if *winner == HUMAN {
                GameEvent::PlayerWin
            } else {
                GameEvent::PlayerLose
            }),
            CrownfallGameState::Draw(_) => Some(GameEvent::Draw),
            CrownfallGameState::Playing(_) => material_event,
        };
        self.prev_counts = counts;
        self.mood = compute_mood(counts, material_event, npc.mood_bias);
        if let Some(event) = event {
            self.roll_and_bark(npc, event);
        }
    }

    fn roll_and_bark(&mut self, npc: &CrownfallNpc, event: GameEvent) {
        let rng_num = (self.rng.next_i32() & 0xFF) as u8;
        if let Some(msg) = message_for(rng_num, npc.kind, self.mood, event) {
            self.start_bark(msg);
        }
    }

    fn start_bark(&mut self, msg: GbaStr) {
        self.teardown();

        let mut wrapped: Vec<u8> = msg.to_vec();
        FONT.word_wrap_in_place(&mut wrapped, BUBBLE_WRAP_PX, CHAR_SPACING);
        let (w, h) = FONT.size_of(&wrapped, None, CHAR_SPACING, LINE_SPACING);
        let interior = vec2(
            ((w as i32 + 7) >> 3).clamp(1, BUBBLE_MAX_INTERIOR.x),
            ((h as i32 + 7) >> 3).clamp(1, BUBBLE_MAX_INTERIOR.y),
        );
        self.bubble_size = interior + vec2(2, 2);

        let data = &bg_crownfall::bubble;
        for y in 0..self.bubble_size.y {
            for x in 0..self.bubble_size.x {
                let last_x = x == self.bubble_size.x - 1;
                let last_y = y == self.bubble_size.y - 1;
                let idx = match (x == 0, last_x, y == 0, last_y) {
                    (true, _, true, _) => 0,
                    (_, true, true, _) => 2,
                    (_, _, true, _) => 1,
                    (true, _, _, true) => 6,
                    (_, true, _, true) => 8,
                    (_, _, _, true) => 7,
                    (true, _, _, _) => 3,
                    (_, true, _, _) => 5,
                    _ => 4,
                };
                self.bg_bubble.set_tile(
                    SPEECH_BUBBLE_START + vec2(x, y),
                    &data.tiles,
                    data.tile_settings[idx],
                );
            }
        }

        self.typewriter
            .load_text(&wrapped, SPEECH_BUBBLE_START * 8 + vec2(8, 9));
        self.phase = BarkPhase::Talking { voice_timer: 0 };
    }

    fn teardown(&mut self) {
        self.typewriter.clear(FONT);
        for y in 0..self.bubble_size.y {
            for x in 0..self.bubble_size.x {
                self.bg_bubble.set_tile(
                    SPEECH_BUBBLE_START + vec2(x, y),
                    &bg_crownfall::bubble.tiles,
                    TileSetting::BLANK,
                );
            }
        }
        self.bubble_size = vec2(0, 0);
        self.phase = BarkPhase::Idle;
    }

    pub(super) fn update(
        &mut self,
        npc: &CrownfallNpc,
        bg_text: &mut RegularBackground,
        sound_controller: &mut SoundController,
    ) {
        enum Next {
            Stay,
            Linger,
            Teardown,
        }
        let mut next = Next::Stay;
        match &mut self.phase {
            BarkPhase::Idle => {}
            BarkPhase::Talking { voice_timer } => {
                if !self.typewriter.is_complete() {
                    *voice_timer += 1;
                    if *voice_timer >= VOICE_FRAMES {
                        *voice_timer = 0;
                        sound_controller.play_sfx(voice_for(npc.kind, self.mood));
                    }
                }
                self.typewriter.update();
                self.typewriter.draw(FONT, bg_text, PALETTE_FONT);
                if self.typewriter.is_complete() {
                    next = Next::Linger;
                }
            }
            BarkPhase::Linger { frames } => {
                *frames += 1;
                if *frames >= LINGER_FRAMES {
                    next = Next::Teardown;
                }
            }
        }
        match next {
            Next::Stay => {}
            Next::Linger => self.phase = BarkPhase::Linger { frames: 0 },
            Next::Teardown => self.teardown(),
        }
    }

    pub(super) fn show(&self, frame: &mut GraphicsFrame) {
        self.bg_bubble.show(frame);
    }
}

//returns (npc, player) piece counts, crowns excluded
fn count_material(board: &CrownfallBoardState) -> (i32, i32) {
    let mut npc = 0;
    let mut player = 0;
    for piece in board.cells().iter().flatten() {
        if !matches!(piece.kind(), CrownfallPieceKind::Crown) {
            if piece.player() == AI_PLAYER {
                npc += 1;
            } else {
                player += 1;
            }
        }
    }
    (npc, player)
}

fn compute_mood(counts: (i32, i32), event: Option<GameEvent>, mood_bias: u8) -> Mood {
    let mut score = counts.0 - counts.1;
    score += match event {
        Some(GameEvent::NpcTookPiece) => 1,
        Some(GameEvent::PlayerTookPiece) => -1,
        Some(GameEvent::TookAllPlayerKnights) => 2,
        _ => 0,
    };
    if score >= 2 {
        if mood_bias >= 128 {
            Mood::Excited
        } else {
            Mood::Happy
        }
    } else if score <= -2 {
        if mood_bias < 128 {
            Mood::Angry
        } else {
            Mood::Sad
        }
    } else {
        Mood::Neutral
    }
}

fn voice_for(kind: CrownfallNpcKind, mood: Mood) -> SoundEffect {
    let voice = kind.voice();
    match mood {
        Mood::Happy | Mood::Excited => voice.positive,
        Mood::Neutral => voice.neutral,
        Mood::Sad | Mood::Angry => voice.negative,
    }
}
