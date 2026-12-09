fn main() {
    let parameters: [f64; 2] = fit();
    println!("{}, {}", parameters[0], parameters[1]);
}

fn fit() -> [f64; 2] {
    let epochs: u32 = 100; 
    let learning_rate: f64 = 0.00005;
    let x: [f64; 4] = [5.9, 13.4, 29.3, 34.2];
    let y: [f64; 4] = [3.2, 5.8, 12.4, 14.6];
    let mut w: f64 = 0.0;
    let mut b: f64 = 0.0;
    for epoch in 1..=epochs {
        let mut w_slope: f64 = 0.0;
        let mut b_slope: f64 = 0.0;
        for i in 0..x.len() {
            let error: f64 = x[i] * w + b - y[i];
            w_slope += 2.0 * error * x[i]; 
            b_slope += 2.0 * error;
        }
        w -= learning_rate * w_slope;
        b -= learning_rate * b_slope;
        let mse: f64 = calculate_error(x, y, w, b);
        println!("MSE: {mse}");
    }
    let parameters: [f64; 2] = [w, b];
    return parameters;
}

fn calculate_error(x: [f64; 4], y: [f64; 4], w: f64, b: f64) -> f64 {
    let mut square_error_sum: f64 = 0.0;
    for i in 0..x.len() {
        let error: f64 = x[i] * w + b - y[i];
        square_error_sum += square(error);
    }
    let mse: f64 = square_error_sum / x.len() as f64;
    return mse;
}

fn square(input: f64) -> f64 {
    return input * input
}
