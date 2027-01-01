#[derive(Debug)]
struct BatchMetrics {
    sum: f64,
    max_weight: f64,
    avg_weight: f64,
    count_of_exceeding_weights: u32,
}

fn main() {
    let code = String::from("PKG-PUNJ-401107-STD");
    println!("The region is: {}", region_extractor(&code));
}

// Stage 1: Basics, Control Flow and Fixed Arrays
// Step 1: Shipping Cost Calculator
#[allow(dead_code)]
fn shipping_cost_calculate(weight: f64, distance: f64) -> f64 {
    /* //Method-I using if-else control statement
    let mut ship_cost = 50.0;

    ship_cost += (12.5 * weight) + (0.5 * distance);

    if ship_cost > 5000.0 {
        return 5000.0;
    } else if ship_cost < 100.0 {
        return 100.0;
    }

    ship_cost

    */

    //Method-II using the .clamp method which restircts a value between (min,max) inclusive. if value less than min returs min and if greater than max return max otherwise returns the value as it is

    let ship_cost = 50.0 + (weight * 12.5) + (distance * 0.5);
    ship_cost.clamp(100.0, 5000.0)
}

// Step 2: Daily Batch Audit
fn batch_audit(batch: [f64; 7]) -> Option<BatchMetrics> {
    let mut sum = 0.0;
    let mut max_weight = 0.0;
    let mut count_of_exceeding_weights = 0;

    for weight in batch {
        if weight <= 0.0 {
            return None;
        } else if weight > 20.0 {
            count_of_exceeding_weights += 1;
        }

        if weight > max_weight {
            max_weight = weight;
        }

        sum += weight;
    }

    let avg_weight = sum / batch.len() as f64;

    let metrics = BatchMetrics {
        sum,
        max_weight,
        avg_weight,
        count_of_exceeding_weights,
    };

    Some(metrics)
}

// Stage 2: Ownership, Borrowing & slices
// Step 3: Tracking Code Normalizer
fn code_normalizer(code: &mut String) {
    *code = code.trim().to_string();

    // remember this useful method .starts_with for Strings

    if !code.starts_with("PKG-") {
        let mut package = String::from("PKG-");
        package.push_str(code);
        *code = package;
    }
}

// Step 4: Tracking Code Region Extractor
fn region_extractor(code: &str) -> &str {
    let mut i = 0;
    let new_code = &code[4..];

    // remember this whenever you want to iterate over bytes,  use the method .as_bytes()
    for &charac in new_code.as_bytes() {
        if charac == b'-' {
            break;
        }
        i += 1;
    }

    &new_code[0..i]
}
