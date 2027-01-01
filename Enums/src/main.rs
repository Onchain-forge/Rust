// Defining an Enum
#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

// We can have enums and put data directly into each rnum variant
enum IpAddrData {
    V4(String),
    V6(String),
}

// we can attach different types of data to each variant
// E.x.

#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

// Rather than using the data structures to store Ip address, the standard library already has a defination we can use.

// We can also implement/define methods in enum.

enum Message {
    Quit, //no data associated
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        // method body to be defined here
    }
}

// The Option Enum
// Rust doesnt have nulls but it does have an enum that encodes the concept of a value beign present or absent. This enum is Option<T>

// enum Option<T> {
//     None,
//     Some(T),
// }
// No need to define Option it is already included in Prelude this is just how option looks internally

fn main() {
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;

    let home = IpAddr::V4(127, 0, 0, 1);
    let fallback = IpAddr::V6(String::from("::1"));

    let m = Message::Write(String::from("Hello"));
    m.call();

    let some_number = Some(5);
    let some_char = Some('a');

    let absent_number: Option<i32> = None;

    // The Option<T> and T are different types. the compiler wont allow us to use Option<T> value as if there were definitely a valid value.

    // E.x.
    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    // let sum = x + y;

    // The compiler will throw an erro because we are trying to add Option<i8> + i8 which are two different types. So first withoit accessing the value inside you cannot add these two.

    route(six);
    routing(home);
}

fn route(iptype: IpAddrKind) {
    println!("The ip version is {iptype:?}");
}

fn routing(iptype: IpAddr) {
    println!("The Ip address is {iptype:?}");
}
