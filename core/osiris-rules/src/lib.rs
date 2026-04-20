//! Hand-rolled rules engine v0.
//!
//! v0 strategy: a tiny set of explicit Rust matchers. We deliberately avoid
//! pulling in CEL/Drools until we know the rule shape. Each rule looks at a
//! single Detection and produces a (RiskLevel, Action) verdict. The first
//! matching rule wins.

pub mod pb {
    include!("pb/osiris.v1.rs");
}

use pb::{Action, Decision, Detection, ObjectClass, RiskLevel};

#[derive(Default)]
pub struct Engine {
    // future: configurable rule list, zone polygons, time-of-day modifiers.
}

impl Engine {
    pub fn evaluate(&self, det: &Detection) -> Decision {
        let class = ObjectClass::try_from(det.class).unwrap_or(ObjectClass::Unspecified);
        let (risk, action, reason) = match class {
            ObjectClass::Weapon => (RiskLevel::Critical, Action::Alert, "Weapon detected"),
            ObjectClass::Drone => (RiskLevel::High, Action::Investigate, "Aerial intrusion"),
            ObjectClass::Person if det.confidence > 0.85 => {
                (RiskLevel::Medium, Action::Track, "Person — high confidence")
            }
            ObjectClass::Person => (RiskLevel::Low, Action::Monitor, "Person — low confidence"),
            ObjectClass::Vehicle => (RiskLevel::Low, Action::Monitor, "Vehicle"),
            _ => (RiskLevel::Nominal, Action::Monitor, "Tracked"),
        };

        Decision {
            track_id:      det.track_id.clone(),
            action:        action as i32,
            risk:          risk as i32,
            confidence:    det.confidence,
            reason:        reason.into(),
            bbox:          det.bbox.clone(),
            class:         det.class,
            velocity:      det.velocity.clone(),
            ts_ns:         det.ts_ns,
            llm_escalated: false,
        }
    }
}
