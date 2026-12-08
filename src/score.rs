pub fn percentage(successes: u32, total: u32) -> f64 {
    if total == 0 {
        return 0.0;
    }
    f64::from(successes) / f64::from(total) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_zero_without_questions() {
        assert_eq!(percentage(0, 0), 0.0);
    }

    #[test]
    fn is_the_share_of_successes() {
        assert_eq!(percentage(0, 4), 0.0);
        assert_eq!(percentage(3, 4), 75.0);
        assert_eq!(percentage(4, 4), 100.0);
    }
}
