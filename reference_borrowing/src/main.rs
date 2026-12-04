// OLD WAY: ownership moves in, then we must return it back
// fn calculate_length(s: String) -> (String, usize) {
//     let length = s.len();
//     (s, length) // returning s just to give ownership back
// }

// fn main() {
//     let s1 = String::from("hello");
//     let (s2, len) = calculate_length(s1); // s1 is moved, use s2 afterwards
//     println!("The length of '{}' is {}.", s2, len);
// }

// NEW WAY: take a reference instead of ownership
fn calculate_length(s: &String) -> usize {
    s.len() // we only read the data, no need to return the String
}

fn main() {
    let s1 = String::from("hello"); // s1 is the OWNER
    let len = calculate_length(&s1); // & creates a reference, ownership stays with s1
    println!("The length of '{}' is {}.", s1, len); // s1 is still valid here
}

// Borrowing (borrowed value cannot be modified)
// fn change(s: &String) {
// s.push_str(", world"); // ERROR: cannot borrow `*s` as mutable,
// because it is behind a `&` (immutable) reference
// }

// Mutable Reference
// fn change(s: &mut String) {
//     s.push_str(", world"); // allowed because we have a mutable reference
// }

// fn main() {
//     let mut s1 = String::from("hello"); // 1. owner must be mutable
//     change(&mut s1);                    // 3. pass a mutable reference
//     println!("{}", s1);                 // prints: hello, world
// }

// important rule: Mutable reference restriction
// At any given time, you can have either one mutable (`&mut`) reference or multiple immutable (`&`) references. You cannot have both simultaneously.

// Why? Suppose `s3` and `s4` have calculated the string's length, and a mutable reference modifies the string in between. Then `s3` and `s4` may contain incorrect or stale data. This is similar to a data race problem.

// Case A: Do mutable references, FAIL

// fn main() {
//     let mut s = String::from("hello");

//     let r1 = &mut s;
//     let r2 = &mut s; // ERROR: cannot borrow `s` as mutable more than once

//     println!("{}, {}", r1, r2);
// }

// Case B: Mutable + immutable together, FAIL

// fn main() {
//     let mut s = String::from("hello");

//     let r1 = &s;     // immutable borrow, fine
//     let r2 = &s;     // multiple immutable borrows are fine
//     let r3 = &mut s; // ERROR: cannot borrow as mutable because it is
//                      // also borrowed as immutable

//     println!("{}, {}, {}", r1, r2, r3);
// }

// Case C: Multiple immutable references, OK

// fn main() {
//     let s = String::from("hello");

//     let r1 = &s; // fine
//     let r2 = &s; // fine, many readers are safe because nobody can change data

//     println!("{} and {}", r1, r2);
// }

// Reference's scope (NLL: Non-Lexical Lifetimes)

// The reference's scope starts where it is created and ends where it is last used (not necessarily at the end of the block). The Rust compiler (borrow checker) calculates this automatically.

// fn main() {
//     let mut s = String::from("hello");

//     let r1 = &s; // immutable borrow starts
//     let r2 = &s; // immutable borrow starts
//     println!("{} and {}", r1, r2); // LAST use of r1 and r2, their scope ends here

//     let r3 = &mut s; // OK! r1 and r2 are no longer used after this point
//     r3.push_str(" world");
//     println!("{}", r3);
// }

// Dangling References

// Dangling reference is a pointer that points to memory that has already been freed. This can happen easily in C/C++. In Rust, the compiler guarantees that dangling references cannot be created.


// wrong code

// fn main() {
//     let reference_to_nothing = dangle();
// }

// fn dangle() -> &String { // ERROR: missing lifetime specifier
//     let s = String::from("hello"); // s is owned by dangle()

//     &s // returning a reference to s
// }      // s goes out of scope and is DROPPED here, so the reference would
// point to freed memory (dangling!)


// Right code returning ownership

// fn no_dangle() -> String {
//     let s = String::from("hello"); // s is owned here

//     s // ownership is MOVED out to the caller, nothing gets dropped
// }

// fn main() {
//     let s = no_dangle(); // caller now owns the String
//     println!("{}", s);
// }



// Rust Slices

// Slices let you reference a contiguous sequence of elements in a collection. A slice is a kind of reference, so it does not have ownership.

// fn find_first_word(input: &String) -> &str {
//     let bytes = input.as_bytes();

//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             // Return a slice from the start up to (not including) the space
//             return &input[0..i];
//         }
//     }
//     // No space found: return a slice of the entire string
//     &input[..]
// }

// fn main() {
//     let mut s = String::from("hello world");
//     let word = find_first_word(&s); // word is a &str borrowed from s

//     // s.clear(); // ERROR: cannot borrow `s` as mutable because it is
//     //            // also borrowed as immutable (word is still alive below)

//     println!("The first word is: {}", word); // last use of the reference
//     s.clear(); // OK now, because word is no longer used
// }



// Slice Syntax

// fn main() {
    // let s = String::from("Hello World");

    // let hello = &s[0..5];   // indexes 0..4 (upper bound is excluded)
    // let world = &s[6..11];  // indexes 6..10

     // Shorthand forms
    // let a = &s[..5];   // from the start up to 5
    // let b = &s[6..];   // from 6 to the end
    // let c = &s[..];    // the entire string

    // println!("{} {} {} {} {}", hello, world, a, b, c);
// }



// Better signature: &str instead of &String

// Taking &str is more flexible than taking &String

// fn find_first_word(input: &str) -> &str {
//     let bytes = input.as_bytes();

//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return &input[0..i];
//         }
//     }
//     &input[..]
// }

// fn main() {
//     let my_string = String::from("hello world"); // heap String
//     let my_literal = "hello world";               // string literal (&str)

//     // &String is automatically converted to &str (deref coercion)
//     let w1 = find_first_word(&my_string);

//     // A slice of the String works directly
//     let w2 = find_first_word(&my_string[..]);

//     // A literal is already a &str, so it works as-is
//     let w3 = find_first_word(my_literal);

//     println!("{} {} {}", w1, w2, w3);
// }