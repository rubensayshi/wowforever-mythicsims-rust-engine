//! What the hybrid project's tools need from the engine, added on `local/fixes` when they moved
//! off the Go engine (4 December 2026):
//!
//! - A Warrior, Paladin, Shaman or Druid below 60 prepares without the addon's character sheet:
//!   its base attributes, health, mana and crit per Agility and Intellect move the level 60 base
//!   by the level table's difference (`src/prepare/level_table.rs`, the Go engine's table).
//! - A player's `database` may carry items (stat-only rows a caller builds), read before every
//!   table.
//! - foreverchanges.pro's stats (`data/forever-site-items.jsonl`) are read first under Forever's
//!   rules.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn protection() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/classes/warrior/prepare/protection.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["race"] = json!("RaceNightElf");
    player["talentsString"] = json!("");
    player["equipment"] = json!({"items": []});
    player["buffs"] = json!({});
    player["consumables"] = json!({});
    request["raid"]["buffs"] = json!({});
    request["raid"]["parties"][0]["buffs"] = json!({});
    request
}

fn player(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]
}

fn stats(request: &Value) -> Value {
    let prepared = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err:?}"));
    prepared["player"]["stats"].clone()
}

fn stat(stats: &Value, name: &str) -> f64 {
    stats[name]
        .as_f64()
        .unwrap_or_else(|| panic!("no {name} in {stats}"))
}

/// A naked Night Elf Warrior at 46 and at 60, as the Go engine's sheet gave them (Go's health
/// rescaled to 15 a point of Stamina above 20).
#[test]
fn a_warrior_below_sixty_needs_no_sheet() {
    let at_60 = stats(&protection());
    let mut request = protection();
    player(&mut request)["level"] = json!(46);
    let at_46 = stats(&request);
    for (name, sixty, forty_six) in [
        ("Strength", 117.0, 87.0),
        ("Agility", 85.0, 66.0),
        ("Stamina", 109.0, 82.0),
        ("Intellect", 30.0, 27.0),
        ("Spirit", 45.0, 37.0),
        ("Health", 3044.0, 1831.0),
    ] {
        assert_eq!(stat(&at_60, name), sixty, "{name} at 60");
        assert_eq!(stat(&at_46, name), forty_six, "{name} at 46");
    }
}

#[test]
fn a_class_without_a_level_table_still_needs_a_sheet() {
    let mut request = protection();
    player(&mut request)["class"] = json!("ClassMage");
    player(&mut request)["level"] = json!(46);
    let refused = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever);
    assert!(
        format!("{refused:?}").contains("character sheet"),
        "{refused:?}"
    );
}

#[test]
fn a_request_item_is_read_before_the_tables() {
    let bare = stats(&protection());
    let mut request = protection();
    let mut items = vec![json!({}); 17];
    items[10] = json!({"id": 900000001});
    player(&mut request)["equipment"] = json!({"items": items});
    player(&mut request)["database"] = json!({"items": [{
        "id": 900000001, "name": "Test ring", "type": 11,
        "scalingOptions": {"0": {"stats": {"0": 50}, "ilvl": 60}}
    }]});
    assert_eq!(
        stat(&stats(&request), "Strength"),
        stat(&bare, "Strength") + 50.0
    );
}

#[test]
fn a_player_database_with_more_than_items_is_refused() {
    let mut request = protection();
    player(&mut request)["database"] = json!({"enchants": [{"effectId": 1}]});
    let refused = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever);
    assert!(
        format!("{refused:?}").contains("only items are"),
        "{refused:?}"
    );
}

/// Grovekeeper Kilt (273888): the live row has no Strength, the site 18.
#[test]
fn site_stats_come_first_under_forevers_rules() {
    let bare = stats(&protection());
    let mut request = protection();
    let mut items = vec![json!({}); 17];
    items[8] = json!({"id": 273888});
    player(&mut request)["equipment"] = json!({"items": items});
    assert_eq!(
        stat(&stats(&request), "Strength"),
        stat(&bare, "Strength") + 18.0
    );
}
