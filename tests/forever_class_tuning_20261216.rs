//! The Warrior part of the class tuning Blizzard announced for 16 December 2026 (EU forum topic
//! 650314), read only with `FOREVER_PATCH=20261216` (`src/prepare/announced.rs`): Spearing Strike
//! generates 15 Rage instead of costing 15, and Mortal Strike deals 150% weapon damage.
//! Every test in this file runs with the patch requested; the other test files run without it, so
//! the live rules stay covered there.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared,
    Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path, sync::Once};

/// wowsims/forever #841's Arms preset in the client's order (Mortal Strike, Spearing Strike).
const ARMS: &str = "30323213132215201-5505-2";
const SPEARING_STRIKE: i64 = 1310222;

fn request_patch() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("FOREVER_PATCH", "20261216"));
}

fn arms() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/production-arms-warrior.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["raid"]["parties"][0]["players"][0]["talentsString"] = json!(ARMS);
    request
}

fn prepared(request: &Value, rules: Rules) -> Value {
    request_patch();
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn effect<'a>(prepared: &'a Value, kind: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} effect"))
}

fn spell(prepared: &Value, spell_id: i64) -> &Value {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["action_id"]["spell_id"] == spell_id && spell["action_id"]["tag"] != 2)
        .unwrap()
}

/// Forever's rules with the patch: Mortal Strike at 150% weapon damage plus its flat 160, and
/// Spearing Strike free with 15 Rage on the cast. The Go reference ignores the patch.
#[test]
fn the_tuning_reaches_the_prepared_effects() {
    let forever = prepared(&arms(), Rules::Forever);
    let mortal = effect(&forever, "mortal_strike");
    assert_eq!(mortal["weapon_multiplier"], 1.5);
    assert_eq!(mortal["base_damage"], 160.0);
    let spearing = effect(&forever, "spearing_strike");
    assert_eq!(spearing["rage_gain"], 15.0);
    assert_eq!(spearing["weapon_share"], 0.75);
    assert!(spell(&forever, SPEARING_STRIKE)["cost"].is_null());

    let reference = prepared(&arms(), Rules::GoReference);
    assert!(effect(&reference, "mortal_strike")
        .get("weapon_multiplier")
        .is_none());
    assert!(effect(&reference, "spearing_strike").get("rage_gain").is_none());
    assert_eq!(
        spell(&reference, SPEARING_STRIKE)["cost"]["base_cost"],
        15
    );
}

/// In a fight, Spearing Strike's casts add Rage: an Arms warrior in Battle Stance that casts only
/// Spearing Strike gains 15 Rage on each cast.
#[test]
fn spearing_strike_generates_rage_in_a_fight() {
    let mut request = arms();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    // Keep the fixture's pre-pull Battle Stance, cast only Spearing Strike.
    player["rotation"]["priorityList"] = json!([
        {"action": {"castSpell": {"spellId": {"spellId": SPEARING_STRIKE}}}}
    ]);
    request["encounter"]["duration"] = json!(30);
    request["encounter"]["durationVariation"] = json!(0);
    let mut value = prepared(&request, Rules::Forever);
    value["sim"]["iterations"] = json!(1);
    value["sim"]["debug_first_iteration"] = json!(true);
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    check_prepared(&prepared).unwrap();
    let logs = simulate_prepared(&prepared).unwrap().result["logs"]
        .as_str()
        .unwrap()
        .to_string();
    let gains = logs
        .lines()
        .filter(|line| line.contains("Gained 15.000 rage from {SpellID: 1310222}"))
        .count();
    assert!(gains >= 2, "{gains} gains in:\n{logs}");
}
