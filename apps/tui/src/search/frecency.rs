use crate::history::Usage;

const HALF_LIFE_SECONDS: f64 = 7.0 * 24.0 * 60.0 * 60.0;

pub fn frecency(usage: &Usage, now: u64) -> f64 {
    let age_seconds = now.saturating_sub(usage.last_picked) as f64;
    f64::from(usage.count) * 0.5_f64.powf(age_seconds / HALF_LIFE_SECONDS)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 24 * 60 * 60;

    #[test]
    fn recency_wins_when_counts_are_equal() {
        let now = 100 * DAY;
        let recent = Usage {
            count: 3,
            last_picked: now - DAY,
        };
        let older = Usage {
            count: 3,
            last_picked: now - 10 * DAY,
        };
        assert!(frecency(&recent, now) > frecency(&older, now));
    }

    #[test]
    fn repeated_recent_picks_overtake_an_older_favourite() {
        let now = 100 * DAY;
        let favourite = Usage {
            count: 20,
            last_picked: now - 30 * DAY,
        };
        assert!(
            frecency(
                &Usage {
                    count: 1,
                    last_picked: now
                },
                now
            ) < frecency(&favourite, now)
        );
        assert!(
            frecency(
                &Usage {
                    count: 3,
                    last_picked: now
                },
                now
            ) > frecency(&favourite, now)
        );
    }
}
