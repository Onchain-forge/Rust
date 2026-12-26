fn main() {
    let mut s1 = String::from("Hello");

    let len = calculate_len(&s1);

    println!("The string length is {len}");

    // change(&s1);

    //mutable reference
    // change(&mut s1);

    // println!("{s1}");

    //if you have a mutable reference to a vlauye you cannot have another reference to it it then
    // let p = &mut s1;
    // let q = &mut s1;

    // you can have mutiple reference to a value but in a controlled manner like
    // {
    //     let r = &mut s1;
    // } // now this works because once r goes out of scope we can make new reference z wihtoutany problem
    // let z = &mut s1;

    // we also cannot have a mutable reference while we have an immutable reference to the same value
    // let u = &s1;
    // let g = &mut s1; // problem cannot do that

    //Note that a reference’s scope starts from where it is introduced and continues through
    // the last time that reference is used. For instance, this code will compile because the last
    // usage of the immutable references is in the println!, before the mutable reference is
    // introduced:
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    println!("{r1},{r2}");

    let r3 = &mut s; // no problem
    println!("{r3}");

    // println!("{p},{q}");

    // unlike in some languages , dangling references never occur in rust as the compiler make sures that the pointer goes out of scope or is invalidated beofre the data is

    // lets see an example of trying to create a dangling reference

    let reference_to_nothing = dangle();
}

fn calculate_len(s: &String) -> usize {
    s.len()
}

// now this doesnt work because references are by default immutable
// fn change(st: &String) {
//     st.push_str(",  world");
// }

//to work around that we have mutable refrences
fn change(st: &mut String) {
    st.push_str(",  world");
}

fn dangle() -> String /*rather than &String*/ {
    let s = String::from("Hello");

    // &s
    // here once we are returning reference to s so once s goes out of scope the data will be deallocated so s will be pointing to an invalid string.
    // Hence rather than returning reference to s , we should just return s directly transferring/moving the ownership.
    s
}
