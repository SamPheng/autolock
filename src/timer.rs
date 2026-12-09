//! 倒计时状态机。
//!
//! 计时基于 [`Instant`] deadline，UI 线程只在处理定时器消息时更新状态，
//! 不再需要共享锁或后台检查线程。

use std::time::{Duration, Instant};

pub const DEFAULT_MINUTES: u64 = 25;
pub const MAX_MINUTES: u64 = 999;

/// 倒计时定时器。
#[derive(Debug)]
pub struct Timer {
    duration: Duration,
    deadline: Option<Instant>,
    /// 用户是否手动停止。到期结束不会设置此标记。
    manual_stopped: bool,
}

impl Timer {
    /// 创建一个处于手动停止状态的定时器。
    pub fn new(minutes: u64) -> Self {
        Self {
            duration: Duration::from_secs(normalize_minutes(minutes) * 60),
            deadline: None,
            manual_stopped: true,
        }
    }

    /// 按指定分钟数重新开始完整倒计时。
    pub fn start(&mut self, minutes: u64) {
        self.start_at(minutes, Instant::now());
    }

    fn start_at(&mut self, minutes: u64, now: Instant) {
        self.duration = Duration::from_secs(normalize_minutes(minutes) * 60);
        self.deadline = Some(now + self.duration);
        self.manual_stopped = false;
    }

    /// 用户手动停止当前倒计时。
    pub fn stop(&mut self) {
        self.deadline = None;
        self.manual_stopped = true;
    }

    pub fn is_running(&self) -> bool {
        self.deadline.is_some()
    }

    #[cfg(test)]
    pub fn duration_minutes(&self) -> u64 {
        self.duration.as_secs() / 60
    }

    /// 检查是否到期；返回 `true` 表示本次调用触发了到期。
    pub fn poll_expired(&mut self) -> bool {
        self.poll_expired_at(Instant::now())
    }

    fn poll_expired_at(&mut self, now: Instant) -> bool {
        let Some(deadline) = self.deadline else {
            return false;
        };

        if now < deadline {
            return false;
        }

        self.deadline = None;
        true
    }

    /// 当前剩余时间；停止或到期后为零。
    pub fn remaining_at(&self, now: Instant) -> Duration {
        self.deadline.map_or(Duration::ZERO, |deadline| {
            deadline.saturating_duration_since(now)
        })
    }

    /// 当前进度，范围 `0.0..=1.0`；停止或到期后无意义。
    pub fn progress_at(&self, now: Instant) -> f64 {
        if self.deadline.is_none() || self.duration.is_zero() {
            return 0.0;
        }

        let elapsed = self.duration.saturating_sub(self.remaining_at(now));
        (elapsed.as_secs_f64() / self.duration.as_secs_f64()).clamp(0.0, 1.0)
    }

    /// 解锁后，仅在用户没有手动停止时重新开始完整一轮。
    ///
    /// 返回是否重新启动了倒计时。
    pub fn on_unlock(&mut self) -> bool {
        self.on_unlock_at(Instant::now())
    }

    fn on_unlock_at(&mut self, now: Instant) -> bool {
        if self.manual_stopped {
            return false;
        }

        self.deadline = Some(now + self.duration);
        true
    }
}

pub fn normalize_minutes(minutes: u64) -> u64 {
    minutes.clamp(1, MAX_MINUTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_full_duration() {
        let now = Instant::now();
        let mut timer = Timer::new(25);
        timer.start_at(25, now);

        assert!(timer.is_running());
        assert!(!timer.manual_stopped);
        assert_eq!(timer.duration_minutes(), 25);
        assert_eq!(timer.remaining_at(now), Duration::from_secs(25 * 60));
        assert_eq!(timer.progress_at(now), 0.0);
    }

    #[test]
    fn deadline_drives_remaining_and_progress() {
        let now = Instant::now();
        let mut timer = Timer::new(25);
        timer.start_at(25, now);

        let later = now + Duration::from_secs(60);
        assert_eq!(timer.remaining_at(later), Duration::from_secs(24 * 60));
        assert!((timer.progress_at(later) - 60.0 / 1500.0).abs() < f64::EPSILON);
    }

    #[test]
    fn start_always_restarts_full_duration() {
        let now = Instant::now();
        let mut timer = Timer::new(25);
        timer.start_at(25, now);
        let later = now + Duration::from_secs(100);

        timer.start_at(25, later);

        assert_eq!(timer.remaining_at(later), Duration::from_secs(25 * 60));
    }

    #[test]
    fn stop_is_manual_and_clears_deadline() {
        let now = Instant::now();
        let mut timer = Timer::new(25);
        timer.start_at(25, now);
        timer.stop();

        assert!(!timer.is_running());
        assert!(timer.manual_stopped);
        assert_eq!(timer.remaining_at(now), Duration::ZERO);
        assert!(!timer.poll_expired_at(now + Duration::from_secs(2000)));
    }

    #[test]
    fn expiry_ends_round_but_is_not_manual_stop() {
        let now = Instant::now();
        let mut timer = Timer::new(1);
        timer.start_at(1, now);
        let deadline = now + Duration::from_secs(60);

        assert!(timer.poll_expired_at(deadline));
        assert!(!timer.is_running());
        assert!(!timer.manual_stopped);
        assert!(!timer.poll_expired_at(deadline));
    }

    #[test]
    fn unlock_after_manual_stop_keeps_stopped() {
        let now = Instant::now();
        let mut timer = Timer::new(25);
        timer.start_at(25, now);
        timer.stop();

        assert!(!timer.on_unlock_at(now + Duration::from_secs(10)));
        assert!(!timer.is_running());
    }

    #[test]
    fn unlock_while_running_restarts_full_duration() {
        let now = Instant::now();
        let mut timer = Timer::new(25);
        timer.start_at(25, now);
        let unlock_time = now + Duration::from_secs(600);

        assert!(timer.on_unlock_at(unlock_time));
        assert!(timer.is_running());
        assert_eq!(
            timer.remaining_at(unlock_time),
            Duration::from_secs(25 * 60)
        );
    }

    #[test]
    fn unlock_after_expiry_starts_next_round() {
        let now = Instant::now();
        let mut timer = Timer::new(1);
        timer.start_at(1, now);
        let unlock_time = now + Duration::from_secs(120);
        assert!(timer.poll_expired_at(now + Duration::from_secs(60)));

        assert!(timer.on_unlock_at(unlock_time));
        assert!(timer.is_running());
        assert_eq!(timer.duration_minutes(), 1);
    }

    #[test]
    fn minute_limits_are_clamped() {
        assert_eq!(normalize_minutes(0), 1);
        assert_eq!(normalize_minutes(1), 1);
        assert_eq!(normalize_minutes(999), 999);
        assert_eq!(normalize_minutes(1000), 999);
    }
}
