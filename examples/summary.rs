//! Print the frozen corpus rates with denominators.

use speedplan_cert::{issue_certificate_json, verify_certificate_json, verify_plan_json};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> String {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("fixtures");
    path.push(name);
    fs::read_to_string(path).unwrap()
}

fn main() {
    let over = [
        "over-jerk.json",
        "over-accel.json",
        "over-speed-mid.json",
        "over-speed-end.json",
    ];
    let clean = [
        "clean-single.json",
        "clean-two-segment.json",
        "clean-at-speed-limit.json",
    ];
    let mut refused = 0;
    let mut filter_agreed = 0u32;
    let mut filter_attempted = 0u32;
    for file in over {
        let v = verify_plan_json(&fixture(file)).unwrap();
        filter_agreed += v.filter_agreed;
        filter_attempted += v.filter_attempted;
        if !v.accepted() {
            refused += 1;
        }
        if let Some(vio) = v.violation {
            println!(
                "{file} REFUSED segment={} limit={} overshoot={}",
                vio.segment,
                vio.limit.as_str(),
                vio.overshoot.to_canonical_string()
            );
        }
    }
    let mut accepted = 0;
    let mut certs = 0;
    for file in clean {
        let plan = fixture(file);
        let v = verify_plan_json(&plan).unwrap();
        filter_agreed += v.filter_agreed;
        filter_attempted += v.filter_attempted;
        if v.accepted() {
            accepted += 1;
        }
        let cert = issue_certificate_json(&plan).unwrap();
        let check = verify_certificate_json(&plan, &cert).unwrap();
        if check.honest && check.rederived.accepted() {
            certs += 1;
        }
    }
    let mid = fixture("over-speed-mid.json");
    let honest = issue_certificate_json(&mid).unwrap();
    let forged = honest.replacen("\"verdict\":\"REFUSED\"", "\"verdict\":\"PASS\"", 1);
    let forged_check = verify_certificate_json(&mid, &forged).unwrap();
    let a = issue_certificate_json(&fixture("clean-single.json")).unwrap();
    let b = issue_certificate_json(&fixture("clean-single.json")).unwrap();
    println!("over-limit refused/fixtures = {refused}/4");
    println!("false accepts/over-limit = {}/4", 4 - refused);
    println!("clean accepted/fixtures = {accepted}/3");
    println!("clean certificates verified/issued = {certs}/3");
    println!(
        "forged PASS rejected/forged = {}/1",
        if forged_check.forged && !forged_check.honest {
            1
        } else {
            0
        }
    );
    println!(
        "byte-identical issue pairs/pairs = {}/1",
        if a.as_bytes() == b.as_bytes() { 1 } else { 0 }
    );
    println!("interval filter agreed/attempted = {filter_agreed}/{filter_attempted}");
}
