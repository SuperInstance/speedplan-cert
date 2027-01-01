#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Independent re-deriver for house-schema S-curve speed-plan limits.
//!
//! A plan names per-axis speed, acceleration, and jerk limits and a sequence
//! of constant-jerk segments. [`verify_plan_json`] re-derives whether every
//! named limit holds. A stored certificate verdict is checked by
//! [`verify_certificate_json`] and is never trusted.
//!
//! This crate checks the plan arithmetic. It does not claim a physical
//! milling result.

mod certificate;
mod check;
mod plan;

pub use certificate::{issue_certificate_json, verify_certificate_json, CertificateCheck};
pub use check::{verify_plan, verify_plan_json, LimitName, PlanVerdict, Violation};
pub use plan::{parse_plan_json, AxisLimit, AxisState, Plan, Segment, PLAN_FAMILY, PLAN_SCHEMA};

/// Certificate schema tag.
pub const CERT_SCHEMA: &str = "speedplan-cert/certificate/v0";

/// Interval-filter scale frozen in `PRE-REGISTRATION.md`.
pub const FILTER_SCALE: i128 = 1_000_000;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
