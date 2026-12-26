#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    // understanding_struct();

    // area_rectangle_without_struct();

    // area_rectangle_wtih_tuple();

    // area_rectangle_with_struct();

    // Adding functionality with derived traits
    // That is if you want to display the fields of struct for the help in debugging
    let scale = 2;
    let rect3 = Rectangle {
        width: dbg!(scale * 100), //dbg! returns the ownership of the expression value and so the width field will get the same value as if we didnt have dbg!
        height: 100,
    };

    // println!("rect3 is {rect3:#?}");
    //using the dbg! macro
    dbg!(&rect3);
}

#[allow(dead_code)]
fn understanding_struct() {
    // defining a Struct
    struct User {
        active: bool,
        username: String,
        email: String,
        sign_in_count: u64,
    }

    // instantiating a struct
    let user1 = User {
        active: true,
        username: String::from("super@man"),
        email: String::from("abc@gmail.com"),
        sign_in_count: 40,
    };

    // assigning / changing value of a mutable User instance
    let mut user2 = User {
        active: true,
        username: String::from("super@man"),
        email: String::from("abc@gmail.com"),
        sign_in_count: 40,
    };

    user2.email = String::from("xyz@gmail.com");

    /*  we can construct a new instance of the struct
    as the last expression in the function body to implicitly return that new instance. */

    fn build_user(email: String, username: String) -> User {
        User {
            active: true,
            username: username,
            email: email,
            sign_in_count: 1,
        }
    }

    // now since the function paramenter name and the struct field name is same its better tedious to write these names again and again so for that we have a short hand method

    // The shorthand method is basically where you just write the field name and thats it , it will save the partam value associated with the filed name

    //we can use the field init shorthand syntax to rewrite build_user

    // E.x.
    fn build_user_new(email: String, username: String) -> User {
        User {
            active: true,
            username,
            email,
            sign_in_count: 1,
        }
    }

    // Creating instance using Struct update syntax

    // basically if you create a new instance using the help of another instance, that is you use most of the values of the othe rinstance but  make chnages to some value like mail.

    // let user3 = User {
    //     active: user1.active,
    //     username: user1.username,
    //     email: String::from("pqr@gmail.com"),
    //     sign_in_count: user1.sign_in_count,
    // };

    // we can achieve this same effect with less code by using the syntax ..

    //The syntax .. specifies that the remaining fields not explicitly set should have the same value as the fields in the given instance.

    let user4 = User {
        email: String::from("abdul@gmail.com"),
        ..user1
    };

    // what this does is that whichever field is not explicitly set its value is taken from user1 instance of the struct User.

    /* Tupple Structs */
    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    // To destruct a tupple struct , you have to use the name of the type of the struct as well

    let Point(x, y, z) = origin;
    println!("The value of coordinates are : {x} , {y}, {z}");

    // Ownership of struct data
    // We deliberately used String for email and username because we wanted the data to be valid for the time that struct was valid.

    // Its possible for structs to store references of a data owned by something else but that requires the use of Lifetimes we will learn about later on

    // if we try to store references it will throw lifetime error, requires lifetime parameters

    /*
    struct Info {
        active: bool,
        username: &str,
        email: &str,
        sign_in_count: u64,
    }

    let user5 = User {
        active: true,
        email: "abcdfn@gmail.com",
        username: "mnrfnelkfnfd",
        sign_in_count: 67,
    };
    */
}

#[allow(dead_code)]
fn area_rectangle_without_struct() {
    let width1 = 30;
    let height1 = 50;

    println!(
        "The area of the rectanggle is {} sqaure meter",
        area(width1, height1)
    );
}

#[allow(dead_code)]
fn area_rectangle_wtih_tuple() {
    let rect1 = (30, 50);

    println!("The area of the rectangle is {} sqaure meter", area2(rect1));
}

#[allow(dead_code)]
fn area_rectangle_with_struct() {
    let rect2 = Rectangle {
        width: 30,
        height: 60,
    };

    println!(
        "The area of the rectangle is {} sqaure meter",
        area3(&rect2)
    );
}

#[allow(dead_code)]
fn area3(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}

#[allow(dead_code)]
fn area(width: u32, height: u32) -> u32 {
    width * height
}

#[allow(dead_code)]
fn area2(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}
