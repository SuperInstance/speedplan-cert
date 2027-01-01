# slicerin-kernel 0.2.0 public speed-plan types

**Fetched:** 2027-01-01
**Sources:** docs.rs pages for slicerin-kernel 0.2.0, and the published crate whose sha256 is `efd47826e56e0258e52936435f87e6717915d74ca817337031cabedc4fb79157`
**Label:** [verified-by-fetch] for the type shapes. Descriptions of what the certificate proves are [vendor-claim].

Public shapes read from the crate source `src/kinematics/speed.rs`:

```rust
pub struct SpeedPlan {
    pub phases: Vec<Phase>,
    pub certificate: Certificate,
}

pub struct Phase {
    pub leg: usize,
    pub length: f64,
    pub start_speed: f64,
    pub end_speed: f64,
    pub start_acceleration: f64,
    pub end_acceleration: f64,
}

pub struct Certificate {
    pub deviation: f64,
    pub gap: f64,
    pub speed_use: f64,
    pub acceleration_use: f64,
    pub jerk_use: f64,
}
```

docs.rs 0.2.0 describes `Certificate` as "Proven bounds of a motion, calculated with intervals from the finished plan." That sentence is a [vendor-claim]. The fields are `f64` usage fractions and millimetre bounds. They are not a segment list a second implementation can re-derive from exact breakpoints.

`MotionLimits` carries per-axis `speed`, `acceleration`, and `jerk` as `Vec3`, plus a corner `deviation`.

## Adapter decision

The Rust types are public. They are not a stable interchange schema of exact rational segments. speedplan-cert 0.1.0 therefore keeps the house schema and does not ship a slicerin adapter. An adapter remains a follow-up, and only if a re-derivable plan encoding is published and stays stable.

This note does not copy slicerin's planner. The crate tarball was read for the public field names above.
