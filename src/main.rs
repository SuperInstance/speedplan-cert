//! Verify a house-schema plan, or a plan plus certificate.

use std::env;
use std::fs;
use std::process;

fn main() {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    match cmd.as_str() {
        "verify-plan" => {
            let path = args.next().unwrap_or_else(|| usage());
            let text = fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("cannot read {path}: {e}");
                process::exit(2);
            });
            match speedplan_cert::verify_plan_json(&text) {
                Ok(v) => {
                    print_verdict(&v);
                    if !v.accepted() {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(2);
                }
            }
        }
        "verify-cert" => {
            let plan = args.next().unwrap_or_else(|| usage());
            let cert = args.next().unwrap_or_else(|| usage());
            let plan_text = fs::read_to_string(&plan).unwrap_or_else(|e| {
                eprintln!("cannot read {plan}: {e}");
                process::exit(2);
            });
            let cert_text = fs::read_to_string(&cert).unwrap_or_else(|e| {
                eprintln!("cannot read {cert}: {e}");
                process::exit(2);
            });
            match speedplan_cert::verify_certificate_json(&plan_text, &cert_text) {
                Ok(c) => {
                    if c.forged {
                        println!("FORGED");
                        process::exit(1);
                    }
                    if !c.honest {
                        println!("REJECTED {}", c.detail.unwrap_or_default());
                        process::exit(1);
                    }
                    print_verdict(&c.rederived);
                    if !c.rederived.accepted() {
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(2);
                }
            }
        }
        "issue" => {
            let path = args.next().unwrap_or_else(|| usage());
            let text = fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("cannot read {path}: {e}");
                process::exit(2);
            });
            match speedplan_cert::issue_certificate_json(&text) {
                Ok(cert) => println!("{cert}"),
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(2);
                }
            }
        }
        _ => {
            usage();
        }
    }
}

fn print_verdict(v: &speedplan_cert::PlanVerdict) {
    if let Some(vio) = &v.violation {
        println!(
            "REFUSED segment={} axis={} limit={} overshoot={}",
            vio.segment,
            vio.axis,
            vio.limit.as_str(),
            vio.overshoot.to_canonical_string()
        );
    } else if v.accepted() {
        println!("PASS");
    } else {
        println!("{} {}", v.token(), v.detail.clone().unwrap_or_default());
    }
}

fn usage() -> ! {
    eprintln!("usage: speedplan-cert verify-plan PLAN.json");
    eprintln!("       speedplan-cert issue PLAN.json");
    eprintln!("       speedplan-cert verify-cert PLAN.json CERT.json");
    process::exit(2);
}
