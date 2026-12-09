use chrono::TimeDelta;
use mx_core::model::{ClaudeStatus, RestoreCause, TabKind};
use mx_core::persist::Layout;
use serde_json::{Value, json};

use super::{Rig, at};

fn pane(rig: &mut Rig, extra: Value) -> serde_json::Map<String, Value> {
    let root = rig.mkdir("repo");
    rig.folder(&root, "repo");
    let mut p = json!({"folderRoot": root, "kind": "claude", "cwd": root, "sessionId": "sess-1", "tabId": "tabold_3"});
    for (k, v) in extra.as_object().cloned().unwrap_or_default() {
        p[k] = v;
    }
    p.as_object().cloned().unwrap()
}

fn restore_one(rig: &mut Rig, extra: Value) -> String {
    let p = pane(rig, extra);
    rig.s.restore_layout(&Layout { panes: vec![p], ..Layout::default() });
    rig.s.tabs().first().unwrap().id.clone()
}

#[test]
fn a_claude_lost_to_a_reboot_comes_back_parked_with_the_boot_time() {
    let mut rig = Rig::new();
    let boot = at(2026, 9, 18, 8, 0);
    rig.s.opts.boot_time = Some(boot);
    rig.s.config_seen = Some(at(2026, 9, 17, 23, 0));
    let id = restore_one(&mut rig, json!({}));
    let r = rig.t(&id).restored.clone().unwrap();
    assert_eq!((r.cause, r.at, r.seen_at), (RestoreCause::Reboot, boot, Some(at(2026, 9, 17, 23, 0))));
    assert_eq!(rig.t(&id).status(), ClaudeStatus::Ended);
    assert_eq!(rig.terms.log(&id).remarks, [r.subtitle()]);
}

#[test]
fn a_claude_lost_without_a_reboot_blames_the_daemon_at_the_last_save() {
    let mut rig = Rig::new();
    rig.s.opts.boot_time = Some(at(2026, 9, 1, 8, 0));
    rig.s.config_seen = Some(at(2026, 9, 18, 11, 0));
    let id = restore_one(&mut rig, json!({}));
    let r = rig.t(&id).restored.clone().unwrap();
    assert_eq!((r.cause, r.at), (RestoreCause::Ptyd, at(2026, 9, 18, 11, 0)));
}

#[test]
fn a_claude_hibernated_before_the_reboot_is_not_a_death() {
    let mut rig = Rig::new();
    rig.s.opts.boot_time = Some(at(2026, 9, 18, 8, 0));
    let id = restore_one(&mut rig, json!({"hibernated": true}));
    assert!(rig.t(&id).hibernated && rig.t(&id).restored.is_none());
}

#[test]
fn a_claude_hibernated_by_the_daemon_while_away_is_not_a_death() {
    let mut rig = Rig::new();
    rig.terms.hibernated_while_away("tabold_3");
    let id = restore_one(&mut rig, json!({}));
    assert!(rig.t(&id).hibernated && rig.t(&id).restored.is_none());
}

#[test]
fn a_parked_restored_claude_keeps_its_record_across_another_restart() {
    let mut rig = Rig::new();
    rig.s.opts.boot_time = Some(at(2026, 9, 18, 8, 0));
    let id = restore_one(&mut rig, json!({}));
    let saved = rig.written();
    let mut entry = saved["layout"]["panes"][0].clone();
    assert_eq!(entry["restored"]["cause"], json!("reboot"));
    assert!(entry.get("tabId").is_none());
    let entry_map = entry.as_object_mut().unwrap();
    entry_map.remove("folderRoot");
    entry_map.remove("cwd");
    entry_map.insert("tabId".into(), Value::Null);
    let mut again = Rig::new();
    let back = restore_one(&mut again, entry);
    assert_eq!(again.t(&back).restored, rig.t(&id).restored);
}

#[test]
fn the_record_stays_after_waking_and_goes_with_the_next_prompt() {
    let mut rig = Rig::new();
    let id = restore_one(&mut rig, json!({}));
    rig.s.wake(&id);
    assert!(rig.t(&id).restored.is_some());
    rig.hook(&id, "UserPromptSubmit", json!({}));
    assert!(rig.t(&id).restored.is_none());
}

#[test]
fn the_session_json_carries_the_record() {
    let mut rig = Rig::new();
    rig.s.opts.boot_time = Some(at(2026, 9, 18, 8, 0));
    let id = restore_one(&mut rig, json!({}));
    let tab = rig.t(&id).clone();
    let out = rig.s.session_json(&tab).to_json("x", false);
    assert_eq!(out["restored"]["cause"], json!("reboot"));
    assert_eq!(out["restored"]["at"], json!("2026-09-18T08:00:00.000"));
    assert!(out["hibernated"].as_bool().unwrap());
}

#[test]
fn waking_from_a_plugin_relaunches_an_exited_claude_in_place() {
    let mut rig = Rig::new();
    rig.s1();
    rig.add_tab("c", "/repo", TabKind::Claude, "/repo", None);
    rig.tm("c").session_id = Some("sess-9".into());
    rig.terms.edit("c", |l| l.exited = true);
    rig.s.sync_term("c");
    assert!(rig.s.plugin_wake("c".into()).unwrap());
    let commands = rig.terms.log("c").commands;
    assert!(commands.len() == 1 && commands[0].contains("sess-9"));
    assert_eq!(rig.t("c").status(), ClaudeStatus::Starting);
}

#[test]
fn waking_a_running_claude_does_nothing() {
    let mut rig = Rig::new();
    rig.s1();
    rig.add_tab("c", "/repo", TabKind::Claude, "/repo", None);
    rig.tm("c").session_id = Some("sess-9".into());
    assert!(!rig.s.plugin_wake("c".into()).unwrap());
    assert!(rig.terms.log("c").commands.is_empty());
}

#[tokio::test]
async fn quitting_without_keeping_sessions_saves_no_tab_ids() {
    let mut rig = Rig::new();
    restore_one(&mut rig, json!({"tabId": null}));
    rig.advance(TimeDelta::milliseconds(400));
    rig.s.shutdown().await;
    let text = std::fs::read_to_string(rig.s.opts.config_path()).unwrap();
    let saved: Value = serde_json::from_str(&text).unwrap();
    assert!(saved["layout"]["panes"][0].get("tabId").is_none());
}

#[tokio::test]
async fn quitting_while_keeping_sessions_saves_the_tab_ids() {
    let mut rig = Rig::new();
    let id = restore_one(&mut rig, json!({"tabId": null}));
    rig.s.keep_sessions_on_quit();
    rig.s.shutdown().await;
    let text = std::fs::read_to_string(rig.s.opts.config_path()).unwrap();
    let saved: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(saved["layout"]["panes"][0]["tabId"], json!(id));
}

#[test]
fn without_a_daemon_that_keeps_sessions_a_gone_claude_is_launched_again() {
    let mut rig = Rig::new();
    rig.terms.without_daemon.store(true, std::sync::atomic::Ordering::Relaxed);
    let id = restore_one(&mut rig, json!({}));
    assert!(rig.t(&id).restored.is_none() && !rig.t(&id).hibernated);
    assert!(rig.terms.log(&id).commands[0].contains("--resume"));
}

#[tokio::test]
async fn a_restart_that_stops_the_daemon_saves_no_tab_ids() {
    let mut rig = Rig::new();
    restore_one(&mut rig, json!({"tabId": null}));
    rig.s.keep_sessions_on_quit();
    rig.s.end_sessions_on_quit();
    rig.s.shutdown().await;
    let text = std::fs::read_to_string(rig.s.opts.config_path()).unwrap();
    let saved: Value = serde_json::from_str(&text).unwrap();
    assert!(saved["layout"]["panes"][0].get("tabId").is_none());
}
