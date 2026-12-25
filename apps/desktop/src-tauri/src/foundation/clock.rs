use std::time::{SystemTime, UNIX_EPOCH};

pub trait Clock: Send + Sync {
    fn now_millis(&self) -> u64;
}

#[derive(Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_millis(&self) -> u64 {
        epoch_millis(SystemTime::now())
    }
}

/// Convert one wall-clock reading to Unix milliseconds. A clock before the
/// Unix epoch fails closed to `u64::MAX` instead of folding into timestamp
/// zero, which callers accept as a real stored time.
fn epoch_millis(time: SystemTime) -> u64 {
    let Ok(since_epoch) = time.duration_since(UNIX_EPOCH) else {
        return u64::MAX;
    };
    u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn epoch_and_ordinary_wall_clock_milliseconds_are_preserved() {
        assert_eq!(epoch_millis(UNIX_EPOCH), 0);
        assert_eq!(
            epoch_millis(UNIX_EPOCH + Duration::from_millis(1_700_000_000_123)),
            1_700_000_000_123
        );
        assert_eq!(
            epoch_millis(UNIX_EPOCH + Duration::from_millis(1_234)),
            1_234
        );
    }

    #[test]
    fn pre_epoch_wall_clock_fails_closed_instead_of_timestamp_zero() {
        let before = UNIX_EPOCH
            .checked_sub(Duration::from_millis(1))
            .expect("representable pre-epoch instant");
        assert_eq!(epoch_millis(before), u64::MAX);
    }
}
