//! 更新器的后台维护调度；应用版本自动检查已关闭，仍维护扩展、统计和公告。

use std::time::Duration;

#[cfg(test)]
use chrono::{DateTime, TimeDelta, Utc};

pub(crate) const INITIAL_DELAY: Duration = Duration::from_secs(8);
pub(crate) const TICK: Duration = Duration::from_secs(60 * 60);
pub(crate) const IDLE_POLL: Duration = Duration::from_secs(60);
pub(crate) const INSTALL_IDLE: Duration = Duration::from_secs(10 * 60);
#[cfg(test)]
const CHECK_INTERVAL: TimeDelta = TimeDelta::hours(6);

/// 自动检查策略保留为单元测试基线，正式调度器不再调用。
#[cfg(test)]
pub(crate) fn check_due(last_success: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    last_success.is_none_or(|at| {
        let elapsed = now.signed_duration_since(at);
        elapsed >= CHECK_INTERVAL || elapsed < TimeDelta::zero()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_are_due_six_wall_clock_hours_after_the_last_success() {
        let at = DateTime::parse_from_rfc3339("2026-10-14T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert!(check_due(None, at));
        assert!(!check_due(Some(at), at + TimeDelta::hours(5)));
        assert!(check_due(Some(at), at + TimeDelta::hours(6)));
        assert!(check_due(Some(at), at - TimeDelta::hours(1)));
    }
}
