use chrono::{Local, TimeZone};
use mx_core::model::{RestoreCause, Restored};
use mx_core::persist::PaneEntry;
use mx_core::text::Time;
use serde_json::json;

fn at(d: u32, h: u32) -> Time {
    Local.with_ymd_and_hms(2026, 12, d, h, 0, 0).unwrap()
}

#[test]
fn a_boot_after_the_last_save_is_a_reboot_at_the_boot() {
    let r = Restored::judge(Some(at(5, 12)), Some(at(5, 9)), at(5, 13));
    assert_eq!((r.cause, r.at, r.seen_at), (RestoreCause::Reboot, at(5, 12), Some(at(5, 9))));
}

#[test]
fn a_boot_before_the_last_save_blames_the_daemon_at_the_last_save() {
    let r = Restored::judge(Some(at(1, 8)), Some(at(5, 9)), at(5, 13));
    assert_eq!((r.cause, r.at), (RestoreCause::Ptyd, at(5, 9)));
}

#[test]
fn without_a_boot_time_the_daemon_is_blamed() {
    let r = Restored::judge(None, None, at(5, 13));
    assert_eq!((r.cause, r.at), (RestoreCause::Ptyd, at(5, 13)));
}

#[test]
fn the_subtitle_names_the_cause_and_the_time() {
    let r = Restored::judge(Some(at(5, 12)), None, at(5, 13));
    assert_eq!(r.subtitle(), "Interrompida pelo reboot de 05/12 12:00 · clique pra retomar");
}

#[test]
fn the_record_round_trips_through_a_pane_entry() {
    let r = Restored::judge(Some(at(5, 12)), Some(at(5, 9)), at(5, 13));
    let pane = json!({"kind": "claude", "cwd": "/r", "sessionId": "s", "hibernated": true, "restored": r.to_json()});
    let entry = PaneEntry::parse(pane.as_object().unwrap(), at(5, 13));
    assert_eq!(entry.restored, Some(r));
}

#[test]
fn an_unknown_cause_is_dropped() {
    assert_eq!(Restored::from_json(Some(&json!({"cause": "meteor", "at": "2026-12-05T12:00:00.000"}))), None);
}
