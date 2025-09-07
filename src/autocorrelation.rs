//mean
fn mean(data: &[f64]) -> f64 {
    let n = data.len();
    let sum: f64 = data.iter().sum();

    sum / (n as f64)
}

pub fn autocorrelation(data: &[f64], lag: usize) -> f64 {
    // Note:
    // lag = 1 -> 1,2,3,...,n; lag = 2 -> 1,3,5,..n;
    // lag < n

    let n = data.len();

    if lag >= n {
        panic!("lag must be less than lenght of time series!");
    }

    let mean_val = mean(data);

    // numerator += (data[el] - mean_val) * (data[el + lag] - mean_val);
    let numerator: f64 = data
        .iter()
        .take(n - lag)
        .zip(data.iter().skip(lag))
        .map(|(&x, &y)| ((x - mean_val) * (y - mean_val)))
        .sum();

    let denominator: f64 = data.iter().map(|&x| (x - mean_val).powi(2)).sum();

    numerator / denominator
}
