use super::count_as_f64;

pub fn calc_accuracy(typed_count: usize, correct_count: usize) -> f64 {
    if typed_count == 0 {
        return 0.0;
    }

    count_as_f64(correct_count) / count_as_f64(typed_count) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_accuracy_normal() {
        let result = calc_accuracy(100, 92);
        assert_eq!(result, 92.0);
    }

    #[test]
    fn test_calc_accuracy_with_misses() {
        let result = calc_accuracy(50, 45);
        assert_eq!(result, 90.0);
    }

    #[test]
    fn test_calc_accuracy_zero_typed_count() {
        let result = calc_accuracy(0, 0);
        assert_eq!(result, 0.0);
    }
}
