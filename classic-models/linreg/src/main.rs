fn main() {
    let epochs: u32 = 10; 
    let x: [f64; 4] = [5.9, 13.4, 29.3, 34.2];
    let y: [f64; 4] = [3.2, 5.8, 12.4, 14.6];
    let b: f64 = 1.0;
    let w: f64 = 1.0;
    for epoch in 1..=epochs {
        let mut error: f64 = 0.0;
        let mut slope: f64 = 0.0;
        let mut loss: f64 = 0.0;
        for i in 0..x.len() {
            error = x[i] * w + b - y[i];
            loss = square(error);
            slope = 2 * error * x[i]; 
            println!("Error is: {error}, epoch: {epoch}, iteration: {i}");
        }
        let mse: f64 = error / x.len() as f64;
        println!("mean error: {mean_error}");
    }
}

fn square(input: f64) -> f64 {
    return input * input
}
