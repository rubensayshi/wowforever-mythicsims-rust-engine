//! Thrash Blade (17705), "Chance on hit: Grants an extra attack on your next swing." (4 December
//! 2026): the client's row for Thrash (21919) states no rate, so the reference registers
//! nothing. Under Forever's rules it is Flurry Axe's extra attack at Flurry Axe's measured 1.65
//! a minute (a guess), as the hybrid project's Go engine had it.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn wielding_thrash_blade() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/classes/warrior/prepare/protection.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut items = vec![json!({}); 17];
    items[14] = json!({"id": 17705});
    request["raid"]["parties"][0]["players"][0]["equipment"] = json!({ "items": items });
    // The fixture's talents are in the reference's trees, which Forever's rules refuse.
    request["raid"]["parties"][0]["players"][0]["talentsString"] = json!("");
    request
}

fn extra_attack(rules: Rules) -> Option<Value> {
    let prepared = prepare_json_with(
        wielding_thrash_blade().to_string().as_bytes(),
        "rust",
        rules,
    )
    .unwrap_or_else(|err| panic!("{err:?}"));
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "extra_attack_proc" && e["trigger_aura"] == "Thrash Blade Proc")
        .cloned()
}

#[test]
fn thrash_blade_grants_an_extra_attack_under_forevers_rules() {
    let proc = extra_attack(Rules::Forever).expect("no extra attack proc");
    assert_eq!(proc["attacks"], 1);
    assert!(!proc["chances"].as_array().unwrap().is_empty(), "{proc}");
}

#[test]
fn the_reference_gives_thrash_blade_no_effect() {
    assert!(extra_attack(Rules::GoReference).is_none());
}
