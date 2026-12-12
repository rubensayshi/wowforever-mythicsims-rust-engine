//! Changes Forever's developers have announced but not yet released, read only when the caller
//! asks for them: `FOREVER_PATCH=<yyyymmdd>` turns on every announced change dated on or before
//! that day. Without it preparation follows the live game.
//!
//! - 20261216, the class tuning announced for 16 December 2026 (Blizzard's EU forum topic 650314):
//!   Spearing Strike generates 15 Rage instead of costing 15, and Mortal Strike deals 150% weapon
//!   damage instead of 100%. The post does not say whether Mortal Strike's flat bonus grows too;
//!   these rules keep it flat (a guess).

use std::sync::OnceLock;

use crate::prepare::sim::Rules;

/// The class tuning of 16 December 2026.
pub(crate) const TUNING_20261216: u32 = 20261216;

fn requested() -> u32 {
    static PATCH: OnceLock<u32> = OnceLock::new();
    *PATCH.get_or_init(|| {
        std::env::var("FOREVER_PATCH")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(0)
    })
}

/// Whether the change dated `date` applies: Forever's rules and a `FOREVER_PATCH` on or after it.
pub(crate) fn applies(rules: Rules, date: u32) -> bool {
    rules == Rules::Forever && requested() >= date
}
