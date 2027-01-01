//! Pre-registered kills. Fixture bytes are the frozen corpus.

use speedplan_cert::{issue_certificate_json, verify_certificate_json, verify_plan_json};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> String {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("fixtures");
    path.push(name);
    fs::read_to_string(path).unwrap()
}

fn assert_overlimit(file: &str, segment: &str, limit: &str, overshoot: &str) {
    let plan = fixture(file);
    let v = verify_plan_json(&plan).unwrap();
    assert!(!v.accepted(), "{file} must be refused");
    let vio = v.violation.expect("named violation");
    assert_eq!(vio.segment, segment, "{file} segment");
    assert_eq!(vio.limit.as_str(), limit, "{file} limit");
    assert_eq!(
        vio.overshoot.to_canonical_string(),
        overshoot,
        "{file} overshoot"
    );
}

#[test]
fn k_overlimit_named_segment_limit_and_overshoot() {
    assert_overlimit("over-jerk.json", "seg-jerk", "j_max", "10/1");
    assert_overlimit("over-accel.json", "seg-accel", "a_max", "2/1");
    assert_overlimit("over-speed-mid.json", "seg-mid", "v_max", "1/1");
    assert_overlimit("over-speed-end.json", "seg-end", "v_max", "1/1");
}

#[test]
fn k_overlimit_mid_segment_peak_is_not_an_endpoint() {
    let plan = fixture("over-speed-mid.json");
    let v = verify_plan_json(&plan).unwrap();
    let vio = v.violation.expect("mid-segment violation");
    assert_eq!(vio.time.to_canonical_string(), "1/1");
    assert_eq!(vio.value.to_canonical_string(), "5/1");
    // Endpoint-only reading of the same fixture: both ends are speed 0.
    assert_eq!(vio.limit.as_str(), "v_max");
}

#[test]
fn k_forged_pass_rejected() {
    let plan = fixture("over-speed-mid.json");
    let honest = issue_certificate_json(&plan).unwrap();
    assert!(honest.contains("\"verdict\":\"REFUSED\""));
    let forged = honest.replacen("\"verdict\":\"REFUSED\"", "\"verdict\":\"PASS\"", 1);
    assert_ne!(forged, honest);
    let check = verify_certificate_json(&plan, &forged).unwrap();
    assert!(!check.honest);
    assert!(check.forged);
    assert!(!check.rederived.accepted());
    assert_eq!(check.stored_verdict.as_deref(), Some("PASS"));
}

#[test]
fn k_clean_plans_pass_and_certificates_verify() {
    for file in [
        "clean-single.json",
        "clean-two-segment.json",
        "clean-at-speed-limit.json",
    ] {
        let plan = fixture(file);
        let v = verify_plan_json(&plan).unwrap();
        assert!(v.accepted(), "{file} must pass");
        let cert = issue_certificate_json(&plan).unwrap();
        let check = verify_certificate_json(&plan, &cert).unwrap();
        assert!(check.honest, "{file} certificate");
        assert!(check.rederived.accepted(), "{file} rederived");
        assert!(!check.forged);
    }
}

#[test]
fn k_det_two_issue_runs_byte_identical() {
    let plan = fixture("clean-single.json");
    let a = issue_certificate_json(&plan).unwrap();
    let b = issue_certificate_json(&plan).unwrap();
    assert_eq!(a.as_bytes(), b.as_bytes());
}

#[test]
fn frozen_preregistration_hash_holds() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read(root.join("PRE-REGISTRATION.md")).unwrap();
    let expect = fs::read_to_string(root.join("PRE-REGISTRATION.sha256")).unwrap();
    let digest = determinism_cert::sha256::sha256_hex(&text);
    assert!(
        expect.starts_with(&digest),
        "PRE-REGISTRATION.md hash moved"
    );
}
