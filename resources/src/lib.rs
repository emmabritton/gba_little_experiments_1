#![no_std]
#![no_main]
#![cfg_attr(test, feature(custom_test_frameworks))]
#![cfg_attr(test, reexport_test_harness_main = "test_main")]
#![cfg_attr(test, test_runner(agb::test_runner::test_runner))]

extern crate alloc;

#[cfg(test)]
#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {
    loop {}
}

use agb::sound::mixer::SoundData;
use agb::{include_aseprite, include_background_gfx, include_wav};
use agb_tracker::{Track, include_xm};
use gba_agb_font_renderer::include_agb_font;

include_background_gfx!(
    pub mod bg_help_cf,
    "000000",
    page => deduplicate "gfx/bg_help.aseprite",
    insets => deduplicate "gfx/bg_help_cf_insets.aseprite",
);

include_background_gfx!(
    pub mod bg_menu,
    "000000",
    fill => deduplicate "gfx/menu_bg.aseprite",
    logo => deduplicate "gfx/menu_logo.aseprite",
    pattern => deduplicate "gfx/menu_mid.aseprite",
);

include_aseprite!(
    pub mod sprites_menu,
    "gfx/spr_menu_selector.aseprite",
    "gfx/spr_menu_audio.aseprite",
    "gfx/spr_menu_cf.aseprite",
    "gfx/spr_menu_lm.aseprite",
    "gfx/spr_menu_bj.aseprite",
);

include_aseprite!(
    pub mod sprites_event,
    "gfx/spr_event_jump.aseprite",
    "gfx/spr_event_avoid.aseprite",
    "gfx/spr_event_follow.aseprite",
    "gfx/spr_event_follow_player.aseprite",
    "gfx/spr_event_tap_at_time.aseprite",
    "gfx/spr_event_sneak.aseprite",
    "gfx/spr_event_sneak_eye.aseprite",
    "gfx/spr_verb_letters.aseprite",
    "gfx/spr_sand_buildup.aseprite",
    "gfx/spr_sand_falling.aseprite",
    "gfx/spr_sand_emptying.aseprite",
    "gfx/spr_hourglass_top.aseprite",
    "gfx/spr_hourglass_bottom.aseprite",
    "gfx/spr_hourglass.aseprite",
    "gfx/spr_hourglass_broken.aseprite",
);

include_background_gfx!(
    pub mod bg_event,
    "000000",
    jump => deduplicate "gfx/bg_event_jump.aseprite",
    avoid => deduplicate "gfx/bg_event_avoid.aseprite",
    tat => deduplicate "gfx/bg_event_tat.aseprite",
    sneak => deduplicate "gfx/bg_event_sneak.aseprite",
    hourglass => deduplicate "gfx/bg_event_timer.aseprite",
    lives => deduplicate "gfx/bg_qe_lives.aseprite",
    fail => deduplicate "gfx/bg_qe_fail.aseprite",
    win => deduplicate "gfx/bg_qe_win.aseprite",
);

include_aseprite!(
    pub mod sprites_crownfall,
    "gfx/spr_crownfall.aseprite",
    "gfx/crownfall_logo_parts.aseprite",
    "gfx/spr_long_selector.aseprite",
    "gfx/spr_menu_lamp.aseprite",
    "gfx/spr_gba.aseprite",
    "gfx/spr_cf_player.aseprite",
);

include_background_gfx!(
    pub mod bg_crownfall,
    "000000",
    normal => deduplicate "gfx/bg_crownfall_normal.aseprite",
    mini => deduplicate "gfx/bg_crownfall_mini.aseprite",
    grand => deduplicate "gfx/bg_crownfall_grand.aseprite",
    menu => deduplicate "gfx/bg_crownfall_menu.aseprite",
    bet => deduplicate "gfx/bg_crownfall_bet.aseprite",
    bubble => deduplicate "gfx/bg_speech_bubble.aseprite",
);

include_aseprite!(
    pub mod sprites_blackjack,
    "gfx/spr_bj_light.aseprite",
    "gfx/spr_blackjack_all_lights.aseprite",
    "gfx/spr_blackjack_cards.aseprite",
    "gfx/spr_blackjack_cards_heart.aseprite",
    "gfx/spr_blackjack_cards_diamond.aseprite",
    "gfx/spr_blackjack_cards_club.aseprite",
    "gfx/spr_blackjack_cards_spade.aseprite",
    "gfx/spr_blackjack_lcd.aseprite",
    "gfx/spr_blackjack_card_side.aseprite",
    "gfx/spr_bj_dealer_bust.aseprite",
    "gfx/spr_bj_dealer_wins.aseprite",
    "gfx/spr_bj_out_of_money.aseprite",
    "gfx/spr_bj_player_bust.aseprite",
    "gfx/spr_bj_you_win.aseprite",
    "gfx/spr_bj_draw.aseprite",
    "gfx/spr_bj_21.aseprite",
    "gfx/spr_bj_natural.aseprite",
);

// Confetti sprites are a greyscale shade map (15 greys, dark to light) that the game
// tints into one palette per confetti colour, so it needs access to the palette.
// `include_aseprite!` keeps that private, so this is the same expansion done by hand.
pub mod sprites_confetti {
    use agb::align_bytes;
    use agb::display::object::{Size, Sprite, Tag};
    use agb::display::{Palette16, Rgb15};

    agb::include_aseprite_inner!(
        "gfx/spr_confetti_large.aseprite",
        "gfx/spr_confetti_small.aseprite",
    );

    const _: () = assert!(
        PALETTES.len() == 1,
        "confetti sprites must share a single 16 colour palette"
    );

    /// The palette the confetti sprites were drawn with, index order is decided by agb
    pub static SHADES: &Palette16 = &PALETTES[0];
}

include_background_gfx!(
    pub mod bg_blackjack,
    "000000",
    ui  => deduplicate "gfx/bg_blackjack.aseprite",
    bottom  => deduplicate "gfx/bg_bj_bottom.aseprite",
);

include_agb_font!(pub FONT_BLACKJACK_MONO_BLACK, "fnt/limited_blocky_3x5_text15.aseprite", monospace, widths = { ' ' = 3 });
include_agb_font!(pub FONT_SEGMENT_WHITE, "fnt/segment_8x8_text15_shadow14.aseprite", widths = { ' ' = 4, '1' = 2, 'I' = 2 }, recolor = {15=14, 14 =0});
include_agb_font!(pub FONT_SEGMENT_MONO_WHITE, "fnt/segment_8x8_text15_shadow14.aseprite", widths = { ' ' = 3 }, monospace=6,recolor = {15=14, 14 =0});
include_agb_font!(pub FONT_BLACKJACK_BLACK, "fnt/limited_blocky_3x5_text15.aseprite", widths = { ' ' = 3 });
include_agb_font!(pub FONT_BLACKJACK_MONEY, "fnt/font_5x7_text15.aseprite", monospace = 5);
include_agb_font!(pub FONT_WHITE, "fnt/font_5x7_text15.aseprite",widths = { ' ' = 2 }, recolor = {15=14});
include_agb_font!(pub FONT_HELP_BODY, "fnt/fantasy_8x10_text15_shadow14.aseprite",widths = { ' ' = 2 }, recolor = {15=14,14=0});

pub static BGM_CROWNFALL: Track = include_xm!("bgm/crownfall_upbeat.xm");
pub static BGM_HELP: Track = include_xm!("bgm/help.xm");
pub static BGM_MENU: Track = include_xm!("bgm/menu.xm");

pub static BGM_QE_START: Track = include_xm!("bgm/first_time.xm");
pub static BGM_QE_WIN: Track = include_xm!("bgm/win.xm");
pub static BGM_QE_WIN_ALL: Track = include_xm!("bgm/win_loop.xm");
pub static BGM_QE_LOSE: Track = include_xm!("bgm/lose.xm");
pub static BGM_QE_LOSE_ALL: Track = include_xm!("bgm/lose_loop.xm");
pub static BGM_QE_GAME: Track = include_xm!("bgm/minigame.xm");

pub static BGM_BJ_WIN: Track = include_xm!("bgm/blackjack_win.xm");
pub static BGM_BJ_LOSE: Track = include_xm!("bgm/blackjack_lose.xm");
pub static BGM_BJ_DRAW: Track = include_xm!("bgm/blackjack_draw.xm");
pub static BGM_BJ_START: Track = include_xm!("bgm/blackjack_start.xm");

pub static SFX_BJ_CARD: SoundData = include_wav!("sfx/blackjack_card.wav");
pub static SFX_BJ_BET: SoundData = include_wav!("sfx/blackjack_bet.wav");
pub static SFX_BJ_BUTTON: SoundData = include_wav!("sfx/blackjack_button.wav");
pub static SFX_BJ_BUZZ: SoundData = include_wav!("sfx/blackjack_buzz.wav");

pub static SFX_CF_MOVE: SoundData = include_wav!("sfx/crownfall_move.wav");
pub static SFX_CF_CAPTURE: SoundData = include_wav!("sfx/crownfall_capture.wav");
pub static SFX_CF_CURSOR_MOVE: SoundData = include_wav!("sfx/crownfall_cursor_move.wav");
pub static SFX_CF_CURSOR_SELECT: SoundData = include_wav!("sfx/crownfall_cursor_select.wav");
pub static SFX_CF_CURSOR_CANCEL: SoundData = include_wav!("sfx/crownfall_cursor_cancel.wav");

pub static SFX_GBA_POSITIVE: SoundData = include_wav!("sfx/gba_positive.wav");
pub static SFX_GBA_NEUTRAL: SoundData = include_wav!("sfx/gba_neutral.wav");
pub static SFX_GBA_NEGATIVE: SoundData = include_wav!("sfx/gba_negative.wav");

pub static SFX_HELP_PAGE: SoundData = include_wav!("sfx/help_page.wav");

//test with `cargo test --package resources`
#[cfg(test)]
mod test {
    use agb::Gba;

    #[test_case]
    fn test_example_lib(_gba: &mut Gba) {
        assert_eq!(2 + 2, 4);
    }
}
