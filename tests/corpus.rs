//! Corpus rates and refusal shape. Denominators are the frozen fixture counts.

use speedplan_cert::verify_plan_json;
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> String {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("fixtures");
    path.push(name);
    fs::read_to_string(path).unwrap()
}

const OVER: [&str; 4] = [
    "over-jerk.json",
    "over-accel.json",
    "over-speed-mid.json",
    "over-speed-end.json",
];
const CLEAN: [&str; 3] = [
    "clean-single.json",
    "clean-two-segment.json",
    "clean-at-speed-limit.json",
];

#[test]
fn overlimit_false_accepts_are_zero_of_four() {
    let mut refused = 0;
    for file in OVER {
        let v = verify_plan_json(&fixture(file)).unwrap();
        if !v.accepted() {
            refused += 1;
        }
    }
    assert_eq!(refused, 4, "refused/over-limit = {refused}/4");
}

#[test]
fn clean_accepts_are_three_of_three() {
    let mut accepted = 0;
    for file in CLEAN {
        let v = verify_plan_json(&fixture(file)).unwrap();
        if v.accepted() {
            accepted += 1;
        }
    }
    assert_eq!(accepted, 3, "accepted/clean = {accepted}/3");
}

#[test]
fn interval_filter_agrees_with_exact_on_the_frozen_corpus() {
    let mut agreed = 0u32;
    let mut attempted = 0u32;
    for file in OVER.iter().chain(CLEAN.iter()) {
        let v = verify_plan_json(&fixture(file)).unwrap();
        agreed += v.filter_agreed;
        attempted += v.filter_attempted;
    }
    assert!(attempted > 0);
    assert_eq!(
        agreed, attempted,
        "filter agreed/attempted = {agreed}/{attempted}"
    );
}

#[test]
fn float_literal_is_refused() {
    let bad = r#"{
      "schema": "speedplan-cert/plan/v0",
      "family": "constant-jerk-axes/v0",
      "axes": [{"name": "x", "v_max": "10/1", "a_max": "20/1", "j_max": "40/1"}],
      "segments": [{"id": "seg-0", "duration": 1.0, "state": [{"axis": "x", "s": "0/1", "v": "0/1", "a": "0/1", "j": "1/1"}]}]
    }"#;
    assert!(verify_plan_json(bad).is_err());
}

#[test]
fn broken_continuity_is_refused() {
    let bad = r#"{
      "schema": "speedplan-cert/plan/v0",
      "family": "constant-jerk-axes/v0",
      "axes": [{"name": "x", "v_max": "10/1", "a_max": "20/1", "j_max": "40/1"}],
      "segments": [
        {"id": "seg-0", "duration": "1/1", "state": [{"axis": "x", "s": "0/1", "v": "0/1", "a": "0/1", "j": "4/1"}]},
        {"id": "seg-1", "duration": "1/1", "state": [{"axis": "x", "s": "0/1", "v": "0/1", "a": "0/1", "j": "0/1"}]}
      ]
    }"#;
    let v = verify_plan_json(bad).unwrap();
    assert!(!v.accepted());
    assert!(v.violation.is_none());
}
