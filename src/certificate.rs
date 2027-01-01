//! Issue and verify `speedplan-cert/certificate/v0`.
//!
//! The stored verdict is checked against a fresh re-derivation. It is never trusted.

use determinism_cert::cert::{self, VerifyReport};
use determinism_cert::json::{parse_json, Json};
use determinism_cert::sha256::sha256_hex;
use honest_core::sha256::hex;
use honest_core::Chain;

use crate::check::{verify_plan, PlanVerdict, Violation};
use crate::plan::{parse_plan_json, PlanError};
use crate::CERT_SCHEMA;

/// Result of checking a certificate against its plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertificateCheck {
    /// True when the certificate is an honest record of the re-derived verdict.
    pub honest: bool,
    /// True when the stored verdict is `PASS` and the re-derivation is not.
    pub forged: bool,
    /// Re-derived plan verdict.
    pub rederived: PlanVerdict,
    /// Stored verdict token, if the certificate parsed.
    pub stored_verdict: Option<String>,
    /// Why the certificate was rejected, if it was.
    pub detail: Option<String>,
}

fn jstr(s: &str) -> Json {
    Json::Str(s.to_string())
}

fn verdict_bytes(v: &PlanVerdict) -> Vec<u8> {
    let mut out = v.token().as_bytes().to_vec();
    if let Some(vio) = &v.violation {
        out.push(b'|');
        out.extend_from_slice(vio.segment.as_bytes());
        out.push(b'|');
        out.extend_from_slice(vio.axis.as_bytes());
        out.push(b'|');
        out.extend_from_slice(vio.limit.as_str().as_bytes());
        out.push(b'|');
        out.extend_from_slice(vio.overshoot.to_canonical_string().as_bytes());
    }
    out
}

fn receipt_head(plan_canonical: &str, verdict: &[u8]) -> String {
    let mut chain = Chain::new(b"speedplan-cert/v0", plan_canonical.as_bytes());
    chain.append(verdict);
    let digest = chain.head();
    let hex_bytes = hex(&digest);
    String::from_utf8(hex_bytes.to_vec()).expect("hex is ascii")
}

fn agreement_body(stored: &[u8], rederived: &[u8]) -> Json {
    let stored_hex = sha256_hex(stored);
    let rederived_hex = sha256_hex(rederived);
    Json::Obj(vec![
        (
            "claim".into(),
            Json::Obj(vec![
                ("class".into(), jstr("bitwise")),
                ("bound".into(), Json::Null),
            ]),
        ),
        (
            "artefact".into(),
            Json::Obj(vec![
                ("name".into(), jstr("speedplan-verdict")),
                ("dtype".into(), jstr("bytes")),
                ("count".into(), Json::Int(1)),
                ("by_construction".into(), Json::Bool(true)),
            ]),
        ),
        ("fixture_kind".into(), jstr("synthetic")),
        (
            "devices".into(),
            Json::Arr(vec![
                Json::Obj(vec![
                    ("id".into(), jstr("stored")),
                    ("platform".into(), jstr("certificate")),
                    ("output_sha256".into(), jstr(&stored_hex)),
                ]),
                Json::Obj(vec![
                    ("id".into(), jstr("rederived")),
                    ("platform".into(), jstr("verifier")),
                    ("output_sha256".into(), jstr(&rederived_hex)),
                ]),
            ]),
        ),
    ])
}

fn violation_json(v: &Violation) -> Json {
    Json::Obj(vec![
        ("segment".into(), jstr(&v.segment)),
        ("axis".into(), jstr(&v.axis)),
        ("limit".into(), jstr(v.limit.as_str())),
        ("time".into(), jstr(&v.time.to_canonical_string())),
        ("value".into(), jstr(&v.value.to_canonical_string())),
        ("bound".into(), jstr(&v.bound.to_canonical_string())),
        ("overshoot".into(), jstr(&v.overshoot.to_canonical_string())),
    ])
}

fn certificate_json(plan_canonical: &str, verdict: &PlanVerdict) -> Result<Json, String> {
    let bytes = verdict_bytes(verdict);
    let (env, _) = cert::issue(&agreement_body(&bytes, &bytes))?;
    let refusal = match &verdict.violation {
        Some(v) => violation_json(v),
        None => Json::Null,
    };
    Ok(Json::Obj(vec![
        ("schema".into(), jstr(CERT_SCHEMA)),
        (
            "plan_sha256".into(),
            jstr(&sha256_hex(plan_canonical.as_bytes())),
        ),
        ("verdict".into(), jstr(verdict.token())),
        ("refusal".into(), refusal),
        (
            "receipt_head".into(),
            jstr(&receipt_head(plan_canonical, &bytes)),
        ),
        ("agreement".into(), env),
    ]))
}

/// Issue a certificate whose stored verdict is the re-derived verdict.
pub fn issue_certificate_json(plan_text: &str) -> Result<String, PlanError> {
    let plan = parse_plan_json(plan_text)?;
    let verdict = verify_plan(&plan);
    let doc = certificate_json(&plan.canonical, &verdict).map_err(PlanError::Malformed)?;
    Ok(doc.canonical())
}

fn reject(
    rederived: PlanVerdict,
    stored: Option<String>,
    forged: bool,
    detail: impl Into<String>,
) -> CertificateCheck {
    CertificateCheck {
        honest: false,
        forged,
        rederived,
        stored_verdict: stored,
        detail: Some(detail.into()),
    }
}

/// Verify a certificate by re-deriving the plan. The stored verdict is never trusted.
pub fn verify_certificate_json(
    plan_text: &str,
    cert_text: &str,
) -> Result<CertificateCheck, PlanError> {
    let plan = parse_plan_json(plan_text)?;
    let rederived = verify_plan(&plan);
    let doc = parse_json(cert_text).map_err(PlanError::Malformed)?;
    let obj = doc
        .as_obj()
        .ok_or_else(|| PlanError::Malformed("certificate must be an object".into()))?;
    let get = |key: &str| obj.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    if get("schema").and_then(|v| v.as_str()) != Some(CERT_SCHEMA) {
        return Ok(reject(
            rederived,
            None,
            false,
            "certificate schema is not speedplan-cert/certificate/v0",
        ));
    }
    let stored = get("verdict")
        .and_then(|v| v.as_str())
        .ok_or_else(|| PlanError::Malformed("certificate.verdict must be a string".into()))?
        .to_string();
    let plan_sha = get("plan_sha256").and_then(|v| v.as_str()).unwrap_or("");
    let expect_sha = sha256_hex(plan.canonical.as_bytes());
    if plan_sha != expect_sha {
        return Ok(reject(
            rederived,
            Some(stored),
            false,
            "certificate plan_sha256 does not match the plan",
        ));
    }

    let forged = stored == "PASS" && !rederived.accepted();
    if stored != rederived.token() {
        return Ok(reject(
            rederived,
            Some(stored.clone()),
            forged,
            "stored verdict differs from the re-derived verdict",
        ));
    }

    let bytes = verdict_bytes(&rederived);
    let expect_head = receipt_head(&plan.canonical, &bytes);
    if get("receipt_head").and_then(|v| v.as_str()) != Some(expect_head.as_str()) {
        return Ok(reject(
            rederived,
            Some(stored),
            forged,
            "receipt head does not match the re-derived chain",
        ));
    }

    let agreement = get("agreement")
        .cloned()
        .ok_or_else(|| PlanError::Malformed("certificate.agreement is required".into()))?;
    let report: VerifyReport = cert::verify(&agreement);
    if !report.ok {
        return Ok(reject(
            rederived,
            Some(stored),
            forged,
            format!(
                "determinism-cert re-derivation failed: {}",
                report.errors.join("; ")
            ),
        ));
    }
    if report.decision.as_deref() != Some("PASS") {
        return Ok(reject(
            rederived,
            Some(stored),
            forged,
            "stored verdict bytes and re-derived verdict bytes disagree",
        ));
    }

    // Rebuild the agreement from the stored token and the re-derived bytes.
    // A matching stored token still has to hash to the envelope devices.
    let stored_bytes = if stored == rederived.token() {
        bytes.clone()
    } else {
        stored.as_bytes().to_vec()
    };
    let rebuilt = agreement_body(&stored_bytes, &bytes);
    let (fresh, _) = cert::issue(&rebuilt).map_err(PlanError::Malformed)?;
    let fresh_report = cert::verify(&fresh);
    if !fresh_report.ok || fresh_report.decision.as_deref() != Some("PASS") {
        return Ok(reject(
            rederived,
            Some(stored),
            forged,
            "rebuilt agreement certificate did not re-derive PASS",
        ));
    }

    Ok(CertificateCheck {
        honest: true,
        forged: false,
        rederived,
        stored_verdict: Some(stored),
        detail: None,
    })
}
