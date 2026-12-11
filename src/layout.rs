//! # layout.rs — the one spacing scale and content widths
//!
//! Every gap, padding and margin in the UI comes from this 4-based scale (4 / 8 / 12 / 16 / 24 /
//! 32 px) so the screens share one vertical rhythm. Use these constants in `format!` styles
//! instead of ad-hoc rem values.
//!
//! Rhythm rules: related controls sit `SP2`/`SP3` apart, blocks inside a section `SP4`, sections
//! `SP6` (with a 1px divider), screen padding `SP6`. Cards pad `SP3` x `SP4`.

pub const SP1: &str = "4px";
pub const SP2: &str = "8px";
pub const SP3: &str = "12px";
pub const SP4: &str = "16px";
pub const SP6: &str = "24px";
pub const SP8: &str = "32px";

/// Width of the centred content column on setup, drill, study and pool screens.
pub const PAGE_MAX_WIDTH: &str = "800px";
/// Width of the free-play game column (the board).
pub const GAME_MAX_WIDTH: &str = "min(90vw, 540px)";
/// Page padding of the drill, study and pool screens.
pub const SCREEN_PAD: &str = "24px 16px 32px";
