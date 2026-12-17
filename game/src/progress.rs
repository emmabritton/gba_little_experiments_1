use agb::external::portable_atomic::AtomicU32;
use core::sync::atomic::Ordering;

#[unsafe(link_section = ".ewram.achievements")]
static ACHIEVEMENTS: AtomicU32 = AtomicU32::new(0);

#[repr(u8)]
pub enum Achievement {
    BeatCrownfallEasy,
    BeatCrownfallMedium,
    BeatCrownfallHard,
    BeatCrownfallVeryHard,
    ReachedBlackjack2k,
    ReachedBlackjack5k,
    ReachedBlackjack10k,
    ReachedBlackjack20k,
    ReachedBlackjack99999,
    CompleteQuickEvents,
}

pub fn set_achievement(achievement: Achievement) {
    let bit = achievement as usize;
    ACHIEVEMENTS.fetch_or(1 << bit, Ordering::SeqCst);
}
