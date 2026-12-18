#![no_std]
#![no_main]
#![cfg_attr(test, feature(custom_test_frameworks))]
#![cfg_attr(test, reexport_test_harness_main = "test_main")]
#![cfg_attr(test, test_runner(agb::test_runner::test_runner))]

// nothing shows the confetti yet, remove this allow once a scene does
#[allow(dead_code)]
mod confetti;
mod palettes;
mod progress;
mod scenes;
mod sound_controller;

use crate::palettes::PaletteKind;
use crate::scenes::SceneHost;
use crate::sound_controller::SoundController;
use agb::display::Graphics;
use agb::fixnum::Num;
use agb::input::ButtonController;
use agb::sound::mixer::{Frequency, Mixer};

extern crate alloc;

const PALETTE_FONT: u8 = 15;

const CHAR_SPACING: i8 = 1;
const LINE_SPACING: i8 = 1;

type GbaStr = &'static [u8];

type Money = u32;
type Precise = Num<i32, 12>;

#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {
    let mixer = gba.mixer.mixer(Frequency::Hz10512);
    let gfx = gba.graphics.get();
    let button_controller = ButtonController::new();

    run(mixer, gfx, button_controller);
}

fn run(mixer: Mixer, mut gfx: Graphics, mut button_controller: ButtonController) -> ! {
    let mut sound_controller = SoundController::new(mixer);

    let mut init_frame = gfx.frame();
    PaletteKind::Menu.update(&mut init_frame);
    init_frame.commit();
    let mut scene_host = SceneHost::new();

    loop {
        let mut frame = gfx.frame();
        button_controller.update();

        scene_host.update(&button_controller, &mut sound_controller, &mut frame);

        scene_host.show(&mut frame);

        sound_controller.update();
        frame.commit();
    }
}

//test with `cargo test --package game`
#[cfg(test)]
mod test {
    use agb::Gba;

    #[test_case]
    fn test_example_bin(_gba: &mut Gba) {
        assert_eq!(2 + 2, 4);
    }
}
