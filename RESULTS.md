# RESULTS — speedplan-cert 0.1.0

**Run:** 2027-01-01, after `PRE-REGISTRATION.md` was frozen.
**PRE-REGISTRATION.md sha256:** `5e3fdabeab090c7fba93627ff2405567ba983137b240b8b21e8cd2cb942cb73e`
**Kill text:** not retuned.

This run re-derives house-schema speed-plan limits. It is not a physical milling result. The slicerin README fetched 2027-01-01 says CNC milling is Alpha and that none has been cut or milled yet. [vendor-claim] for that sentence; [verified-by-fetch] that the sentence was on the page.

## Gates

| gate | result |
|---|---|
| `cargo test` on rustc 1.99.1 | 12/12: 5 corpus, 6 kills, 1 doctest |
| `cargo +1.70.0 test --ignore-rust-version` | 12/12: 5 corpus, 6 kills, 1 doctest |
| `cargo +1.70.0 test` without the flag | refused before compile: `determinism-cert` 0.1.3 declares rustc 1.75 |
| `cargo +1.75.0 test --locked` (shipped MSRV gate) | 12/12: 5 corpus, 6 kills, 1 doctest |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

The 1.70 flag bypasses Cargo's rust-version metadata check. The same 12 tests compiled and passed on rustc 1.70.0.

## Kills

| kill | measured | fired |
|---|---|---|
| K-OVERLIMIT | refused with named segment, limit, and overshoot 4/4; false accepts 0/4 | no |
| K-FORGED | forged `PASS` rejected 1/1 | no |
| K-CLEAN | clean plans accepted 3/3; issued certificates verified 3/3 | no |
| K-DET | byte-identical issue pairs 1/1 | no |

### K-OVERLIMIT rows

| fixture | segment | limit | overshoot |
|---|---|---|---|
| over-jerk.json | seg-jerk | j_max | 10/1 |
| over-accel.json | seg-accel | a_max | 2/1 |
| over-speed-mid.json | seg-mid | v_max | 1/1 |
| over-speed-end.json | seg-end | v_max | 1/1 |

`over-speed-mid.json` peak is at `t = 1/1` with `v = 5/1`. Both endpoints are speed `0/1`, inside `v_max = 4/1`. The refusal names `seg-mid` and `v_max`.

### CLI smoke, same fixtures

- `verify-plan fixtures/clean-single.json` printed `PASS`, exit 0. 1/1.
- `verify-plan fixtures/over-speed-mid.json` printed `REFUSED segment=seg-mid axis=x limit=v_max overshoot=1/1`, exit 1. 1/1.

## Other measured rates

- interval filter agreed with the exact decision on 21/21 attempted checks across the 7 frozen fixtures. A refused plan stops at the first violation, so 21 is the number of checks that ran, not 7 times 3 limits.
- float duration refused: 1/1
- broken continuity refused: 1/1

## What this run does not show

- No slicerin plan was parsed. 0/0 slicerin certificates re-derived.
- No G-code was checked.
- No machine moved. Physical milling remains unmeasured here, and the vendor page says none has been cut or milled yet.
- This crate ships with `publish = true`.

## MSRV correction (post-measurement metadata fix, not a kill retune)

The pre-registration declared MSRV 1.70 on the strength of a compile probe using `--ignore-rust-version`. That flag bypasses Cargo's rust-version metadata check; it does not make 1.70 a supported toolchain for a stranger, because Cargo refuses `determinism-cert` 0.1.3 (declared rustc 1.75) on rustc 1.70 without the flag. House law inherits the MSRV from the composed organs, so the shipped declaration is corrected to `rust-version = "1.75"` and the shipped MSRV gate is `cargo +1.75.0 test --locked`. The frozen `PRE-REGISTRATION.md` text is unchanged (its sha256 still verifies); the 1.70 bypass probe above remains a measured curiosity, not a support claim. No kill, fixture, or threshold was moved.
