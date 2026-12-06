use std::time::Duration;

use gpui::Task;

pub const HIDE_AFTER: Duration = Duration::from_millis(260);
pub const EDGE: f32 = 6.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Rail,
    Edge,
    Panel,
}

#[derive(Default)]
pub struct Peek {
    pub open: bool,
    rail: bool,
    edge: bool,
    panel: bool,
    pub hide: Option<Task<()>>,
}

impl Peek {
    pub fn hovered(&self) -> bool {
        self.rail || self.edge || self.panel
    }

    pub fn set(&mut self, zone: Zone, on: bool) {
        match zone {
            Zone::Rail => self.rail = on,
            Zone::Edge => self.edge = on,
            Zone::Panel => self.panel = on,
        }
    }

    pub fn wants_hide(&self, on: bool) -> bool {
        !on && self.open && !self.hovered()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaving_one_zone_while_on_another_keeps_the_sidebar_open() {
        let mut p = Peek { open: true, ..Peek::default() };
        p.set(Zone::Rail, true);
        p.set(Zone::Panel, true);
        p.set(Zone::Rail, false);
        assert!(!p.wants_hide(false));
        p.set(Zone::Panel, false);
        assert!(p.wants_hide(false));
    }

    #[test]
    fn a_closed_sidebar_has_nothing_to_hide() {
        let p = Peek::default();
        assert!(!p.wants_hide(false));
    }
}
