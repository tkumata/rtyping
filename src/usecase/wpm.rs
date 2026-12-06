use super::count_as_f64;

const WPM_FACTOR: u8 = 60 / 5;

pub fn calc_wpm(correct_count: usize, seconds: i32) -> f64 {
    count_as_f64(correct_count) * f64::from(WPM_FACTOR) / f64::from(seconds)
}

pub fn rounded_wpm_sample(correct_count: usize, seconds: i32) -> u64 {
    if seconds <= 0 {
        return 0;
    }

    let seconds = u128::from(seconds.unsigned_abs());
    let numerator = (correct_count as u128) * u128::from(WPM_FACTOR);
    let rounded = (numerator + seconds / 2) / seconds;
    u64::from(u32::try_from(rounded).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_wpm_normal() {
        // ID: WPM-001
        // 50文字, 60秒, 0ミス -> 10 WPM
        let result = calc_wpm(50, 60);
        assert_eq!(result, 10.0);
    }

    #[test]
    fn test_calc_wpm_with_misses() {
        // ID: WPM-002
        // 50文字, 60秒, 5ミス -> 9 WPM
        let result = calc_wpm(45, 60);
        assert_eq!(result, 9.0);
    }

    #[test]
    fn test_calc_wpm_short_time() {
        // ID: WPM-003
        // 10文字, 10秒, 0ミス -> 12 WPM
        // (10 - 0) / (5 * 10 / 60) = 10 / (50/60) = 10 / 0.8333... = 12.0
        let result = calc_wpm(10, 10);
        assert_eq!(result, 12.0);
    }

    #[test]
    fn test_calc_wpm_zero_seconds() {
        // ID: WPM-004
        // 時間0の場合は無限大になる（Rustのf64仕様）
        let result = calc_wpm(10, 0);
        assert!(result.is_infinite());
    }

    #[test]
    fn wpm_sample_rounds_half_up_and_caps_large_values() {
        assert_eq!(rounded_wpm_sample(1, 8), 2);
        assert_eq!(rounded_wpm_sample(1, 9), 1);
        assert_eq!(rounded_wpm_sample(usize::MAX, 1), u64::from(u32::MAX));
        assert_eq!(rounded_wpm_sample(1, 0), 0);
    }
}
