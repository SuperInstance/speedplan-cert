# Changelog

## 0.1.1 — 2027-01-01

Prose hygiene patch. No code change. Present-tense unpublished claims
are corrected to publication truth: `speedplan-cert` 0.1.0 is live on crates.io.
Historical build-session measurements and dated HTTP 404 records stay.
`src/` and `tests/` are unchanged.

## 0.1.0 — 2027-01-01

- First unpublished crate at the 0.1.0 session. Subsequently published on crates.io.
- House schemas `speedplan-cert/plan/v0` and `speedplan-cert/certificate/v0`.
- Re-derives named speed, acceleration, and jerk limits for the constant-jerk axis family.
- Stored certificate verdicts are checked against a fresh re-derivation and are never trusted.
- No slicerin adapter. No physical milling claim.
