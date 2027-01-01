fn main() {
    // Stage 1: Basics, Control Flow and Fixed Arrays
    // Shipping Cost Calculator
    println!(
        "The shipment cost is: {:.2}",
        shipping_cost_calculate(5.45, 5.78)
    );
}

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
