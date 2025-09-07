pub mod autocorrelation;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_autocorrelation_1() {
        let data = vec![1., 2., 3., 4., 5.];
        let lag = 1;
        let result = autocorrelation::autocorrelation(&data, lag);
        assert_eq!(result, 0.4);
    }

    #[test]
    fn test_autocorrelation_2() {
        let data = vec![1., 2., 3., 4., 5.];
        let lag = 2;
        let result = autocorrelation::autocorrelation(&data, lag);
        assert_eq!(result, -0.1);
    }

    #[test]
    fn test_autocorrelation_4() {
        let data = vec![1., 2., 3., 4., 5.];
        let lag = 4;
        let result = autocorrelation::autocorrelation(&data, lag);
        assert_eq!(result, -0.4);
    }
}
