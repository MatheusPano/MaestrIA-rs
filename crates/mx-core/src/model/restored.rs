use serde_json::{Value, json};

use crate::json::{Obj, get_str};
use crate::text::{Time, iso8601, parse_iso8601};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreCause {
    Reboot,
    Ptyd,
}

impl RestoreCause {
    pub fn name(self) -> &'static str {
        match self {
            Self::Reboot => "reboot",
            Self::Ptyd => "ptyd",
        }
    }

    pub fn by_name(name: &str) -> Option<Self> {
        match name {
            "reboot" => Some(Self::Reboot),
            "ptyd" => Some(Self::Ptyd),
            _ => None,
        }
    }
}

/// Why the process of a restored tab was gone: `at` is the boot for a reboot, else the last time the app saw it alive.
#[derive(Debug, Clone, PartialEq)]
pub struct Restored {
    pub cause: RestoreCause,
    pub at: Time,
    pub seen_at: Option<Time>,
}

impl Restored {
    pub fn judge(boot: Option<Time>, seen_at: Option<Time>, now: Time) -> Restored {
        match boot {
            Some(boot) if seen_at.is_none_or(|seen| boot > seen) => Restored { cause: RestoreCause::Reboot, at: boot, seen_at },
            _ => Restored { cause: RestoreCause::Ptyd, at: seen_at.unwrap_or(now), seen_at },
        }
    }

    pub fn subtitle(&self) -> String {
        let when = self.at.format("%d/%m %H:%M");
        match self.cause {
            RestoreCause::Reboot => format!("Interrompida pelo reboot de {when} · clique pra retomar"),
            RestoreCause::Ptyd => format!("Interrompida: o ptyd caiu ({when}) · clique pra retomar"),
        }
    }

    pub fn to_json(&self) -> Value {
        let mut m = Obj::new();
        m.insert("cause".into(), json!(self.cause.name()));
        m.insert("at".into(), json!(iso8601(&self.at)));
        m.insert("seenAt".into(), self.seen_at.as_ref().map_or(Value::Null, |t| json!(iso8601(t))));
        Value::Object(m)
    }

    pub fn from_json(v: Option<&Value>) -> Option<Restored> {
        let m = v?.as_object()?;
        let cause = RestoreCause::by_name(get_str(m, "cause").lenient()?)?;
        let at = parse_iso8601(get_str(m, "at").lenient()?)?;
        let seen_at = get_str(m, "seenAt").lenient().and_then(parse_iso8601);
        Some(Restored { cause, at, seen_at })
    }
}
