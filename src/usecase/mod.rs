pub mod accuracy;
pub mod generate_sentence;
pub mod history_stats;
pub mod wpm;

fn count_as_f64(count: usize) -> f64 {
    let [low_0, low_1, low_2, low_3, high @ ..] = (count as u64).to_le_bytes();
    let high = u32::from_le_bytes(high);
    let low = u32::from_le_bytes([low_0, low_1, low_2, low_3]);

    // Combine two exact 32-bit conversions with a single rounding step.
    f64::from(high) * (f64::from(u32::MAX) + 1.0) + f64::from(low)
}
