#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

// associated functions are basically functions that dont start with self param and usually return the new instance of the struct

impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

// we can also give method the same name as one of the struct fields

// impl Rectangle {
//     fn width(&self) -> u32 {
//         self.width * self.height
//     }
// }

fn main() {
    // methods are basically functions defined within a struct and their first param is always self, referring to the instance of the struct the mehtod is being called upon.

    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!(
        "The area of the rectanlge is: {} square meter",
        rect1.area()
    );

    // println!(
    //     "The area of the rectanlge is: {} square meter",
    //     rect1.width()
    // );

    // methods with more parameters

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
}
