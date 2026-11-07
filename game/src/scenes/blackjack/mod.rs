mod card;
mod lights;
mod logic;

use crate::Money;
use crate::palettes::PaletteKind;
use crate::scenes::SceneAction;
use crate::scenes::blackjack::card::*;
use crate::scenes::blackjack::lights::*;
use crate::scenes::blackjack::logic::*;
use crate::sound_controller::{Bgm, SoundController, SoundEffect};
use agb::display::object::Tag;
use agb::display::tiled::{RegularBackground, RegularBackgroundSize, TileFormat};
use agb::display::{GraphicsFrame, Priority};
use agb::fixnum::{Vector2D, vec2};
use agb::input::{Button, ButtonController};
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::backgrounds::create_filled_bg;
use agb_eb_ext::gfx::{ShowSprite, ShowTag};
use alloc::format;
use gba_agb_font_renderer::prelude::TextRenderer;
use gba_agb_font_renderer::{TextAlign, TextFormat, TextOverflow};
use resources::{FONT_BLACKJACK_MONEY, bg_blackjack, sprites_blackjack};

const POS_LBL_BUTTON_BET: Vector2D<i32> = vec2(14, 134);
const POS_LBL_BUTTON_PLAY: Vector2D<i32> = vec2(214, 134);
const POS_LBL_BUTTON_HIT: Vector2D<i32> = vec2(211, 134);
const POS_LBL_BUTTON_STAND: Vector2D<i32> = vec2(162, 134);
const POS_LBL_BUTTON_FORFEIT: Vector2D<i32> = vec2(79, 134);
const POS_LBL_BUTTON_EXIT: Vector2D<i32> = vec2(84, 134);
const POS_LBL_DISCARD: Vector2D<i32> = vec2(9, 42);
const POS_LBL_DECK: Vector2D<i32> = vec2(9, 88);
const POS_LBL_DEALER: Vector2D<i32> = vec2(66, 42);
const POS_LBL_HAND: Vector2D<i32> = vec2(66, 88);
const POS_LBL_BALANCE: Vector2D<i32> = vec2(177, 52);
const POS_LBL_BET: Vector2D<i32> = vec2(189, 43);
const POS_VAL_BET: Vector2D<i32> = vec2(202, 42);
const POS_VAL_BALANCE: Vector2D<i32> = vec2(202, 51);
const POS_CARDS_DISCARD: Vector2D<i32> = vec2(16, 48);
const POS_CARDS_DECK: Vector2D<i32> = vec2(16, 94);
const POS_HAND_PLAYER: Vector2D<i32> = vec2(67, 94);
const POS_HAND_DEALER: Vector2D<i32> = vec2(67, 48);
const HAND_CARD_SPACING: i32 = 19;
const POS_HIT_ANIM_DEALER: Vector2D<i32> = vec2(46, 42);
const POS_HIT_ANIM_PLAYER: Vector2D<i32> = vec2(46, 88);
const POS_LBL_BUST_DEALER: Vector2D<i32> = vec2(144, 42);
const POS_LBL_BUST_PLAYER: Vector2D<i32> = vec2(144, 88);
const POS_LBL_STAND_DEALER: Vector2D<i32> = vec2(121, 42);
const POS_LBL_STAND_PLAYER: Vector2D<i32> = vec2(121, 88);

const POS_ANIM_RESULT: Vector2D<i32> = vec2(168, 78);
const FRAMES_PER_ANIM_FRAME: usize = 4;

const ANIM_OFFSET: Vector2D<i32> = vec2(-9, 6);
static ANIM_FRAME_OFFSETS: [i32; 3] = [0, 12, 16];
const ANIM_STEP_FRAMES: u8 = 8;
const POST_HIT_PAUSE_FRAMES: u8 = 30;
const INITIAL_DEAL_PAUSE_FRAMES: u8 = 10;

static FORMAT: TextFormat = TextFormat {
    overflow: TextOverflow::Cutoff(27),
    align: TextAlign::Left,
    clear: (28, 6),
};

struct HitAnim {
    turn: Turn,
    card: PlayingCard,
    frame: u8,
    timer: u8,
}

impl HitAnim {
    fn new(turn: Turn, card: PlayingCard) -> Self {
        Self {
            turn,
            card,
            frame: 0,
            timer: 0,
        }
    }
}

//left/right 32x32 halves of a 64x32 result animation, played in lockstep
struct ResultAnim {
    left: &'static Tag,
    right: &'static Tag,
    frame: usize,
    timer: usize,
}

impl ResultAnim {
    fn new(left: &'static Tag, right: &'static Tag) -> Self {
        Self {
            left,
            right,
            frame: 0,
            timer: 0,
        }
    }

    fn update(&mut self) {
        self.timer += 1;
        if self.timer >= FRAMES_PER_ANIM_FRAME {
            self.timer = 0;
            if self.frame < self.left.sprites().len() - 1 {
                self.frame += 1;
            }
        }
    }

    fn show(&self, frame: &mut GraphicsFrame) {
        self.left.show(self.frame, POS_ANIM_RESULT, frame);
        self.right
            .show(self.frame, POS_ANIM_RESULT + vec2(32, 0), frame);
    }
}

enum BlackjackGameState {
    Betting,
    Playing {
        hit_anim: Option<HitAnim>,
        post_hit_pause: u8,
        initial_deals: u8,
    },
    Win,
    Lose,
    PlayerOutOfMoney,
}

pub struct BlackjackState {
    bg_bottom: RegularBackground,
    bg_ui: RegularBackground,
    bg_text: RegularBackground,
    light_state: LightState,
    game: BlackjackGame,
    game_state: BlackjackGameState,
    result_anim: Option<ResultAnim>,
    rng: RandomNumberGenerator,
    text_renderer: TextRenderer,
}

impl BlackjackState {
    pub fn new(mut rng: RandomNumberGenerator, player_balance: Money) -> Self {
        let deck = CardDeck::new(&mut rng);
        let mut state = Self {
            bg_bottom: create_filled_bg(&bg_blackjack::bottom, Priority::P3),
            bg_ui: create_filled_bg(&bg_blackjack::ui, Priority::P1),
            bg_text: RegularBackground::new(
                Priority::P0,
                RegularBackgroundSize::Background32x32,
                TileFormat::FourBpp,
            ),
            light_state: LightState::chase(),
            game: BlackjackGame::new(deck, player_balance),
            game_state: BlackjackGameState::Betting,
            result_anim: None,
            rng,
            text_renderer: TextRenderer::default(),
        };
        state.redraw_balance_text();
        state.redraw_bet_text();
        state
    }
}

impl BlackjackState {
    pub fn init(&self, frame: &mut GraphicsFrame, sound_controller: &mut SoundController) {
        PaletteKind::Blackjack.update(frame);
        sound_controller.play_bgm(Bgm::BlackjackStart);
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        self.bg_ui.show(frame);
        self.bg_text.show(frame);
        self.bg_bottom.show(frame);
        self.light_state.show(frame);

        match &self.game_state {
            BlackjackGameState::Betting => self.show_betting(frame),
            BlackjackGameState::Playing {
                hit_anim,
                initial_deals,
                ..
            } => self.show_playing(hit_anim, *initial_deals > 0, frame),
            BlackjackGameState::Win | BlackjackGameState::Lose => {
                self.show_result(&sprites_blackjack::BJ_PLAY, POS_LBL_BUTTON_PLAY, frame);
                draw_lbl_text(POS_LBL_BUTTON_EXIT, &sprites_blackjack::BJ_EXIT, frame);
            }
            BlackjackGameState::PlayerOutOfMoney => {
                self.show_result(&sprites_blackjack::BJ_EXIT, POS_LBL_BUTTON_EXIT, frame);
            }
        }
    }

    fn show_betting(&self, frame: &mut GraphicsFrame) {
        draw_lbl_text(POS_LBL_BALANCE, &sprites_blackjack::BJ_BALANCE, frame);
        draw_lbl_text(POS_LBL_BET, &sprites_blackjack::BJ_BET, frame);
        draw_lbl_text(POS_LBL_BUTTON_BET, &sprites_blackjack::BJ_BET, frame);
        draw_lbl_text(POS_LBL_BUTTON_PLAY, &sprites_blackjack::BJ_DEAL, frame);
        draw_lbl_text(POS_LBL_BUTTON_EXIT, &sprites_blackjack::BJ_EXIT, frame);
    }

    fn show_playing(&self, hit_anim: &Option<HitAnim>, dealing: bool, frame: &mut GraphicsFrame) {
        let game = &self.game;
        draw_lbl_text(POS_LBL_BALANCE, &sprites_blackjack::BJ_BALANCE, frame);
        draw_lbl_text(POS_LBL_BET, &sprites_blackjack::BJ_BET, frame);
        draw_lbl_text(
            POS_LBL_BUTTON_FORFEIT,
            &sprites_blackjack::BJ_FORFEIT,
            frame,
        );
        if !dealing && game.turn() == Turn::Player && game.player_status() == HandStatus::Active {
            draw_lbl_text(POS_LBL_BUTTON_HIT, &sprites_blackjack::BJ_HIT, frame);
            draw_lbl_text(POS_LBL_BUTTON_STAND, &sprites_blackjack::BJ_STAND, frame);
        }
        self.show_board(frame);

        if let Some(hit_anim) = hit_anim {
            let at = match hit_anim.turn {
                Turn::Player => POS_HIT_ANIM_PLAYER,
                Turn::Dealer => POS_HIT_ANIM_DEALER,
            };
            draw_hit_anim(at, hit_anim.frame, frame);
        }
    }

    fn show_board(&self, frame: &mut GraphicsFrame) {
        let game = &self.game;
        draw_deck(POS_CARDS_DECK, game.deck_count(), frame);
        draw_deck(POS_CARDS_DISCARD, game.discard_count(), frame);
        draw_lbl_text(POS_LBL_DECK, &sprites_blackjack::BJ_DECK, frame);
        draw_lbl_text(POS_LBL_DISCARD, &sprites_blackjack::BJ_DISCARD, frame);
        draw_lbl_text(POS_LBL_HAND, &sprites_blackjack::BJ_HAND, frame);
        draw_lbl_text(POS_LBL_DEALER, &sprites_blackjack::BJ_DEALER, frame);
        draw_hand(POS_HAND_PLAYER, game.player_hand(), frame);
        draw_hand(POS_HAND_DEALER, game.dealer_hand(), frame);

        draw_hand_status(
            game.player_status(),
            POS_LBL_STAND_PLAYER,
            POS_LBL_BUST_PLAYER,
            frame,
        );
        draw_hand_status(
            game.dealer_status(),
            POS_LBL_STAND_DEALER,
            POS_LBL_BUST_DEALER,
            frame,
        );
    }

    fn show_result(&self, continue_lbl: &Tag, lbl_pos: Vector2D<i32>, frame: &mut GraphicsFrame) {
        draw_lbl_text(POS_LBL_BALANCE, &sprites_blackjack::BJ_BALANCE, frame);
        draw_lbl_text(lbl_pos, continue_lbl, frame);
        self.show_board(frame);
        if let Some(anim) = &self.result_anim {
            anim.show(frame);
        }
    }

    pub fn update(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<SceneAction> {
        self.light_state.update();

        match &self.game_state {
            BlackjackGameState::Betting => {
                return self.update_betting(button_controller, sound_controller);
            }
            BlackjackGameState::Playing { .. } => {
                return self.update_playing(button_controller, sound_controller);
            }
            BlackjackGameState::Win | BlackjackGameState::Lose => {
                return self.update_result(button_controller);
            }
            BlackjackGameState::PlayerOutOfMoney => {
                if let Some(anim) = &mut self.result_anim {
                    anim.update();
                }
                if button_controller.is_just_pressed(Button::Select) {
                    return Some(SceneAction::Menu);
                }
            }
        }

        None
    }

    fn update_betting(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<SceneAction> {
        let lower = button_controller.is_just_pressed(Button::L);
        let raise = button_controller.is_just_pressed(Button::R);
        if lower || raise {
            let accepted = if lower {
                self.game.lower_bet()
            } else {
                self.game.raise_bet()
            };
            let sfx = if accepted {
                SoundEffect::BlackjackBet
            } else {
                SoundEffect::BlackjackBuzz
            };
            sound_controller.play_sfx(sfx);
            self.redraw_bet_text();
        } else if button_controller.is_just_pressed(Button::A) {
            sound_controller.play_sfx(SoundEffect::BlackjackStart);
            if self.game.needs_shuffle() {
                self.game.replace_deck(CardDeck::new(&mut self.rng));
            }
            self.game.start_round();
            self.game_state = BlackjackGameState::Playing {
                hit_anim: None,
                post_hit_pause: 0,
                initial_deals: INITIAL_DEAL_COUNT,
            };
            self.redraw_balance_text();
        } else if button_controller.is_just_pressed(Button::Select) {
            return Some(SceneAction::Menu);
        }

        None
    }

    fn update_playing(
        &mut self,
        button_controller: &ButtonController,
        sound_controller: &mut SoundController,
    ) -> Option<SceneAction> {
        let outcome = {
            let game = &mut self.game;
            let BlackjackGameState::Playing {
                hit_anim,
                post_hit_pause,
                initial_deals,
            } = &mut self.game_state
            else {
                return None;
            };

            if let Some(anim) = hit_anim {
                anim.timer += 1;
                if anim.timer >= ANIM_STEP_FRAMES {
                    anim.timer = 0;
                    anim.frame += 1;
                    if anim.frame as usize >= ANIM_FRAME_OFFSETS.len() {
                        let card = anim.card;
                        let landed_turn = anim.turn;
                        *hit_anim = None;
                        game.land_card(landed_turn, card);
                        sound_controller.play_sfx(SoundEffect::BlackjackCard);
                        *post_hit_pause = if *initial_deals > 0 {
                            INITIAL_DEAL_PAUSE_FRAMES
                        } else {
                            POST_HIT_PAUSE_FRAMES
                        };
                    }
                }
                None
            } else if *post_hit_pause > 0 {
                *post_hit_pause -= 1;
                None
            } else if *initial_deals > 0 {
                *hit_anim = Some(HitAnim::new(game.initial_deal_target(), game.draw_card()));
                *initial_deals -= 1;
                None
            } else if let Some(natural) = game.natural_outcome() {
                Some(natural)
            } else if game.turn() == Turn::Player && game.player_status() == HandStatus::Active {
                if button_controller.is_just_pressed(Button::A) && game.player_can_hit() {
                    sound_controller.play_sfx(SoundEffect::BlackjackButton);
                    *hit_anim = Some(HitAnim::new(Turn::Player, game.draw_card()));
                    None
                } else if button_controller.is_just_pressed(Button::B) {
                    sound_controller.play_sfx(SoundEffect::BlackjackButton);
                    game.player_stand();
                    None
                } else if button_controller.is_just_pressed(Button::Select) {
                    Some(RoundOutcome::Forfeit)
                } else {
                    None
                }
            } else if let Some(bust) = game.bust_outcome() {
                Some(bust)
            } else if game.turn() == Turn::Dealer {
                if game.dealer_wants_card() {
                    *hit_anim = Some(HitAnim::new(Turn::Dealer, game.draw_card()));
                    None
                } else {
                    Some(game.dealer_stand())
                }
            } else {
                None
            }
        };

        if let Some(outcome) = outcome {
            self.resolve_round(outcome, sound_controller);
        }

        None
    }

    fn resolve_round(&mut self, outcome: RoundOutcome, sound_controller: &mut SoundController) {
        let result = self.game.resolve_round(outcome);

        self.game_state = if result.credit > 0 {
            if outcome == RoundOutcome::Push {
                sound_controller.play_bgm(Bgm::BlackjackDraw);
            } else {
                self.light_state = LightState::flashing();
                sound_controller.play_bgm(Bgm::BlackjackWin);
            }
            BlackjackGameState::Win
        } else {
            self.light_state = LightState::Off;
            sound_controller.play_bgm(Bgm::BlackjackLose);
            BlackjackGameState::Lose
        };

        use sprites_blackjack::*;
        let tags = match outcome {
            RoundOutcome::PlayerBust => Some((&BJ_PLAYER_BUST_LEFT, &BJ_PLAYER_BUST_RIGHT)),
            RoundOutcome::DealerBust | RoundOutcome::PlayerHigher if result.player_had_21 => {
                Some((&BJ_21_LEFT, &BJ_21_RIGHT))
            }
            RoundOutcome::DealerBust => Some((&BJ_DEALER_BUST_LEFT, &BJ_DEALER_BUST_RIGHT)),
            RoundOutcome::PlayerHigher => Some((&BJ_YOU_WIN_LEFT, &BJ_YOU_WIN_RIGHT)),
            RoundOutcome::PlayerNatural => Some((&BJ_NATURAL_LEFT, &BJ_NATURAL_RIGHT)),
            RoundOutcome::Push => Some((&BJ_DRAW_LEFT, &BJ_DRAW_RIGHT)),
            RoundOutcome::DealerHigher => Some((&BJ_DEALER_WINS_LEFT, &BJ_DEALER_WINS_RIGHT)),
            RoundOutcome::Forfeit => None,
        };
        self.result_anim = tags.map(|(left, right)| ResultAnim::new(left, right));

        self.redraw_balance_text();
    }

    fn update_result(&mut self, button_controller: &ButtonController) -> Option<SceneAction> {
        if let Some(anim) = &mut self.result_anim {
            anim.update();
        }
        if button_controller.is_just_pressed(Button::Select) {
            return Some(SceneAction::Menu);
        }
        if button_controller.is_just_pressed(Button::A) {
            self.light_state = LightState::chase();
            self.result_anim = None;
            self.game.discard_hands();
            if self.game.is_out_of_money() {
                self.game_state = BlackjackGameState::PlayerOutOfMoney;
                self.result_anim = Some(ResultAnim::new(
                    &sprites_blackjack::BJ_OUT_OF_MONEY_LEFT,
                    &sprites_blackjack::BJ_OUT_OF_MONEY_RIGHT,
                ));
            } else {
                self.game.reset_bet();
                self.game_state = BlackjackGameState::Betting;
                self.redraw_bet_text();
            }
        }
        None
    }

    fn redraw_bet_text(&mut self) {
        self.text_renderer.draw_text(
            format!("{:05}", self.game.bet()).as_bytes(),
            &FONT_BLACKJACK_MONEY,
            &mut self.bg_text,
            POS_VAL_BET,
            &FORMAT,
        );
    }

    fn redraw_balance_text(&mut self) {
        self.text_renderer.draw_text(
            format!("{:05}", self.game.balance()).as_bytes(),
            &FONT_BLACKJACK_MONEY,
            &mut self.bg_text,
            POS_VAL_BALANCE,
            &FORMAT,
        );
    }
}

#[inline]
fn draw_lbl_text(at: Vector2D<i32>, tag: &Tag, frame: &mut GraphicsFrame) {
    tag.sprites().iter().enumerate().for_each(|(i, sprite)| {
        let pos = at + vec2((i as i32) * 16, 0);
        sprite.show(pos, frame);
    });
}

fn draw_hand_status(
    status: HandStatus,
    stand_at: Vector2D<i32>,
    bust_at: Vector2D<i32>,
    frame: &mut GraphicsFrame,
) {
    match status {
        HandStatus::Active => {}
        HandStatus::Stand => draw_lbl_text(stand_at, &sprites_blackjack::BJ_STAND, frame),
        HandStatus::Bust => draw_lbl_text(bust_at, &sprites_blackjack::BJ_BUST, frame),
    }
}

fn draw_deck(at: Vector2D<i32>, count: u8, frame: &mut GraphicsFrame) {
    let sides = if count == 0 {
        return;
    } else if count == 1 {
        0
    } else if count < 20 {
        1
    } else if count < 34 {
        2
    } else {
        3
    };
    sprites_blackjack::BJ_C_BACK.show(0, at, frame);
    for i in 0..sides {
        let pos = at - vec2((i + 1) * 2, 0);
        sprites_blackjack::BJ_CARD_EDGE.show(0, pos, frame);
    }
}

fn draw_hand(at: Vector2D<i32>, cards: &[PlayingCard], frame: &mut GraphicsFrame) {
    cards.iter().enumerate().for_each(|(i, c)| {
        let pos = at + vec2((i as i32) * HAND_CARD_SPACING, 0);
        c.sprite().show(pos, frame);
    })
}

fn draw_hit_anim(at: Vector2D<i32>, idx: u8, frame: &mut GraphicsFrame) {
    let idx = idx as usize;
    sprites_blackjack::BJ_HIT_CARD.show(0, at, frame);
    sprites_blackjack::BJ_CARD_ANIM.show(
        idx,
        at + ANIM_OFFSET + vec2(ANIM_FRAME_OFFSETS[idx], 0),
        frame,
    );
}
