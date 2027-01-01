//! House speed-plan schema `speedplan-cert/plan/v0`.

use camel_exact::Rat;
use determinism_cert::json::{parse_json, Json};

/// Plan schema tag.
pub const PLAN_SCHEMA: &str = "speedplan-cert/plan/v0";
/// Declared constant-jerk segment family.
pub const PLAN_FAMILY: &str = "constant-jerk-axes/v0";

/// Why a plan document was refused before any limit check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    /// The document is not the house schema.
    Malformed(String),
    /// Exact arithmetic overflowed while reading a value.
    Overflow,
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::Malformed(m) => write!(f, "malformed plan: {m}"),
            PlanError::Overflow => write!(f, "plan arithmetic overflow"),
        }
    }
}

impl std::error::Error for PlanError {}

/// Named axis limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxisLimit {
    /// Axis name.
    pub name: String,
    /// Speed limit, strictly positive.
    pub v_max: Rat,
    /// Acceleration limit, strictly positive.
    pub a_max: Rat,
    /// Jerk limit, strictly positive.
    pub j_max: Rat,
}

/// Axis state at the start of a segment. Jerk is constant on the segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxisState {
    /// Axis name.
    pub axis: String,
    /// Position.
    pub s: Rat,
    /// Speed.
    pub v: Rat,
    /// Acceleration.
    pub a: Rat,
    /// Constant jerk on this segment.
    pub j: Rat,
}

/// One constant-jerk segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Segment id.
    pub id: String,
    /// Duration, strictly positive.
    pub duration: Rat,
    /// Start state of every named axis.
    pub state: Vec<AxisState>,
}

/// A parsed house-schema plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Named limits, in document order.
    pub axes: Vec<AxisLimit>,
    /// Segments, in order.
    pub segments: Vec<Segment>,
    /// Canonical JSON of the parsed plan.
    pub canonical: String,
}

fn malformed(msg: impl Into<String>) -> PlanError {
    PlanError::Malformed(msg.into())
}

fn require_obj<'a>(v: &'a Json, what: &str) -> Result<&'a [(String, Json)], PlanError> {
    v.as_obj()
        .ok_or_else(|| malformed(format!("{what} must be an object")))
}

fn reject_unknown(obj: &[(String, Json)], allowed: &[&str], what: &str) -> Result<(), PlanError> {
    for (k, _) in obj {
        if !allowed.contains(&k.as_str()) {
            return Err(malformed(format!("{what} has unknown key {k}")));
        }
    }
    Ok(())
}

fn require_key<'a>(
    obj: &'a [(String, Json)],
    key: &str,
    what: &str,
) -> Result<&'a Json, PlanError> {
    obj.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| malformed(format!("{what}.{key} is required")))
}

fn require_str<'a>(obj: &'a [(String, Json)], key: &str, what: &str) -> Result<&'a str, PlanError> {
    require_key(obj, key, what)?
        .as_str()
        .ok_or_else(|| malformed(format!("{what}.{key} must be a string")))
}

fn require_rat(obj: &[(String, Json)], key: &str, what: &str) -> Result<Rat, PlanError> {
    let s = require_str(obj, key, what)?;
    Rat::parse_canonical(s).map_err(|e| match e {
        camel_exact::ExactError::Overflow => PlanError::Overflow,
        _ => malformed(format!("{what}.{key} is not a canonical rational")),
    })
}

fn name_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn reject_floats(v: &Json, path: &str) -> Result<(), PlanError> {
    match v {
        Json::Float(_) => Err(malformed(format!("{path} must not be a float"))),
        Json::Arr(items) => {
            for (i, item) in items.iter().enumerate() {
                reject_floats(item, &format!("{path}[{i}]"))?;
            }
            Ok(())
        }
        Json::Obj(fields) => {
            for (k, val) in fields {
                reject_floats(val, &format!("{path}.{k}"))?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Parse a house-schema plan. Floats, unknown keys, and non-canonical rationals are refused.
pub fn parse_plan_json(text: &str) -> Result<Plan, PlanError> {
    let doc = parse_json(text).map_err(malformed)?;
    reject_floats(&doc, "$")?;
    let obj = require_obj(&doc, "plan")?;
    reject_unknown(obj, &["schema", "family", "axes", "segments"], "plan")?;
    if require_str(obj, "schema", "plan")? != PLAN_SCHEMA {
        return Err(malformed("schema must be speedplan-cert/plan/v0"));
    }
    if require_str(obj, "family", "plan")? != PLAN_FAMILY {
        return Err(malformed("family must be constant-jerk-axes/v0"));
    }
    let axes_j = require_key(obj, "axes", "plan")?
        .as_array()
        .ok_or_else(|| malformed("plan.axes must be an array"))?;
    if axes_j.is_empty() {
        return Err(malformed("plan.axes must name at least one axis"));
    }
    let mut axes = Vec::new();
    for (i, ax) in axes_j.iter().enumerate() {
        let what = format!("axes[{i}]");
        let ao = require_obj(ax, &what)?;
        reject_unknown(ao, &["name", "v_max", "a_max", "j_max"], &what)?;
        let name = require_str(ao, "name", &what)?.to_string();
        if !name_ok(&name) {
            return Err(malformed(format!("{what}.name is not a usable axis name")));
        }
        if axes.iter().any(|a: &AxisLimit| a.name == name) {
            return Err(malformed(format!("duplicate axis {name}")));
        }
        let v_max = require_rat(ao, "v_max", &what)?;
        let a_max = require_rat(ao, "a_max", &what)?;
        let j_max = require_rat(ao, "j_max", &what)?;
        if !v_max.is_pos() || !a_max.is_pos() || !j_max.is_pos() {
            return Err(malformed(format!(
                "{what} limits must be strictly positive"
            )));
        }
        axes.push(AxisLimit {
            name,
            v_max,
            a_max,
            j_max,
        });
    }
    let segs_j = require_key(obj, "segments", "plan")?
        .as_array()
        .ok_or_else(|| malformed("plan.segments must be an array"))?;
    if segs_j.is_empty() {
        return Err(malformed("plan.segments must contain at least one segment"));
    }
    let mut segments = Vec::new();
    for (i, seg) in segs_j.iter().enumerate() {
        let what = format!("segments[{i}]");
        let so = require_obj(seg, &what)?;
        reject_unknown(so, &["id", "duration", "state"], &what)?;
        let id = require_str(so, "id", &what)?.to_string();
        if !name_ok(&id) {
            return Err(malformed(format!("{what}.id is not a usable segment id")));
        }
        if segments.iter().any(|s: &Segment| s.id == id) {
            return Err(malformed(format!("duplicate segment id {id}")));
        }
        let duration = require_rat(so, "duration", &what)?;
        if !duration.is_pos() {
            return Err(malformed(format!(
                "{what}.duration must be strictly positive"
            )));
        }
        let state_j = require_key(so, "state", &what)?
            .as_array()
            .ok_or_else(|| malformed(format!("{what}.state must be an array")))?;
        if state_j.len() != axes.len() {
            return Err(malformed(format!(
                "{what}.state must name every axis exactly once"
            )));
        }
        let mut state = Vec::new();
        for (k, st) in state_j.iter().enumerate() {
            let sw = format!("{what}.state[{k}]");
            let sto = require_obj(st, &sw)?;
            reject_unknown(sto, &["axis", "s", "v", "a", "j"], &sw)?;
            let axis = require_str(sto, "axis", &sw)?.to_string();
            if axis != axes[k].name {
                return Err(malformed(format!(
                    "{sw}.axis must be {} in plan axis order",
                    axes[k].name
                )));
            }
            state.push(AxisState {
                axis,
                s: require_rat(sto, "s", &sw)?,
                v: require_rat(sto, "v", &sw)?,
                a: require_rat(sto, "a", &sw)?,
                j: require_rat(sto, "j", &sw)?,
            });
        }
        segments.push(Segment {
            id,
            duration,
            state,
        });
    }
    Ok(Plan {
        axes,
        segments,
        canonical: doc.canonical(),
    })
}
