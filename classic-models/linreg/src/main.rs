fn main() {
    let epochs: u32 = 10; 
    let learning_rate: f64 = 0.00005;
    let x: [f64; 4] = [5.9, 13.4, 29.3, 34.2];
    let y: [f64; 4] = [3.2, 5.8, 12.4, 14.6];
    let mut w: f64 = 0.0;
    let mut b: f64 = 0.0;
    for epoch in 1..=epochs {
        let mut error_sum: f64 = 0.0;
        let mut w_slope: f64 = 0.0;
        let mut b_slope: f64 = 0.0;
        for i in 0..x.len() {
            let error: f64 = x[i] * w + b - y[i];
            w_slope += 2.0 * error * x[i]; 
            b_slope += 2.0 * error;
            error_sum += error;
            println!("Error is: {error}, epoch: {epoch}, iteration: {i}");
        }
        let mse: f64 = square(error_sum) / x.len() as f64;
        println!("mse: {mse}");
        w -= learning_rate * w_slope;
        b -= learning_rate * b_slope;
    }
}

fn square(input: f64) -> f64 {
    return input * input
}
