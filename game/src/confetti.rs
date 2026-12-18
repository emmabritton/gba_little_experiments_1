use crate::Precise;
use agb::display::object::{Object, PaletteVram, PaletteVramSingle, SpriteVram, Tag};
use agb::display::{GraphicsFrame, HEIGHT, Palette16, Rgb15, WIDTH};
use agb::rng::RandomNumberGenerator;
use agb_eb_ext::rng::{next_bool, next_in, next_range};
use alloc::vec::Vec;
use core::ops::Range;
use resources::sprites_confetti;

const FRAMES_PER_TUMBLE: usize = 16;
const VARIANTS: usize = 3;

const COLOURS: [(u16, u16, u16); 8] = [
    (31, 6, 8),   //red
    (31, 15, 2),  //orange
    (31, 26, 4),  //yellow
    (6, 26, 10),  //green
    (4, 27, 25),  //turquoise
    (6, 16, 31),  //blue
    (20, 8, 30),  //purple
    (31, 10, 22), //pink
];

static PALETTES: [Palette16; COLOURS.len()] = {
    let mut palettes = [const { Palette16::new([Rgb15::BLACK; 16]) }; COLOURS.len()];
    let mut i = 0;
    while i < COLOURS.len() {
        palettes[i] = tint(sprites_confetti::SHADES, COLOURS[i]);
        i += 1;
    }
    palettes
};

const SPIN: Range<i32> = 48..140;
const SWAY_SPEED: Range<i32> = 20..48;
const SPAWN_X: Range<i32> = -4..WIDTH + 4;
const RESPAWN_STAGGER: Range<i32> = 0..24;
const LOAD_DELAY: u8 = 2;

static FLUTTER: [i32; FRAMES_PER_TUMBLE / 2] = [12, 14, 17, 20, 20, 17, 14, 12];

struct Layer {
    tags: [&'static Tag; VARIANTS],
    count: usize,
    size: i32,
    fall: Range<i32>,
    sway: Range<i32>,
}

static LAYERS: [Layer; 3] = [
    Layer {
        tags: [
            &sprites_confetti::CONFETTI_NEAR_A,
            &sprites_confetti::CONFETTI_NEAR_B,
            &sprites_confetti::CONFETTI_NEAR_C,
        ],
        count: 14,
        size: 16,
        fall: 20..30,
        sway: 6..15,
    },
    Layer {
        tags: [
            &sprites_confetti::CONFETTI_MID_A,
            &sprites_confetti::CONFETTI_MID_B,
            &sprites_confetti::CONFETTI_MID_C,
        ],
        count: 26,
        size: 8,
        fall: 12..19,
        sway: 4..10,
    },
    Layer {
        tags: [
            &sprites_confetti::CONFETTI_FAR_A,
            &sprites_confetti::CONFETTI_FAR_B,
            &sprites_confetti::CONFETTI_FAR_C,
        ],
        count: 40,
        size: 8,
        fall: 6..11,
        sway: 2..6,
    },
];

struct Piece {
    layer: u8,
    colour: u8,
    variant: u8,
    hflip: bool,
    x: i32,
    y: Precise,
    fall: Precise,
    sway_phase: Precise,
    sway_speed: Precise,
    sway_amp: i32,
    frame: u16,
    spin: i16,
}

impl Piece {
    fn new(rng: &mut RandomNumberGenerator, layer_idx: usize, above_screen: Range<i32>) -> Self {
        let layer = &LAYERS[layer_idx];
        let spin = next_range(rng, SPIN) as i16;

        Self {
            layer: layer_idx as u8,
            colour: next_in(rng, COLOURS.len()) as u8,
            variant: next_in(rng, VARIANTS) as u8,
            hflip: next_bool(rng),
            x: next_range(rng, SPAWN_X),
            y: Precise::new(-layer.size - next_range(rng, above_screen)),
            fall: Precise::from_raw(next_range(rng, layer.fall.start << 8..layer.fall.end << 8)),
            sway_phase: Precise::from_raw(next_range(rng, 0..1 << 12)),
            sway_speed: Precise::from_raw(next_range(rng, SWAY_SPEED)),
            sway_amp: next_range(rng, layer.sway.clone()),
            frame: rng.next_i32() as u16,
            spin: if next_bool(rng) { spin } else { -spin },
        }
    }

    #[inline]
    fn frame_idx(&self) -> usize {
        (self.frame >> 8) as usize & (FRAMES_PER_TUMBLE - 1)
    }

    #[inline]
    fn sprite_idx(&self) -> usize {
        sprite_idx(self.layer as usize, self.variant as usize, self.frame_idx())
    }
}

#[inline]
const fn sprite_idx(layer: usize, variant: usize, frame: usize) -> usize {
    (layer * VARIANTS + variant) * FRAMES_PER_TUMBLE + frame
}

pub struct Confetti {
    rng: RandomNumberGenerator,
    pieces: Vec<Piece>,
    load_delay: u8, //have to delay to avoid vram issues
    vram: Option<Vram>,
}

struct Vram {
    sprites: Vec<SpriteVram>,
    palettes: [PaletteVram; COLOURS.len()],
}

impl Vram {
    fn load() -> Self {
        let mut sprites = Vec::with_capacity(LAYERS.len() * VARIANTS * FRAMES_PER_TUMBLE);
        for layer in &LAYERS {
            for tag in layer.tags {
                debug_assert_eq!(tag.sprites().len(), FRAMES_PER_TUMBLE);
                sprites.extend(tag.sprites().iter().map(SpriteVram::from));
            }
        }

        let palettes = core::array::from_fn(|i| PaletteVramSingle::new(&PALETTES[i]).palette());

        Self { sprites, palettes }
    }
}

impl Confetti {
    pub fn new(mut rng: RandomNumberGenerator) -> Self {
        let mut pieces = Vec::with_capacity(LAYERS.iter().map(|layer| layer.count).sum());

        for (layer_idx, layer) in LAYERS.iter().enumerate() {
            for _ in 0..layer.count {
                pieces.push(Piece::new(&mut rng, layer_idx, 0..HEIGHT));
            }
        }

        Self {
            rng,
            pieces,
            load_delay: LOAD_DELAY,
            vram: None,
        }
    }

    pub fn update(&mut self) {
        if self.vram.is_none() {
            if self.load_delay > 0 {
                self.load_delay -= 1;
                return;
            }
            self.vram = Some(Vram::load());
        }

        for piece in &mut self.pieces {
            piece.frame = piece.frame.wrapping_add(piece.spin as u16);
            piece.sway_phase += piece.sway_speed;

            let flutter = FLUTTER[piece.frame_idx() & (FLUTTER.len() - 1)];
            piece.y += Precise::from_raw((piece.fall.to_raw() * flutter) >> 4);

            if piece.y.floor() >= HEIGHT {
                *piece = Piece::new(&mut self.rng, piece.layer as usize, RESPAWN_STAGGER);
            }
        }
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        let Some(vram) = &self.vram else {
            return;
        };

        for piece in &self.pieces {
            let size = LAYERS[piece.layer as usize].size;
            let y = piece.y.floor();
            if y <= -size {
                continue;
            }
            let x = piece.x + (piece.sway_phase.sin() * piece.sway_amp).floor() - (size >> 1);

            Object::new(vram.sprites[piece.sprite_idx()].clone())
                .set_palette(vram.palettes[piece.colour as usize].clone())
                .set_hflip(piece.hflip)
                .set_pos((x, y))
                .show(frame);
        }
    }
}

const fn tint(shades: &Palette16, (r, g, b): (u16, u16, u16)) -> Palette16 {
    const fn channel(c: u16, level: u16) -> u16 {
        if level <= 11 {
            (c * (level + 5)) >> 4
        } else {
            c + (((31 - c) * (level - 11) * 3) >> 4)
        }
    }

    let mut colours = [Rgb15::BLACK; 16];
    let mut i = 1;
    while i < colours.len() {
        let grey = shades.colour(i).0 & 31;
        let level = if grey < 3 { 1 } else { (grey - 1) >> 1 };
        colours[i] =
            Rgb15(channel(r, level) | (channel(g, level) << 5) | (channel(b, level) << 10));
        i += 1;
    }
    Palette16::new(colours)
}
