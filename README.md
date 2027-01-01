# speedplan-cert

A stranger can hand this crate a speed plan and get back a re-derived answer: does every named speed, acceleration, and jerk limit hold?

The plan format is this crate's own schema, `speedplan-cert/plan/v0`. Each segment is constant-jerk on each named axis. Limits and breakpoints are exact rationals. The checker locates a mid-segment speed peak at the exact time where acceleration crosses zero. It does not sample the segment and hope.

A certificate stores a verdict. The verifier ignores that stored verdict as evidence and recomputes the verdict from the plan. A plan that exceeds a named limit is refused, and the refusal names the segment and the limit. A certificate that stores `PASS` while the re-derivation fails is rejected.

This is a mathematical check of the plan. It is not a milling result. slicerin's own README, fetched 2027-01-01, marks CNC milling Alpha and says none has been cut or milled yet. This crate is an independent witness to a limit claim. It is not an endorsement of slicerin, and it does not read slicerin's plan format. slicerin-kernel 0.2.0 publishes a Rust `Certificate` of `f64` usage fractions. That is not a re-derivable segment schema, so 0.1.0 ships no adapter.

## What a stranger can run

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --example summary
```

`determinism-cert` 0.1.3 declares rustc 1.75. The crate was measured to compile on rustc 1.70.0. Cargo 1.70 refuses the dependency on the declared rust-version unless the test is run as:

```text
cargo +1.70.0 test --ignore-rust-version
```

The frozen kills are in `PRE-REGISTRATION.md`.

## Compose

- `camel-exact` 0.1.2 for exact rational arithmetic
- `interval-core` 0.1.3 for outward enclosures used as a filter
- `determinism-cert` 0.1.3 for JSON, SHA-256, and a re-derived agreement verdict
- `honest-core` 0.1.2 for the verdict vocabulary and the receipt chain

No other dependencies. `unsafe` is forbidden. The declared MSRV is 1.70. The crate is unpublished (`publish = false`).

## Example

```rust
use speedplan_cert::verify_plan_json;

let plan = r#"{
  "schema": "speedplan-cert/plan/v0",
  "family": "constant-jerk-axes/v0",
  "axes": [
    {"name": "x", "v_max": "10/1", "a_max": "20/1", "j_max": "40/1"}
  ],
  "segments": [
    {
      "id": "seg-0",
      "duration": "1/1",
      "state": [
        {"axis": "x", "s": "0/1", "v": "0/1", "a": "0/1", "j": "8/1"}
      ]
    }
  ]
}"#;

let verdict = verify_plan_json(plan).unwrap();
assert!(verdict.accepted());
```

## Limits of the check

The declared family is constant jerk on each axis of each segment. A plan outside that family is outside this schema. Interval endpoints are scaled integers, which is the documented interval-core quantization. When the enclosure straddles a limit, the exact rational comparison decides. Overflow is `CouldNotLook`, not a pass.

`docs/source/` holds the dated slicerin fetches. Vendor sentences in those files are vendor claims.
