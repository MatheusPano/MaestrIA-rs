use chrono::{Local, TimeZone};
use mx_core::text::Time;

pub fn boot_time() -> Option<Time> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    parse_btime(&std::fs::read_to_string("/proc/stat").ok()?)
}

pub fn parse_btime(stat: &str) -> Option<Time> {
    let secs = stat.lines().find_map(|l| l.strip_prefix("btime "))?.trim().parse::<i64>().ok()?;
    Local.timestamp_opt(secs, 0).single()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn btime_is_read_from_proc_stat() {
        let stat = "cpu  1 2 3\nintr 5\nbtime 1764949154\nprocesses 9\n";
        assert_eq!(parse_btime(stat).map(|t| t.timestamp()), Some(1_764_949_154));
    }

    #[test]
    fn stat_without_btime_has_no_boot_time() {
        assert_eq!(parse_btime("cpu 1 2 3\n"), None);
    }
}
