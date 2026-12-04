//! Two shields that hit back on a block, under Forever's rules (4 December 2026): the hybrid
//! project's Go engine dealt their damage, this engine none.
//!
//! - Aegis of the Scarlet Commander (7726), "Deals 13 to 15 Holy damage every time you block.":
//!   Scarlet Retribution (1293539), a proc trigger damage aura, 14 Holy with a variance of 0.2
//!   and a 5 sec spell cooldown, the Girdle of Extracted Answers' shape.
//! - Crest of Retribution (13375), "Deals 6 to 38 Physical damage every time you block.": equip
//!   spell 17495, a proc trigger spell aura with no cooldown, casts 17496, 22 Physical with a
//!   variance of 1.5.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

#[path = "support/warrior_trees_20261104.rs"]
mod warrior_trees_20261104;

const AEGIS: i64 = 7726;
const CREST: i64 = 13375;

fn read(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// The production Protection Warrior, tanking the target with `shield` in place of Draconian
/// Deflector (18756).
fn tank_warrior(shield: i64) -> Value {
    let mut request = read(
        "fixtures/mage/prepared-v2/protection-warrior-blood-craze-ephemeral-power.request.json",
    );
    warrior_trees_20261104::forever_request(&mut request);
    request["simOptions"]["iterations"] = json!(50);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    let items = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    let entry = items
        .iter_mut()
        .find(|item| item["id"].as_i64() == Some(18756))
        .unwrap();
    *entry = json!({"id": shield});
    request
}

fn run(request: &Value) -> (Value, Value) {
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"));
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = result["raidMetrics"]["parties"][0]["players"][0].clone();
    (value, player)
}

fn total(player: &Value, id: i64, field: &str) -> f64 {
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"].as_i64() == Some(id))
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target[field].as_f64().unwrap_or(0.0))
        .sum()
}

/// Each shield's proc on a block: its roll and cooldown as the rows state them, never missing or
/// critting, damage per hit inside the tooltip's range (less armor for the physical one, plus
/// the 8 physical damage the fixture's Gift of Arthas adds to every hit the target takes).
#[test]
fn each_shield_deals_its_damage_on_a_block() {
    for (shield, label, spell, average, variance, icd_ns, range) in [
        (
            AEGIS,
            "Aegis of the Scarlet Commander",
            1_293_539,
            14.0,
            0.2,
            5_000_000_000_i64,
            13.0..=15.0,
        ),
        (
            CREST,
            "Crest of Retribution",
            17_496,
            22.0,
            1.5,
            0,
            6.0..=38.0,
        ),
    ] {
        let request = tank_warrior(shield);
        let (prepared, player) = run(&request);
        let proc = prepared["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["kind"] == "spell_data_damage_proc" && e["trigger_aura"] == label)
            .unwrap_or_else(|| panic!("no proc of {label}"));
        assert_eq!(proc["taken_outcome"], json!(["Block"]), "{label}");
        assert_eq!(proc["average"], average, "{label}");
        assert!(
            (proc["variance"].as_f64().unwrap() - variance).abs() < 1e-4,
            "{label}: {proc}"
        );
        let trigger = prepared["player"]["auras"]
            .as_array()
            .unwrap()
            .iter()
            .find(|aura| aura["label"] == label)
            .unwrap();
        assert_eq!(
            trigger["icd"]["duration_ns"].as_i64().unwrap_or(0),
            icd_ns,
            "{label}"
        );

        let iterations = request["simOptions"]["iterations"].as_f64().unwrap();
        let hits = total(&player, spell, "hits");
        assert!(hits > iterations, "{label}: {hits} hits");
        assert_eq!(total(&player, spell, "misses"), 0.0, "{label}");
        assert_eq!(total(&player, spell, "crits"), 0.0, "{label}");
        let per_hit = total(&player, spell, "damage") / hits;
        assert!(
            per_hit > *range.start() * 0.7 && per_hit <= *range.end() + 8.0,
            "{label}: {per_hit}"
        );
    }
}

/// The blocks the player made against the targets' melee swings.
fn blocks(request: &Value) -> f64 {
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    let result = simulate_prepared(&prepared).unwrap().result;
    result["encounterMetrics"]["targets"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|target| target["actions"].as_array().unwrap())
        .filter(|action| action["id"]["otherId"] == "OtherActionAttack")
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target["blocks"].as_f64().unwrap_or(0.0))
        .sum()
}

/// Crest of Retribution has no cooldown: it deals its damage on every block. The Aegis's 5 sec
/// cooldown lets it fire on fewer.
#[test]
fn the_crest_fires_on_every_block() {
    let request = tank_warrior(CREST);
    let (_, crest) = run(&request);
    let blocked = blocks(&request);
    assert!(blocked > 0.0);
    assert_eq!(total(&crest, 17_496, "hits"), blocked);
    let request = tank_warrior(AEGIS);
    let (_, aegis) = run(&request);
    assert!(total(&aegis, 1_293_539, "hits") < blocks(&request));
}
