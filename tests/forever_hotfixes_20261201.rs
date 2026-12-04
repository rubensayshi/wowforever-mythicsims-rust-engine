//! Blizzard's WoW Forever hotfixes of 1 December 2026 under Forever's rules. The Go reference
//! keeps the behaviour before them.
//!
//! - "Stamina now provides 15 health per point (was 10 health per point) of Stamina above 20
//!   points of Stamina."
//!
//! Ported from upstream 7eee1bdb (Stamina only; its Blizzard, Fingers of Frost and Succubus
//! changes need upstream's 25 November work).

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn read(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn prepare(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn stat(stats: &Value, name: &str) -> f64 {
    stats[name]
        .as_f64()
        .unwrap_or_else(|| panic!("no {name} in {stats}"))
}

/// The Frost fixture with `talents`, in client 1.60.1.70707's order for Forever's rules and Go's
/// for the reference.
fn frost(talents: &str) -> Value {
    let mut request = read("tests/classes/mage/prepare/frost.request.json");
    request["raid"]["parties"][0]["players"][0]["talentsString"] = json!(talents);
    request
}

#[test]
fn stamina_gives_fifteen_health_a_point_above_twenty() {
    let forever = prepare(
        &frost("05020520300030053--0535020001013012"),
        Rules::Forever,
    );
    let reference = prepare(
        &frost("050220500300030053--0535020001013012"),
        Rules::GoReference,
    );
    let stamina = stat(&forever["player"]["stats"], "Stamina");
    assert_eq!(stamina, stat(&reference["player"]["stats"], "Stamina"));
    assert!(stamina > 20.0);
    let health = |prepared: &Value| stat(&prepared["player"]["stats"], "Health");
    assert!(
        (health(&forever) - health(&reference) - 5.0 * (stamina - 20.0)).abs() < 1e-6,
        "{} against {} at {stamina} Stamina",
        health(&forever),
        health(&reference)
    );
}


