mod bark;
pub mod npcs;

use crate::palettes::PaletteKind;
use crate::progress::{Achievement, set_achievement};
use crate::scenes::SceneAction;
use crate::scenes::crownfall::bark::*;
use crate::scenes::crownfall::npcs::*;
use crate::sound_controller::{Bgm, SoundController, SoundEffect};
use agb::display::object::Sprite;
use agb::display::tiled::{RegularBackground, RegularBackgroundSize, TileFormat};
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Vector2D, vec2};
use agb::input::{Button, ButtonController};
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::backgrounds::create_filled_bg;
use agb_eb_ext::gfx::ShowSprite;
use agb_eb_ext::prelude::ShowTag;
use alloc::vec;
use alloc::vec::Vec;
use eb_crownfall_engine::ai::{CrownfallDifficulty, CrownfallPersonality, CrownfallSearcher};
use eb_crownfall_engine::*;
use gba_agb_font_renderer::prelude::TextRenderer;
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::{FONT_WHITE, bg_crownfall, sprites_crownfall};

const HUMAN: CrownfallPlayerKind = CrownfallPlayerKind::White;
const AI_PLAYER: CrownfallPlayerKind = CrownfallPlayerKind::Black;

const AI_THINK_FRAMES: u8 = 20;
const AI_MOVE_ANIM_FRAMES: u8 = 45;
const MOVE_ANIM_FRAMES: u8 = 12;
const CAPTURE_ANIM_FRAMES: u8 = 40;
const END_ANIM_FRAMES: u8 = 90;
const CELL_SIZE: i32 = 16;

//pixels
const NPC_NAME: Vector2D<i32> = vec2(162, 6);
const NPC_PORTRAIT: Vector2D<i32> = vec2(162, 21);
const PC_NAME: Vector2D<i32> = vec2(162, 147);
const PC_PORTRAIT: Vector2D<i32> = vec2(162, 107);

//tiles
const SPEECH_BUBBLE_START: Vector2D<i32> = vec2(21, 7);

const NAME_FORMAT: TextFormat = TextFormat {
    overflow: TextOverflow::Nothing,
    align: TextAlign::Left,
    clear: (74, 9),
};

const SPEECH_FORMAT: TextFormat = TextFormat {
    overflow: TextOverflow::Wrap(66, true),
    align: TextAlign::Left,
    clear: (70, 50),
};

#[derive(Debug)]
enum PostAnim {
    PlayerTurn(CrownfallBoardCell),
    AiTurn,
    End(SceneAction),
}

#[derive(Debug)]
enum TurnState {
    PlayerSelecting {
        cursor: CrownfallBoardCell,
    },
    PlayerMoving {
        from: CrownfallBoardCell,
        cursor: CrownfallBoardCell,
        valid: Vec<CrownfallBoardCell>,
        capture: Option<MoveCapturePreview>,
    },
    Animating {
        cells: Vec<CrownfallBoardCell>,
        frames: u8,
        next: PostAnim,
    },
    AiCalculating {
        frames: u8,
    },
    AiMoveAnimation {
        action: CrownfallPlayerAction,
        from: CrownfallBoardCell,
        to: CrownfallBoardCell,
        frames: u8,
    },
}

pub struct CrownfallState {
    game: CrownfallGame,
    ai: CrownfallSearcher,
    turn: TurnState,
    //destination of the player's last move, the cursor returns here on their turn
    last_player_dest: CrownfallBoardCell,
    depth: u8,
    personality: CrownfallPersonality,
    npc: CrownfallNpc,
    bg: RegularBackground,
    bg_text: RegularBackground,
    cursor_spr: &'static Sprite,
    move_spr: &'static Sprite,
    valid_spr: &'static Sprite,
    will_capture: &'static Sprite,
    barker: CrownfallBarker,
}

impl CrownfallState {
    pub fn new(npc: CrownfallNpc, rng: RandomNumberGenerator) -> Self {
        let game = CrownfallGame::new(npc.rules);
        let variant = game.board.variant();
        let mid = variant.length() / 2;
        let start_cursor = CrownfallBoardCell::new_coord(mid, mid + 2, variant);

        let bg = match npc.rules.board {
            CrownfallBoardVariant::Mini => create_filled_bg(&bg_crownfall::mini, Priority::P2),
            CrownfallBoardVariant::Normal => create_filled_bg(&bg_crownfall::normal, Priority::P2),
            CrownfallBoardVariant::Grand => create_filled_bg(&bg_crownfall::grand, Priority::P2),
        };

        let mut bg_text = RegularBackground::new(
            Priority::P0,
            RegularBackgroundSize::Background32x32,
            TileFormat::FourBpp,
        );

        let mut text_renderer = TextRenderer::default();
        text_renderer.draw_text(b"Player", &FONT_WHITE, &mut bg_text, PC_NAME, &NAME_FORMAT);
        text_renderer.draw_text(npc.name, &FONT_WHITE, &mut bg_text, NPC_NAME, &NAME_FORMAT);

        let mut barker = CrownfallBarker::new(rng, &game.board);
        barker.on_game_start(&npc);

        Self {
            bg_text,
            game,
            ai: CrownfallSearcher::new(),
            turn: TurnState::PlayerSelecting {
                cursor: start_cursor,
            },
            last_player_dest: start_cursor,
            depth: npc.difficulty.depth(),
            personality: npc.personality,
            bg,
            cursor_spr: sprites_crownfall::CF_SELECT_BLUE.sprite(0),
            valid_spr: sprites_crownfall::CF_SELECT_GREEN.sprite(0),
            move_spr: sprites_crownfall::CF_ARROW.sprite(0),
            will_capture: sprites_crownfall::CF_CAPTURE.sprite(0),
            npc,
            barker,
        }
    }
}

impl CrownfallState {
    pub fn init(&self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Crownfall.update(frame);
        sound_controller.play_bgm(Bgm::Crownfall);
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg.show(frame);
        self.bg_text.show(frame);
        self.barker.show(frame);
        let face = self.npc.kind.image();
        let portrait = match self.barker.mood {
            Mood::Happy => face.happy,
            Mood::Neutral => face.neutral,
            Mood::Sad => face.sad,
            Mood::Angry => face.angry,
            Mood::Excited => face.excited,
        };
        portrait.show(NPC_PORTRAIT, frame);
        let variant = self.game.board.variant();

        sprites_crownfall::CROWNFALL_PLAYER_CROWN.show(0, PC_PORTRAIT, frame);

        match &self.turn {
            TurnState::PlayerSelecting { cursor } => {
                self.cursor_spr.show(cell_pos(*cursor, variant), frame);
            }
            TurnState::PlayerMoving {
                from,
                cursor,
                valid,
                capture,
            } => {
                self.move_spr.show(cell_pos(*cursor, variant), frame);
                for cell in valid {
                    self.valid_spr.show(cell_pos(*cell, variant), frame);
                }
                self.cursor_spr.show(cell_pos(*from, variant), frame);
                if let Some(preview) = capture {
                    for cell in &preview.captured {
                        self.will_capture.show(cell_pos(*cell, variant), frame);
                    }
                    if matches!(
                        preview.mover_captured,
                        MoverCaptured::SpyTrap | MoverCaptured::CrownTrap
                    ) {
                        self.will_capture.show(cell_pos(*cursor, variant), frame);
                    }
                }
            }
            TurnState::Animating { cells, frames, .. } => {
                if (*frames >> 3) & 1 == 0 {
                    for cell in cells {
                        self.will_capture.show(cell_pos(*cell, variant), frame);
                    }
                }
            }
            TurnState::AiCalculating { .. } => {}
            TurnState::AiMoveAnimation {
                from, to, frames, ..
            } => {
                self.cursor_spr.show(cell_pos(*from, variant), frame);
                if (*frames >> 3) & 1 == 0 {
                    self.move_spr.show(cell_pos(*to, variant), frame);
                }
            }
        }

        draw_board_pieces(&self.game.board, frame);
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<SceneAction> {
        self.barker
            .update(&self.npc, &mut self.bg_text, sound_controller);

        let variant = self.game.board.variant();
        let rules = self.game.rules;
        let mut next_turn: Option<TurnState> = None;

        match &mut self.turn {
            TurnState::PlayerSelecting { cursor } => {
                if let Some(moved) = move_cursor(*cursor, variant, button_controller) {
                    *cursor = moved;
                    sound_controller.play_sfx(SoundEffect::CrownfallCursorMove);
                }
                if button_controller.is_just_pressed(Button::A) {
                    let own_piece = matches!(
                        self.game.board.cells()[cursor.to_index()],
                        Some(piece) if piece.player() == HUMAN
                    );
                    if own_piece {
                        let valid = self.game.board.get_valid_destinations_for(*cursor, rules);
                        if valid.is_empty() {
                            sound_controller.play_sfx(SoundEffect::BlackjackBuzz);
                        } else {
                            sound_controller.play_sfx(SoundEffect::CrownfallCursorSelect);
                            next_turn = Some(TurnState::PlayerMoving {
                                from: *cursor,
                                cursor: *cursor,
                                valid,
                                capture: None,
                            });
                        }
                    } else {
                        sound_controller.play_sfx(SoundEffect::BlackjackBuzz);
                    }
                } else if button_controller.is_just_pressed(Button::Select) {
                    let action = CrownfallPlayerAction::Surrender { player: HUMAN };
                    if let Ok(result) = self.game.apply_action(action) {
                        next_turn = Some(resolve_after_apply(
                            &self.game,
                            result,
                            *cursor,
                            sound_controller,
                            &mut self.barker,
                            &self.npc,
                        ));
                    }
                }
                //todo Button::START => pause menu
            }

            TurnState::PlayerMoving {
                from,
                cursor,
                valid,
                capture,
            } => {
                if let Some(moved) = move_cursor(*cursor, variant, button_controller) {
                    *cursor = moved;
                    sound_controller.play_sfx(SoundEffect::CrownfallCursorMove);
                    *capture = if valid.contains(&moved) {
                        self.game.board.preview_move_captures(*from, moved, rules)
                    } else {
                        None
                    };
                }
                if button_controller.is_just_pressed(Button::B) {
                    sound_controller.play_sfx(SoundEffect::CrownfallCursorCancel);
                    next_turn = Some(TurnState::PlayerSelecting { cursor: *from });
                } else if button_controller.is_just_pressed(Button::A) {
                    if valid.contains(cursor) {
                        let action = CrownfallPlayerAction::Move {
                            player: HUMAN,
                            from: *from,
                            to: *cursor,
                        };
                        match self.game.apply_action(action) {
                            Ok(result) => {
                                self.last_player_dest = *cursor;
                                next_turn = Some(resolve_after_apply(
                                    &self.game,
                                    result,
                                    *cursor,
                                    sound_controller,
                                    &mut self.barker,
                                    &self.npc,
                                ));
                            }
                            //usually CaptureRequired, a capture elsewhere must be taken
                            Err(_) => {
                                sound_controller.play_sfx(SoundEffect::BlackjackBuzz);
                            }
                        }
                    } else {
                        sound_controller.play_sfx(SoundEffect::BlackjackBuzz);
                    }
                }
            }

            TurnState::Animating {
                cells,
                frames,
                next,
            } => {
                *frames += 1;
                let duration = match next {
                    PostAnim::End(_) => END_ANIM_FRAMES,
                    _ if cells.is_empty() => MOVE_ANIM_FRAMES,
                    _ => CAPTURE_ANIM_FRAMES,
                };
                if *frames >= duration {
                    match next {
                        PostAnim::PlayerTurn(cell) => {
                            next_turn = Some(TurnState::PlayerSelecting { cursor: *cell });
                        }
                        PostAnim::AiTurn => {
                            next_turn = Some(TurnState::AiCalculating { frames: 0 });
                        }
                        PostAnim::End(action) => return Some(action.clone()),
                    }
                }
            }

            TurnState::AiCalculating { frames } => {
                *frames += 1;
                if *frames >= AI_THINK_FRAMES {
                    match self
                        .ai
                        .best_move(&self.game, AI_PLAYER, self.depth, self.personality)
                    {
                        Some(action @ CrownfallPlayerAction::Move { from, to, .. }) => {
                            next_turn = Some(TurnState::AiMoveAnimation {
                                action,
                                from,
                                to,
                                frames: 0,
                            });
                        }
                        _ => {
                            let action = CrownfallPlayerAction::Surrender { player: AI_PLAYER };
                            if let Ok(result) = self.game.apply_action(action) {
                                let mid = variant.length() / 2;
                                next_turn = Some(resolve_after_apply(
                                    &self.game,
                                    result,
                                    CrownfallBoardCell::new_coord(mid, mid, variant),
                                    sound_controller,
                                    &mut self.barker,
                                    &self.npc,
                                ));
                            }
                        }
                    }
                }
            }

            TurnState::AiMoveAnimation { action, frames, .. } => {
                *frames += 1;
                if *frames >= AI_MOVE_ANIM_FRAMES {
                    let cursor = self.last_player_dest;
                    match self.game.apply_action(*action) {
                        Ok(result) => {
                            next_turn = Some(resolve_after_apply(
                                &self.game,
                                result,
                                cursor,
                                sound_controller,
                                &mut self.barker,
                                &self.npc,
                            ));
                        }
                        Err(_) => {
                            next_turn = Some(TurnState::PlayerSelecting { cursor });
                        }
                    }
                }
            }
        }

        if let Some(turn) = next_turn {
            self.turn = turn;
        }
        None
    }
}

fn resolve_after_apply(
    game: &CrownfallGame,
    result: Option<CrownfallTurnResult>,
    cursor: CrownfallBoardCell,
    sound_controller: &mut SoundController,
    barker: &mut CrownfallBarker,
    npc: &CrownfallNpc,
) -> TurnState {
    barker.on_turn_result(game, npc, result);
    let cells = match result {
        Some(CrownfallTurnResult::Capture { removed, .. }) => {
            sound_controller.play_sfx(SoundEffect::CrownfallCapture);
            vec![removed]
        }
        Some(CrownfallTurnResult::Victory {
            surrounded_crown, ..
        }) => {
            sound_controller.play_sfx(SoundEffect::CrownfallCapture);
            vec![surrounded_crown]
        }
        Some(CrownfallTurnResult::PieceMove { .. }) => {
            sound_controller.play_sfx(SoundEffect::CrownfallMove);
            vec![]
        }
        None => vec![],
    };
    let next = match &game.state {
        CrownfallGameState::Playing(play_state) => {
            if play_state.player() == HUMAN {
                PostAnim::PlayerTurn(cursor)
            } else {
                PostAnim::AiTurn
            }
        }
        CrownfallGameState::Victory(winner, _) => {
            if *winner == HUMAN {
                match npc.difficulty {
                    CrownfallDifficulty::Easy => set_achievement(Achievement::BeatCrownfallEasy),
                    CrownfallDifficulty::Medium => {
                        set_achievement(Achievement::BeatCrownfallMedium)
                    }
                    CrownfallDifficulty::Hard => set_achievement(Achievement::BeatCrownfallHard),
                    CrownfallDifficulty::VeryHard => {
                        set_achievement(Achievement::BeatCrownfallVeryHard)
                    }
                }
                sound_controller.play_sfx(SoundEffect::CrownfallWin);
                PostAnim::End(SceneAction::Menu)
            } else {
                sound_controller.play_sfx(SoundEffect::CrownfallLose);
                PostAnim::End(SceneAction::Menu)
            }
        }
        CrownfallGameState::Draw(_) => {
            sound_controller.play_sfx(SoundEffect::CrownfallLose);
            PostAnim::End(SceneAction::Menu)
        }
    };
    TurnState::Animating {
        cells,
        frames: 0,
        next,
    }
}

fn move_cursor(
    cursor: CrownfallBoardCell,
    variant: CrownfallBoardVariant,
    button_controller: &ButtonController,
) -> Option<CrownfallBoardCell> {
    let dir: Vector2D<i32> = button_controller.just_pressed_vector();
    if dir.x == 0 && dir.y == 0 {
        return None;
    }
    let (x, y) = cursor.to_coord(variant);
    let len = variant.length() as i32;
    let x = (x as i32 + dir.x).clamp(0, len - 1);
    let y = (y as i32 + dir.y).clamp(0, len - 1);
    let moved = CrownfallBoardCell::new_coord(x as usize, y as usize, variant);
    (moved != cursor).then_some(moved)
}

fn cell_pos(cell: CrownfallBoardCell, variant: CrownfallBoardVariant) -> Vector2D<i32> {
    let (x, y) = cell.to_coord(variant);
    board_offset(variant) + Vector2D::new(x as i32, y as i32) * CELL_SIZE
}

fn draw_board_pieces(board: &CrownfallBoardState, frame: &mut GraphicsFrame) {
    for (i, cell) in board.cells().iter().enumerate() {
        if let Some(piece) = cell {
            let cell = CrownfallBoardCell::new_index(i);
            piece_to_sprite(piece).show(cell_pos(cell, board.variant()), frame);
        }
    }
}

const fn piece_to_sprite(piece: &CrownfallPiece) -> &'static Sprite {
    match (piece.player(), piece.kind()) {
        (CrownfallPlayerKind::White, CrownfallPieceKind::Crown) => {
            sprites_crownfall::CF_WHITE_CROWN.sprite(0)
        }
        (CrownfallPlayerKind::Black, CrownfallPieceKind::Crown) => {
            sprites_crownfall::CF_BLACK_CROWN.sprite(0)
        }
        (CrownfallPlayerKind::White, CrownfallPieceKind::Knight) => {
            sprites_crownfall::CF_WHITE_KNIGHT.sprite(0)
        }
        (CrownfallPlayerKind::Black, CrownfallPieceKind::Knight) => {
            sprites_crownfall::CF_BLACK_KNIGHT.sprite(0)
        }
        (CrownfallPlayerKind::White, CrownfallPieceKind::Spy) => {
            sprites_crownfall::CF_WHITE_SPY.sprite(0)
        }
        (CrownfallPlayerKind::Black, CrownfallPieceKind::Spy) => {
            sprites_crownfall::CF_BLACK_SPY.sprite(0)
        }
        (CrownfallPlayerKind::White, CrownfallPieceKind::Archer) => {
            sprites_crownfall::CF_WHITE_ARCHER.sprite(0)
        }
        (CrownfallPlayerKind::Black, CrownfallPieceKind::Archer) => {
            sprites_crownfall::CF_BLACK_ARCHER.sprite(0)
        }
    }
}

#[inline]
const fn board_offset(variant: CrownfallBoardVariant) -> Vector2D<i32> {
    match variant {
        CrownfallBoardVariant::Mini => vec2(40, 40),
        CrownfallBoardVariant::Normal => vec2(24, 24),
        CrownfallBoardVariant::Grand => vec2(8, 8),
    }
}
