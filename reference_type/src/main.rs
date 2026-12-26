fn main() {
    let mut sentence = String::from("Hello world");

    println!("{sentence}");

    let word1 = first_word(&sentence);

    // sentence.clear(); //error

    println!("The first word is {word1}");

    let my_string = String::from("hello world");
    // `first_word` works on slices of `String`s, whether partial or whole.
    let word = first_word(&my_string[0..6]);
    let word = first_word(&my_string[..]);
    // `first_word` also works on references to `String`s, which are
    // equivalent
    // to whole slices of `String`s.
    let word = first_word(&my_string);
    let my_string_literal = "hello world";
    // `first_word` works on slices of string literals, whether partial or
    // whole.
    let word = first_word(&my_string_literal[0..6]);
    let word = first_word(&my_string_literal[..]);
    // Because string literals *are* string slices already,
    // this works too, without the slice syntax!
    let word = first_word(my_string_literal);
}

fn first_word(
    s: &str, /* is better than &String as &str covers both reference to string slie and also reference to a String*/
) -> &str {
    // let bytes = s.as_bytes(); //we’ll convert our String to an array of bytes using the as_bytes method.

    // for (i, &item) in bytes.iter().enumerate() {
    //     if item == b' ' {
    //         return i;
    //     }
    // }

    // s.len()

    // now the issue with all this is that you would have to store the returned index in lets the the end_index variable and after that line if someones calls sentence.clear() now that would make the string as "" so end_index is storing a invalid value cause the sentence string no longer exists and also if you had to find the second word you would have two more indexes[start_index,end_index] hence more variables to tackle

    // to solve this problem we have string slices
    // let hello = &sentence[0..end_index] if you want to start from the beginning of string then just like 0..end_index even this would works let home = &sentence[..end_index];

    // similarly for wanting string from i position to end of string
    //let world = &sentence[5..len] is equivalent to let world = &sentence[5..]

    // similarly if you want the whole string
    // let s = &sentence[0..len] is equivalent to let s = &sentence[..]

    // the type that signifies string slice is (&str)

    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
