fn main() {
    // variables and data interacting with moves
    let x = 5;
    let y = x;
    //this works because integrs are simple and their values and fixed size is pushed onto the stack

    //now theres the String datat type version
    let s1 = String::from("Hello");
    let s2 = s1;
    // println!("{s1}, world!");
    println!("{s2}, world");

    //this works because the s2 pointer now points to hello (similar to shallow copying but the s1 is invalidated by rust itself so abit different and efficient)

    // rust uses move her ethat is s1 is moved into s2 , hence saving us from double free error when both variable go out of scope.
    // Rust will invalidate the s1 variable thus only s2 will free the memory

    // similarly fir scope and assignment
    let mut s = String::from("Hello");
    s = String::from("Ahoy");

    println!("{s}, world!");

    // here the s was poiting at hello but after reassignment now it points at ahoy so we have unused memory of hello , for that rust automatically calls for drop functon which frees the memory

    //variables and data interacting with clone
    //similar to deep copying as you are copying the data on thats on the heap rather than the pointer

    // let s1 = String::from("Hello");
    // let s2 = s1.clone();
    // println!("s1 = {s2}, s2 = {s1}");

    // how ownership is moved for string type but for interger x since its stored on stac its easy to create copies knowing its fixed size hence we can use it even after its called by a function unlike s

    // let s = String::from("hello");
    // takes_var(s);
    // let z = 25;
    // takes_val(z);
    // println!("updated val: {}", z + 5);
    // println!("{s}"); //genertaes compile error because s is moved already into greet.

    // returning values also transfer ownership
    let s1 = gives_ownership();

    let s2 = String::from("Heelo");

    let s3 = takes_and_gives_back(s2);
}

//onwership of some_string is tranferred to s1
fn gives_ownership() -> String {
    let some_string = String::from("Hello abdul");
    some_string
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string
}

fn takes_var(greet: String) {
    println!("{greet}");
}

fn takes_val(value: i32) {
    println!("{value}");
}
