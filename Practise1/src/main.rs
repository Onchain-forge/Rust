use std::io;

fn main() {
    // temprature_convertor();

    // even_number();

    //count_steps();

    //min_max_temp();

    grid();
}

#[allow(dead_code)]
fn temprature_convertor() {
    // Converting temp from C to F or vice versa

    println!("Enter the Temperature");
    let mut temperature: String = String::new();

    io::stdin()
        .read_line(&mut temperature)
        .expect("Failed to read the line.");
    println!("Enter the direction you want to convert the temperature in (C/F)");

    let mut choice: String = String::new();

    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read the line.");

    let temperature: f64 = temperature
        .trim()
        .parse()
        .expect("Please enter a valid number");

    let choice = choice
        .trim()
        .parse::<char>()
        .expect("Please enter a valid character")
        .to_ascii_uppercase();

    let temp: f64 = if choice == 'F' {
        c_to_f(temperature)
    } else if choice == 'C' {
        f_to_c(temperature)
    } else {
        println!("Invalid input!");
        return;
    };

    println!("The temperature is: {temp:.2}{choice}");

    fn c_to_f(temp: f64) -> f64 {
        (temp * (9.0 / 5.0)) + 32.0
    }

    fn f_to_c(temp: f64) -> f64 {
        (temp - 32.0) * (5.0 / 9.0)
    }
}

#[allow(dead_code)]
fn even_number() {
    let mut number = String::new();

    println!("Enter the number");

    io::stdin()
        .read_line(&mut number)
        .expect("Failed to read the line");

    let number: i32 = number.trim().parse().expect("Failed  to read.");

    let (x, y, z): (i32, i32, bool) = (number, 2 * number, number % 2 == 0);

    println!("{x}");
    println!("{y}");
    println!("{z}");
}

#[allow(dead_code)]
fn count_steps() {
    let mut number = String::new();
    let mut count = 0;

    println!("Enter number");

    io::stdin()
        .read_line(&mut number)
        .expect("Failed to read the line");

    let mut number: u32 = number.trim().parse().expect("Invalid number");

    // print!("{number} -> ");

    loop {
        if number == 0 {
            break;
        }

        if number == 1 {
            print!("{number}");
            break;
        } else if number % 2 == 0 {
            print!("{number} -> ");
            number = number / 2;
        } else {
            print!("{number} -> ");
            number = 3 * number + 1;
        }

        count += 1;
    }

    println!();
    println!("The total number of steps are: {count}");
}

#[allow(dead_code)]
fn min_max_temp() {
    let temps: [i32; 7] = [30, 35, 29, 38, 31, 45, 40];
    let mut min = temps[0];
    let mut max = temps[0];
    let mut sum = 0;

    for temp in temps {
        if temp < min {
            min = temp;
        }

        if temp > max {
            max = temp;
        }

        sum += temp;
    }

    let avg_temp = sum as f64 / temps.len() as f64;

    println!("min temp is: {min}");
    println!("max temp is: {max}");
    println!("avg_temp is: {avg_temp:.2}");
}

#[allow(dead_code)]
fn grid() {
    let mut row = 1;
    let found = 'search: loop {
        if row <= 5 {
            for col in 1..=5 {
                if row * col == 12 && row != col {
                    break 'search (row, col);
                }
            }
            row += 1;
        } else {
            break 'search (0, 0);
        }
    };

    println!("coordinates are: {:?}", found);
}
