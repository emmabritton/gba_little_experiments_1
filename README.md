# Little Experiments 1

A collection of 3 small experimental games for the GBA

## Screenshots

![Blackjack](https://raw.githubusercontent.com/emmabritton/gba_little_experiments_1/refs/heads/main/.github/screenshots/blackjack.png)

![Crownfall](https://raw.githubusercontent.com/emmabritton/gba_little_experiments_1/refs/heads/main/.github/screenshots/crownfall.png)

![Quick](https://raw.githubusercontent.com/emmabritton/gba_little_experiments_1/refs/heads/main/.github/screenshots/quick_events.png)

## Player Usage

Download gba file from [here](https://github.com/emmabritton/gba_little_experiments_1/releases/latest) and run in an emulator (mGBA recommended)

### Example Cartridge

https://shop.insidegadgets.com/product/gba-4mb-rom-only-flash-cart/

## Achievements

If you want to implement something like RetroAchievements for The Unprogrammed Guest, there's a helper value at 0x02000000, see game/src/progress.rs for the bit values

### Dev Usage

First follow instructions at https://agbrs.dev/book/setup/getting_started.html

#### Run

`cargo run`

(runs in mGBA)

#### Test

`cargo test --package game`
`cargo test --package resources`

(runs in mGBA)

#### Make gba file

`agb-gbafix target/thumbv4t-none-eabi/release/game -o little_experiments_1.gba`

## Thanks/Tools

- agb
  - https://agbrs.dev/
  - Framework for running rust on GBA
- mGBA
  - https://mgba.io/
  - Testing
- aseprite
  - https://www.aseprite.org/
  - Creating backgrounds and sprites