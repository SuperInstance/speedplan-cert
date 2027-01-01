# PRE-REGISTRATION — speedplan-cert 0.1.0

**Frozen:** 2027-01-01T01:13:04Z, before the first `cargo test` of this crate.
**Status:** kill text, fixtures, and thresholds below are not moved after measurement. A failed kill is a deliverable. Thresholds are not retuned.
**Scope:** mathematical re-derivation of a house-schema speed plan's named speed, acceleration, and jerk limits. This crate does not claim a physical milling result. slicerin milling is Alpha; the fetched README says none has been cut or milled yet. This crate is an independent witness, not an endorsement of slicerin.

## What this crate is

An independent re-deriver of S-curve speed-plan limit certificates. The house schemas are `speedplan-cert/plan/v0` and `speedplan-cert/certificate/v0`. The declared segment family is `constant-jerk-axes/v0`: on each segment, each named axis has constant jerk. Mid-segment velocity extrema are located exactly at `t* = -a0/j` when that time lies in `(0, T)`. There is no silent sampling.

The verifier re-derives the verdict from the plan bytes. A stored verdict is checked and never trusted.

Composed registry crates, by version: `camel-exact` 0.1.2, `interval-core` 0.1.3, `determinism-cert` 0.1.3, `honest-core` 0.1.2. No other dependencies. `#![forbid(unsafe_code)]`. Declared MSRV 1.70. `publish = false`.

`determinism-cert` 0.1.3 declares `rust-version = 1.75`. Cargo refuses that dependency on rustc 1.70 unless `--ignore-rust-version` is passed. A compile probe on 2027-01-01 built `determinism-cert` 0.1.3 with rustc 1.70.0 under that flag. The 1.70 gate for this crate is `cargo +1.70.0 test --ignore-rust-version`. That flag is a Cargo metadata bypass, not a change to the kill text.

slicerin's public 0.2.0 certificate is a Rust struct of `f64` usage fractions (`speed_use`, `acceleration_use`, `jerk_use`, `deviation`, `gap`), not a re-derivable segment schema. No slicerin adapter ships in 0.1.0.

## Frozen fixture identities (sha256)

- `fixtures/clean-single.json` `b82f2cb02d3ecf89d361f1013f5d924886c5050af104919ab558a4b4a038abcc`
- `fixtures/clean-two-segment.json` `4906844b92751f0f37e2119c0947c221b06d0273a193e22110c1787d0bb6c844`
- `fixtures/clean-at-speed-limit.json` `fc838e250d74608dc1240f969438efb9cacf45aeea06ad9440f3737e05e56fb2`
- `fixtures/over-jerk.json` `c19c1dfdd1a3d01abcc015b6527fb6f5975f184b6317a450980ca81bb6ea6431`
- `fixtures/over-accel.json` `c01aab05747e18fe0c51e9d47d8cbb120032c2d3db447dfde4b503c33c2229e9`
- `fixtures/over-speed-mid.json` `139a5c85a8c48364231d1efaa96fd71316d757c3ab28528808a5ce7ff727c723`
- `fixtures/over-speed-end.json` `721b56a288db95365fdcffff0c4f66b3845f96289b5ccf26e68c31e6d8736a32`

## Frozen source identities (sha256), fetched 2027-01-01

- `docs/source/slicerin-kernel-crates-io-2027-01-01.json` `5aded0c46333cc39e03ea9636d0c27495a3f46326c6fd6d6a3f28e076819e87d`
- `docs/source/slicerin-README-github-2027-01-01.md` `dab803ba3311aa5e83c4bb94528d268161199aef3ec120ee3568279b05c82620`
- `docs/source/slicerin-kernel-0.2.0-crates-readme-2027-01-01.html` `bc3b9166aca90c6909b3521c0756f09f859c6f98243e4ae3500d305f4608850c`

## Declared arithmetic `[design]`

1. Every numeric literal in a plan is a camel-exact canonical rational `p/q`.
2. Limits `v_max`, `a_max`, and `j_max` are strictly positive. Duration is strictly positive.
3. On a segment, `a(t) = a0 + j*t`, `v(t) = v0 + a0*t + j*t^2/2`, `s(t) = s0 + v0*t + a0*t^2/2 + j*t^3/6`.
4. `|j|` is checked once per axis per segment. `|a|` is checked at `t = 0` and `t = T`. `|v|` is checked at `t = 0`, `t = T`, and at `t*` when `j != 0` and `0 < t* < T`.
5. Equality at a named limit is inside the limit. A violation is `|value| > limit`. Overshoot is `|value| - limit`.
6. The first violation is chosen in this order: segment order, then axis order as listed on the plan, then limit order `j_max`, `a_max`, `v_max`. For one limit, the reported point is the violating sample with the greatest overshoot; a tie keeps the earlier time.
7. Segment `k > 0` must start at the exact integrated `(s, v, a)` of segment `k-1`. Jerk may change at a breakpoint.
8. The interval filter uses scale `1000000`. A rational `r` is enclosed by `[floor(r * scale), ceil(r * scale)]`. The range enclosure of a quantity is the outward enclosure of its exact sample minimum and maximum, built with `interval-core`. The allowed box for a limit `L` uses an inner box `[ceil(-L * scale), floor(L * scale)]` for filter-accept and an outer box `[floor(-L * scale), ceil(L * scale)]` for filter-refuse. A straddle falls back to the exact comparison. The exact comparison is the decision.
9. Checked rational overflow is `CouldNotLook`, not acceptance.
10. A certificate stores the re-derived verdict, the SHA-256 of the canonical plan, and a `determinism-cert` bitwise envelope whose two devices are the stored verdict bytes and the re-derived verdict bytes. Verify rebuilds that envelope check and re-derives the kinematic verdict. Agreement of digests is required. A stored `PASS` whose re-derivation is not `PASS` is a forged certificate and is rejected.
11. Two issue runs on the same plan bytes must emit byte-identical certificate bytes.

## Kills

### K-OVERLIMIT

Each over-limit fixture is refused. The refusal names the violated segment and the violated limit, and the exact overshoot.

| fixture | segment | limit | overshoot |
|---|---|---|---|
| `over-jerk.json` | `seg-jerk` | `j_max` | `10/1` |
| `over-accel.json` | `seg-accel` | `a_max` | `2/1` |
| `over-speed-mid.json` | `seg-mid` | `v_max` | `1/1` |
| `over-speed-end.json` | `seg-end` | `v_max` | `1/1` |

`over-speed-mid.json` is the endpoint-only bug class: `v(0) = 0/1` and `v(2) = 0/1`, both within `v_max = 4/1`, and the interior peak is `v(1) = 5/1`.

Kill fires if any of these four plans is accepted, or if a refusal omits the named segment or the named limit, or if the reported overshoot differs from the table. Denominator: `4/4` refused with the named segment, limit, and overshoot. False accepts must be `0/4`.

### K-FORGED

Issue is not used. A certificate is assembled with stored verdict `PASS` over `fixtures/over-speed-mid.json`, whose re-derivation is a refusal. Verify must reject the certificate. The stored `PASS` is not accepted.

Kill fires if verify accepts that certificate. Denominator: `1/1` forged `PASS` rejected.

### K-CLEAN

Each clean fixture is accepted, and a certificate issued from it verifies.

| fixture | expected |
|---|---|
| `clean-single.json` | accept |
| `clean-two-segment.json` | accept |
| `clean-at-speed-limit.json` | accept |

Kill fires if any clean fixture is refused, or if its issued certificate fails verify. Denominator: `3/3` accepted and `3/3` certificates verified.

### K-DET

Two issue runs on `fixtures/clean-single.json` produce byte-identical certificate bytes.

Kill fires if the two byte strings differ. Denominator: `1/1` pair identical.

## Corpus rates reported beside the kills

- over-limit refused / over-limit fixtures
- clean accepted / clean fixtures
- false accepts / over-limit fixtures
- forged rejected / forged certificates

A rate without its denominator is not a result.

## Out of scope

- No slicerin plan is re-derived in 0.1.0.
- No G-code is checked.
- No physical axis, printer, laser, or mill is moved.
- Interval-core endpoints are scaled integers. The documented quantization limit of interval-core remains. Exact rational comparison is the decision path when the filter straddles.
