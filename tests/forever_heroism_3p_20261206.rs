//! Forever's Battlegear of Heroism (set 1778, 6 December 2026): its 3 piece bonus "Restores 15
//! health per 5 sec." (spell 21347) was missing. The set is matched by name, so the fixture's
//! mix of Forever and Classic pieces (4 of them) holds it.

use forever_engine::{check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, Rules};
use serde_json::Value;
use std::{fs, path::Path};

#[path = "support/warrior_trees_20261104.rs"]
mod warrior_trees_20261104;

/// The forever-gaps Heroism fixture, its Warrior talents read in the client's order.
fn request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/forever-gaps/dps-warrior-battlegear-of-heroism.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    warrior_trees_20261104::forever_request(&mut request);
    request
}

fn prepared(request: &Value) -> Value {
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"));
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    value
}

fn regens(value: &Value) -> Vec<Value> {
    value["effects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|effect| effect["kind"] == "health_regen_aura")
        .cloned()
        .collect()
}

#[test]
fn heroism_3_piece_restores_15_health_every_5_seconds() {
    let found = regens(&prepared(&request()));
    let regen = found
        .iter()
        .find(|effect| effect["aura"] == "Battlegear of Heroism 3P")
        .unwrap_or_else(|| panic!("no 3 piece regeneration in {found:?}"));
    assert_eq!(regen["health"].as_f64(), Some(15.0));
    assert_eq!(regen["period_ns"].as_i64(), Some(5_000_000_000));
}

#[test]
fn two_heroism_pieces_give_no_regeneration() {
    let mut request = request();
    let items = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    // Drop Breastplate of Heroism (226862) and Legs of Heroism (22001): two pieces left.
    items.retain(|item| !matches!(item["id"].as_i64(), Some(226862) | Some(22001)));
    assert!(regens(&prepared(&request))
        .iter()
        .all(|effect| effect["aura"] != "Battlegear of Heroism 3P"));
}
