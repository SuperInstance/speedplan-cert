//! Re-derive speed, acceleration, and jerk limits from plan segments.

use camel_exact::{ExactError, Rat};
use honest_core::{Refusal, Verdict};
use interval_core::Interval;

use crate::plan::{parse_plan_json, AxisState, Plan, PlanError};
use crate::FILTER_SCALE;

/// Named limit that a segment can violate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitName {
    /// Jerk limit.
    JMax,
    /// Acceleration limit.
    AMax,
    /// Speed limit.
    VMax,
}

impl LimitName {
    /// Wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            LimitName::JMax => "j_max",
            LimitName::AMax => "a_max",
            LimitName::VMax => "v_max",
        }
    }
}

/// One named limit violation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// Segment id.
    pub segment: String,
    /// Axis name.
    pub axis: String,
    /// Which named limit.
    pub limit: LimitName,
    /// Time within the segment.
    pub time: Rat,
    /// Exact value at that time.
    pub value: Rat,
    /// Named bound.
    pub bound: Rat,
    /// `|value| - bound`.
    pub overshoot: Rat,
}

/// Re-derived plan verdict. The stored certificate is not an input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanVerdict {
    /// honest-core verdict.
    pub verdict: Verdict,
    /// First violation, when the plan exceeds a named limit.
    pub violation: Option<Violation>,
    /// Continuity or schema detail, when refused for a reason other than a limit.
    pub detail: Option<String>,
    /// Interval-filter decisions that agreed with the exact path, over decisions attempted.
    pub filter_agreed: u32,
    /// Interval-filter decisions attempted.
    pub filter_attempted: u32,
}

impl PlanVerdict {
    /// True only when the re-derived verdict is acceptance.
    pub fn accepted(&self) -> bool {
        self.verdict.accepted()
    }

    /// Stable verdict token stored in a certificate.
    pub fn token(&self) -> &'static str {
        if self.accepted() {
            "PASS"
        } else if matches!(self.verdict, Verdict::CouldNotLook) {
            "COULD-NOT-LOOK"
        } else {
            "REFUSED"
        }
    }
}

fn overflow() -> PlanVerdict {
    PlanVerdict {
        verdict: Verdict::CouldNotLook,
        violation: None,
        detail: Some("exact arithmetic overflow".into()),
        filter_agreed: 0,
        filter_attempted: 0,
    }
}

fn refuse(why: Refusal, detail: impl Into<String>) -> PlanVerdict {
    PlanVerdict {
        verdict: Verdict::refuse(why),
        violation: None,
        detail: Some(detail.into()),
        filter_agreed: 0,
        filter_attempted: 0,
    }
}

fn rat_abs(r: Rat) -> Result<Rat, ExactError> {
    if r.is_neg() {
        Rat::from_int(0).sub(r)
    } else {
        Ok(r)
    }
}

fn half() -> Rat {
    Rat::new(1, 2).expect("1/2")
}

fn sixth() -> Rat {
    Rat::new(1, 6).expect("1/6")
}

fn eval_a(st: &AxisState, t: Rat) -> Result<Rat, ExactError> {
    st.a.add(st.j.mul(t)?)
}

fn eval_v(st: &AxisState, t: Rat) -> Result<Rat, ExactError> {
    let t2 = t.mul(t)?;
    st.v.add(st.a.mul(t)?)?.add(st.j.mul(t2)?.mul(half())?)
}

fn eval_s(st: &AxisState, t: Rat) -> Result<Rat, ExactError> {
    let t2 = t.mul(t)?;
    let t3 = t2.mul(t)?;
    st.s.add(st.v.mul(t)?)?
        .add(st.a.mul(t2)?.mul(half())?)?
        .add(st.j.mul(t3)?.mul(sixth())?)
}

fn div_floor(n: i128, d: i128) -> i128 {
    let q = n / d;
    let r = n % d;
    if r != 0 && n < 0 {
        q - 1
    } else {
        q
    }
}

fn div_ceil(n: i128, d: i128) -> i128 {
    let q = n / d;
    let r = n % d;
    if r != 0 && n > 0 {
        q + 1
    } else {
        q
    }
}

fn scaled_bounds(r: Rat) -> Result<(i128, i128), ExactError> {
    let n = r
        .num()
        .checked_mul(FILTER_SCALE)
        .ok_or(ExactError::Overflow)?;
    let d = r.den();
    Ok((div_floor(n, d), div_ceil(n, d)))
}

fn enclose(r: Rat) -> Result<Interval, ExactError> {
    let (lo, hi) = scaled_bounds(r)?;
    Interval::new(lo, hi).map_err(|_| ExactError::Overflow)
}

fn inner_box(limit: Rat) -> Result<Interval, ExactError> {
    // Inner box: ceil(-L * scale) ..= floor(L * scale).
    let pos_floor = scaled_bounds(limit)?.0;
    let neg = Rat::from_int(0).sub(limit)?;
    let neg_ceil = scaled_bounds(neg)?.1;
    Interval::new(neg_ceil, pos_floor).map_err(|_| ExactError::Overflow)
}

fn outer_box(limit: Rat) -> Result<Interval, ExactError> {
    let neg = Rat::from_int(0).sub(limit)?;
    let (lo, _) = scaled_bounds(neg)?;
    let (_, hi) = scaled_bounds(limit)?;
    Interval::new(lo, hi).map_err(|_| ExactError::Overflow)
}

fn range_enclosure(samples: &[Rat]) -> Result<Interval, ExactError> {
    let mut min = samples[0];
    let mut max = samples[0];
    for s in samples.iter().copied().skip(1) {
        if s < min {
            min = s;
        }
        if s > max {
            max = s;
        }
    }
    Ok(enclose(min)?.hull(enclose(max)?))
}

/// Polynomial enclosure of v(t) on [0, T] using interval-core add, mul, and div.
fn poly_v_enclosure(st: &AxisState, duration: Rat) -> Result<Interval, ExactError> {
    let t = Interval::new(0, scaled_bounds(duration)?.1).map_err(|_| ExactError::Overflow)?;
    let scale = Interval::new(FILTER_SCALE, FILTER_SCALE).map_err(|_| ExactError::Overflow)?;
    let v0 = enclose(st.v)?;
    let a0 = enclose(st.a)?;
    let j0 = enclose(st.j)?;
    let half_j = j0
        .div(Interval::new(2, 2).map_err(|_| ExactError::Overflow)?)
        .map_err(|_| ExactError::Overflow)?;
    let at = a0.mul(t).map_err(|_| ExactError::Overflow)?;
    let at_s = at.div(scale).map_err(|_| ExactError::Overflow)?;
    let t2 = t.mul(t).map_err(|_| ExactError::Overflow)?;
    let scale2 = scale.mul(scale).map_err(|_| ExactError::Overflow)?;
    let jt2 = half_j.mul(t2).map_err(|_| ExactError::Overflow)?;
    let jt2_s = jt2.div(scale2).map_err(|_| ExactError::Overflow)?;
    v0.add(at_s)
        .map_err(|_| ExactError::Overflow)?
        .add(jt2_s)
        .map_err(|_| ExactError::Overflow)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FilterDecision {
    Accept,
    Refuse,
    Straddle,
}

fn filter_range(
    samples: &[Rat],
    limit: Rat,
    extra: Option<Interval>,
) -> Result<FilterDecision, ExactError> {
    let mut enc = range_enclosure(samples)?;
    if let Some(poly) = extra {
        let both = enc.intersect(poly);
        if !both.is_empty() {
            enc = both;
        }
    }
    let inner = inner_box(limit)?;
    let outer = outer_box(limit)?;
    if enc.is_subset_of(inner) {
        Ok(FilterDecision::Accept)
    } else if enc.intersect(outer).is_empty() {
        Ok(FilterDecision::Refuse)
    } else {
        Ok(FilterDecision::Straddle)
    }
}

struct Sample {
    time: Rat,
    value: Rat,
}

fn worst_violation(samples: &[Sample], limit: Rat) -> Result<Option<(Rat, Rat, Rat)>, ExactError> {
    let mut best: Option<(Rat, Rat, Rat)> = None;
    for s in samples {
        let mag = rat_abs(s.value)?;
        if mag > limit {
            let over = mag.sub(limit)?;
            let take = match best {
                None => true,
                Some((_, _, prev)) => over > prev,
            };
            if take {
                best = Some((s.time, s.value, over));
            }
        }
    }
    Ok(best)
}

fn exact_holds(samples: &[Sample], limit: Rat) -> Result<bool, ExactError> {
    Ok(worst_violation(samples, limit)?.is_none())
}

/// Re-derive the verdict of a parsed plan.
pub fn verify_plan(plan: &Plan) -> PlanVerdict {
    match verify_plan_inner(plan) {
        Ok(v) => v,
        Err(ExactError::Overflow) => overflow(),
        Err(_) => overflow(),
    }
}

fn verify_plan_inner(plan: &Plan) -> Result<PlanVerdict, ExactError> {
    let mut filter_agreed = 0u32;
    let mut filter_attempted = 0u32;

    for (si, seg) in plan.segments.iter().enumerate() {
        if si > 0 {
            let prev = &plan.segments[si - 1];
            for (ai, st) in seg.state.iter().enumerate() {
                let pst = &prev.state[ai];
                let s_end = eval_s(pst, prev.duration)?;
                let v_end = eval_v(pst, prev.duration)?;
                let a_end = eval_a(pst, prev.duration)?;
                if st.s != s_end || st.v != v_end || st.a != a_end {
                    return Ok(refuse(
                        Refusal::Inconsistent,
                        format!(
                            "segment {} axis {} start state does not match the previous segment",
                            seg.id, st.axis
                        ),
                    ));
                }
            }
        }

        for (ai, st) in seg.state.iter().enumerate() {
            let lim = &plan.axes[ai];

            // jerk
            let j_samples = [st.j];
            let j_exact = exact_holds(
                &[Sample {
                    time: Rat::from_int(0),
                    value: st.j,
                }],
                lim.j_max,
            )?;
            match filter_range(&j_samples, lim.j_max, None) {
                Ok(dec) => {
                    filter_attempted += 1;
                    let filter_ok = match dec {
                        FilterDecision::Accept => true,
                        FilterDecision::Refuse => false,
                        FilterDecision::Straddle => j_exact,
                    };
                    if filter_ok == j_exact {
                        filter_agreed += 1;
                    }
                }
                Err(ExactError::Overflow) => {}
                Err(e) => return Err(e),
            }
            if let Some((time, value, overshoot)) = worst_violation(
                &[Sample {
                    time: Rat::from_int(0),
                    value: st.j,
                }],
                lim.j_max,
            )? {
                return Ok(limit_refuse(
                    seg.id.clone(),
                    st.axis.clone(),
                    LimitName::JMax,
                    time,
                    value,
                    lim.j_max,
                    overshoot,
                    filter_agreed,
                    filter_attempted,
                ));
            }

            // acceleration at endpoints; a is monotone on a constant-jerk segment
            let a_samples = [
                Sample {
                    time: Rat::from_int(0),
                    value: st.a,
                },
                Sample {
                    time: seg.duration,
                    value: eval_a(st, seg.duration)?,
                },
            ];
            let a_vals = [a_samples[0].value, a_samples[1].value];
            let a_exact = exact_holds(&a_samples, lim.a_max)?;
            if let Ok(dec) = filter_range(&a_vals, lim.a_max, None) {
                filter_attempted += 1;
                let filter_ok = match dec {
                    FilterDecision::Accept => true,
                    FilterDecision::Refuse => false,
                    FilterDecision::Straddle => a_exact,
                };
                if filter_ok == a_exact {
                    filter_agreed += 1;
                }
            }
            if let Some((time, value, overshoot)) = worst_violation(&a_samples, lim.a_max)? {
                return Ok(limit_refuse(
                    seg.id.clone(),
                    st.axis.clone(),
                    LimitName::AMax,
                    time,
                    value,
                    lim.a_max,
                    overshoot,
                    filter_agreed,
                    filter_attempted,
                ));
            }

            // speed at endpoints and at the exact interior critical point
            let mut v_samples = vec![
                Sample {
                    time: Rat::from_int(0),
                    value: st.v,
                },
                Sample {
                    time: seg.duration,
                    value: eval_v(st, seg.duration)?,
                },
            ];
            if !st.j.is_zero() {
                let t_star = Rat::from_int(0).sub(st.a)?.div(st.j)?;
                if t_star.is_pos() && t_star < seg.duration {
                    v_samples.push(Sample {
                        time: t_star,
                        value: eval_v(st, t_star)?,
                    });
                }
            }
            let v_vals: Vec<Rat> = v_samples.iter().map(|s| s.value).collect();
            let v_exact = exact_holds(&v_samples, lim.v_max)?;
            let poly = poly_v_enclosure(st, seg.duration).ok();
            if let Ok(dec) = filter_range(&v_vals, lim.v_max, poly) {
                filter_attempted += 1;
                let filter_ok = match dec {
                    FilterDecision::Accept => true,
                    FilterDecision::Refuse => false,
                    FilterDecision::Straddle => v_exact,
                };
                if filter_ok == v_exact {
                    filter_agreed += 1;
                }
            }
            if let Some((time, value, overshoot)) = worst_violation(&v_samples, lim.v_max)? {
                return Ok(limit_refuse(
                    seg.id.clone(),
                    st.axis.clone(),
                    LimitName::VMax,
                    time,
                    value,
                    lim.v_max,
                    overshoot,
                    filter_agreed,
                    filter_attempted,
                ));
            }
        }
    }

    Ok(PlanVerdict {
        verdict: Verdict::Accept,
        violation: None,
        detail: None,
        filter_agreed,
        filter_attempted,
    })
}

#[allow(clippy::too_many_arguments)]
fn limit_refuse(
    segment: String,
    axis: String,
    limit: LimitName,
    time: Rat,
    value: Rat,
    bound: Rat,
    overshoot: Rat,
    filter_agreed: u32,
    filter_attempted: u32,
) -> PlanVerdict {
    PlanVerdict {
        verdict: Verdict::refuse(Refusal::Infeasible),
        violation: Some(Violation {
            segment,
            axis,
            limit,
            time,
            value,
            bound,
            overshoot,
        }),
        detail: None,
        filter_agreed,
        filter_attempted,
    }
}

/// Parse and re-derive a plan from JSON text.
pub fn verify_plan_json(text: &str) -> Result<PlanVerdict, PlanError> {
    let plan = parse_plan_json(text)?;
    Ok(verify_plan(&plan))
}
