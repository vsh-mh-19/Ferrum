fn perform_operations(a: f64, b: f64, c: f64, d: f64) {
    // 1. Sum
    let sum = a + b + c + d;

    // 2. Product
    let product = a * b * c * d;

    // 3. Average
    let average = sum / 4.0;

    // 4. Maximum value
    let max = a.max(b).max(c).max(d);

    // 5. Range (difference between max and min)
    let min = a.min(b).min(c).min(d);
    let range = max - min;

    println!("Inputs: {}, {}, {}, {}", a, b, c, d);
    println!("1. Sum:     {}", sum);
    println!("2. Product: {}", product);
    println!("3. Average: {}", average);
    println!("4. Maximum: {}", max);
    println!("5. Range:   {}", range);
}

fn main() {
    perform_operations(10.0, 5.0, 20.0, 2.0);
}
